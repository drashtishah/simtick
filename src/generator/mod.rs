//! Monthly histories of annualized financials and share prices.
mod draws;
pub mod international;
use crate::{
    Error, Result,
    scenario::{Company, Scenario},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Market {
    pub frames: Vec<Frame>,
}

#[derive(Clone, Default, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world: Option<international::WorldFrame>,
    pub month: u32,
    pub phase: String,
    pub carbon_price: f64,
    pub market_shock: f64,
    pub stocks: Vec<Stock>,
}

#[derive(Clone, Default, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Stock {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local: Option<international::Local>,
    pub id: String,
    pub sector: String,
    pub price: f64,
    pub shares: f64,
    pub revenue: f64,
    pub carbon_cost: f64,
    pub earnings: f64,
    pub equity_value: f64,
    pub floor_applied: bool,
    pub sector_shock: f64,
    pub company_shock: f64,
}

// Use the same annual flow tolerance for generated stocks and stress diagnostics.
pub(crate) fn annual_earnings(
    earnings_before_carbon: f64,
    gross_carbon_bill: f64,
    pass_through: f64,
) -> (f64, f64) {
    let carbon_cost = gross_carbon_bill * (1.0 - pass_through);
    // Tiny cancellation residues can change eligibility. Compare at the scale
    // of the two annual flows, before dividing or multiplying by any multiple.
    // Decimal pass-through is rounded on input. Half a step of that
    // fraction acts on the entire carbon bill. Zero and full recovery are exact.
    let pass_through_rounding_bound = if pass_through > 0.0 && pass_through < 1.0 {
        (pass_through.next_up() - pass_through) * 0.5
    } else {
        0.0
    };
    let tolerance = 8.0 * f64::EPSILON * earnings_before_carbon.max(carbon_cost)
        + gross_carbon_bill * pass_through_rounding_bound;
    let net_earnings = earnings_before_carbon - carbon_cost;
    let earnings = if net_earnings.abs() <= tolerance {
        0.0
    } else {
        net_earnings
    };
    (earnings, tolerance)
}

/// Investors capitalize the current annual run rate until new information arrives.
fn value_company(
    company: &Company,
    revenue: f64,
    frame: &Frame,
    sector_shock: f64,
    company_shock: f64,
    growth_sensitivity: f64,
    mut translation: Option<international::Translation<'_>>,
) -> Result<Stock> {
    if (frame.carbon_price == 0. || company.tonnes == 0. || company.pass_through == 1.)
        && let Some(q) = &mut translation
    {
        q.cancel_home_fx();
    }
    // Convert opening-FX amounts once. Carbon charges are already USD.
    let fx = translation.as_ref().map_or(1., |q| q.multiplier);
    let revenue = revenue * fx;
    let gross_carbon_bill = company.tonnes * frame.carbon_price;
    let carbon_cost = gross_carbon_bill * (1.0 - company.pass_through);
    let earnings_before_carbon = revenue * company.margin;
    let (earnings, tolerance) = annual_earnings(
        earnings_before_carbon,
        gross_carbon_bill,
        company.pass_through,
    );
    // Compensating the arithmetic cannot restore decimal input digits.
    // Stop if a half-step perturbation of past growth inputs could erase
    // a nonzero sign. Leave ordinary zero classifications unchanged.
    if carbon_cost > 0.0
        && earnings != 0.0
        && earnings.abs() <= growth_sensitivity * earnings_before_carbon
    {
        return Err(Error::new(
            "growth_precision",
            format!("month[{}].{}", frame.month, company.id),
            "Compounded growth input precision can change the sign of earnings",
            "Check the break-even calculation independently and bracket it with lower and higher charges",
        ));
    }
    let equity_value_before_floor = earnings * company.pe;
    let equity_floor = company.revenue * company.margin * company.pe * 0.01 * fx;
    let equity_value = equity_value_before_floor.max(equity_floor);
    let price = equity_value / company.shares;
    if ![revenue, earnings_before_carbon, equity_floor, price]
        .iter()
        .all(|x| x.is_normal() && *x > 0.0)
        || !(carbon_cost.is_normal()
            || (carbon_cost == 0.0
                && (company.tonnes == 0.0
                    || frame.carbon_price == 0.0
                    || company.pass_through == 1.0)))
        || !equity_value_before_floor.is_finite()
    {
        return Err(Error::new(
            "numeric_range",
            format!("month[{}].{}", frame.month, company.id),
            "Financial calculation exceeded numeric range",
            "Reduce extreme inputs or shorten the history",
        ));
    }
    // Value the business in USD first. Translate all cash amounts using
    // the same close, leaving local values and USD per tonne unchanged.
    let base = translation.as_ref().map_or(1., |q| q.base_spot);
    let in_base = |x: f64| -> Result<f64> {
        let y = x / base;
        if base == 1. || x == 0. || y.is_normal() {
            Ok(y)
        } else {
            Err(Error::new(
                "numeric_range",
                "base_currency",
                "Monetary value outside base currency range",
                "Use less extreme currency quotes",
            ))
        }
    };
    Ok(Stock {
        local: translation.map(|q| q.local(price, revenue)).transpose()?,
        id: company.id.clone(),
        sector: company.sector.clone(),
        shares: company.shares,
        price: in_base(price)?,
        revenue: in_base(revenue)?,
        carbon_cost: in_base(carbon_cost)?,
        earnings: in_base(earnings)?,
        equity_value: in_base(equity_value)?,
        // A boundary touch is not a binding floor. The max above always
        // enforces the minimum price, even within rounding distance.
        floor_applied: equity_value_before_floor < equity_floor
            && (earnings <= 0.0 || equity_floor / company.pe - earnings > tolerance),
        sector_shock,
        company_shock,
    })
}

// Keep the correction per company. Two companies in the same month can
// see different multipliers, including one that rounds to exactly one.
#[derive(Clone, Copy, Default)]
struct SalesPrecision {
    carry: f64,
    growth_sensitivity: f64,
}

impl SalesPrecision {
    fn advance(&mut self, previous: f64, growth: f64, relative_step: f64, shock: f64) -> f64 {
        if shock != 1.0 {
            // Preserve the stochastic model's order of operations. The error
            // estimate for a deterministic stretch ends with the stretch.
            *self = Self::default();
            return previous * (1.0 + growth) * shock;
        }
        self.growth_sensitivity += relative_step;
        deterministic_sales(previous, growth, &mut self.carry)
    }
}

// For deterministic controls, carry the low part of each company's sales.
// Recover the bits lost in both 1 + growth (FastTwoSum, larger magnitude
// first) and the multiplication. A rounded gain can decide eligibility.
fn deterministic_sales(previous: f64, growth: f64, carry: &mut f64) -> f64 {
    let factor = 1.0 + growth;
    let factor_tail = if growth.abs() <= 1.0 {
        growth - (factor - 1.0)
    } else {
        1.0 - (factor - growth)
    };
    let product = previous * factor;
    let product_tail = previous.mul_add(factor, -product);
    let correction = product_tail + previous * factor_tail + *carry * factor;
    let sales = product + correction;
    *carry = (product - sales) + correction;
    sales
}

// Relative sensitivity of 1 + growth to rounding the input by half a
// step. At negative powers of two the wider step is toward minus infinity.
fn growth_input_step(growth: f64) -> f64 {
    let down = growth - growth.next_down();
    let up = growth.next_up() - growth;
    let step = if up.is_finite() { up.max(down) } else { down };
    0.5 * step / (1.0 + growth)
}

pub fn generate(scenario: &Scenario, seed: u64) -> Result<Market> {
    scenario.validate()?;
    let mut streams = draws::Streams::new(scenario, seed);
    let mut paths = international::Paths::new(scenario, seed)?;
    let mut opening = Frame {
        world: paths.as_mut().map(|w| w.frame(true)).transpose()?,
        phase: "opening".into(),
        ..Frame::default()
    };
    for company in &scenario.companies {
        opening.stocks.push(value_company(
            company,
            company.revenue,
            &opening,
            0.0,
            0.0,
            0.0,
            paths
                .as_ref()
                .zip(opening.world.as_ref())
                .map(|(w, f)| w.translation(&company.id, f))
                .transpose()?,
        )?);
    }
    let mut frames = vec![opening];
    // Do not feed the previous close's USD translation back into local sales.
    let mut sales_levels: Vec<_> = scenario.companies.iter().map(|c| c.revenue).collect();
    let mut precision = vec![SalesPrecision::default(); scenario.companies.len()];
    for phase in &scenario.phases {
        let noise = scenario.noise_for(phase);
        for _ in 0..phase.months {
            let previous_frame = frames.last().expect("opening frame exists");
            let market_shock = streams.advance(noise);
            let mut frame = Frame {
                world: paths.as_mut().map(|w| w.frame(false)).transpose()?,
                month: previous_frame.month + 1,
                phase: phase.name.clone(),
                carbon_price: phase.carbon_price,
                market_shock,
                stocks: Vec::with_capacity(scenario.companies.len()),
            };
            for ((company, level), sales) in scenario
                .companies
                .iter()
                .zip(&mut sales_levels)
                .zip(&mut precision)
            {
                let (sector_shock, company_shock) = streams.shocks(company, noise);
                let translation = paths
                    .as_ref()
                    .zip(frame.world.as_ref())
                    .map(|(w, f)| w.translation(&company.id, f))
                    .transpose()?;
                // International macro growth is already in log units. Converting
                // to a simple rate first loses very small positive sales factors.
                let growth = phase.growth_for(&company.sector);
                let common = translation
                    .as_ref()
                    .map_or(market_shock, |q| q.macro_log_growth);
                *level = sales.advance(
                    *level,
                    growth,
                    growth_input_step(growth),
                    (common + sector_shock + company_shock).exp(),
                );
                frame.stocks.push(value_company(
                    company,
                    *level,
                    &frame,
                    sector_shock,
                    company_shock,
                    sales.growth_sensitivity,
                    translation,
                )?);
            }
            frames.push(frame);
        }
    }
    Ok(Market { frames })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_shocked_firm_resets_its_carry() {
        let growth = 2.0_f64.powi(-54);
        let step = growth_input_step(growth);
        let mut firms = [SalesPrecision::default(); 2];
        // Two quarter-ulp gains round back to 1. The third rounds up.
        for firm in &mut firms {
            for _ in 0..2 {
                assert_eq!(firm.advance(1., growth, step, 1.), 1.);
            }
        }
        assert_eq!(firms[0].advance(1., growth, step, 2.), 2.);
        assert_eq!(firms[1].advance(1., growth, step, 1.), 1.0_f64.next_up());
        assert_eq!(firms[0].carry, 0.);
        assert_eq!(firms[0].growth_sensitivity, 0.);
        assert!(firms[1].growth_sensitivity > 0.);
    }
}
