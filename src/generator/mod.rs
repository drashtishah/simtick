//! Monthly histories of annualized financials and share prices.
mod draws;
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
    pub month: u32,
    pub phase: String,
    pub carbon_price: f64,
    pub market_shock: f64,
    pub stocks: Vec<Stock>,
}

#[derive(Clone, Default, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Stock {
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

/// Investors capitalize the current annual run rate until new information arrives.
fn value_company(
    company: &Company,
    revenue: f64,
    frame: &Frame,
    sector_shock: f64,
    company_shock: f64,
    growth_sensitivity: f64,
) -> Result<Stock> {
    let gross_carbon_bill = company.tonnes * frame.carbon_price;
    let carbon_cost = gross_carbon_bill * (1.0 - company.pass_through);
    let earnings_before_carbon = revenue * company.margin;
    // Tiny cancellation residues can change eligibility. Compare at the scale
    // of the two annual flows, before dividing or multiplying by any multiple.
    // Decimal pass-through is rounded on input. Half a step of that
    // fraction acts on the entire carbon bill. Zero and full recovery are exact.
    let pass_through_rounding_bound = if company.pass_through > 0.0 && company.pass_through < 1.0 {
        (company.pass_through.next_up() - company.pass_through) * 0.5
    } else {
        0.0
    };
    let tolerance = 8.0 * f64::EPSILON * earnings_before_carbon.max(carbon_cost)
        + gross_carbon_bill * pass_through_rounding_bound;
    let net_earnings = earnings_before_carbon - carbon_cost;
    // Compensating the arithmetic cannot restore decimal input digits.
    // Stop if a half-step perturbation of past growth inputs could erase
    // a nonzero sign. Leave ordinary zero classifications unchanged.
    if carbon_cost > 0.0
        && net_earnings.abs() > tolerance
        && net_earnings.abs() <= growth_sensitivity * earnings_before_carbon
    {
        return Err(Error::new(
            "growth_precision",
            format!("month[{}].{}", frame.month, company.id),
            "Compounded growth input precision can change the sign of earnings",
            "Check the break-even calculation independently and bracket it with lower and higher charges",
        ));
    }
    let earnings = if net_earnings.abs() <= tolerance {
        0.0
    } else {
        net_earnings
    };
    let equity_value_before_floor = earnings * company.pe;
    let equity_floor = company.revenue * company.margin * company.pe * 0.01;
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
    Ok(Stock {
        id: company.id.clone(),
        sector: company.sector.clone(),
        shares: company.shares,
        price,
        revenue,
        carbon_cost,
        earnings,
        equity_value,
        // A boundary touch is not a binding floor. The max above always
        // enforces the minimum price, even within rounding distance.
        floor_applied: equity_value_before_floor < equity_floor
            && (earnings <= 0.0 || equity_floor / company.pe - earnings > tolerance),
        sector_shock,
        company_shock,
    })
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
    let mut opening = Frame {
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
        )?);
    }
    let mut frames = vec![opening];
    let mut carry = scenario
        .noise
        .is_zero()
        .then(|| vec![0.0; scenario.companies.len()]);
    let mut growth_sensitivity = 0.0;
    for phase in &scenario.phases {
        let relative_step = if carry.is_some() {
            growth_input_step(phase.monthly_growth)
        } else {
            0.0
        };
        for _ in 0..phase.months {
            // First-order relative change in a product of deterministic factors.
            growth_sensitivity += relative_step;
            let previous_frame = frames.last().expect("opening frame exists");
            let market_shock = streams.advance(&scenario.noise);
            let mut frame = Frame {
                month: previous_frame.month + 1,
                phase: phase.name.clone(),
                carbon_price: phase.carbon_price,
                market_shock,
                stocks: Vec::with_capacity(scenario.companies.len()),
            };
            for (index, (company, previous_stock)) in scenario
                .companies
                .iter()
                .zip(&previous_frame.stocks)
                .enumerate()
            {
                let (sector_shock, company_shock) = streams.shocks(company, &scenario.noise);
                let revenue = if let Some(low) = &mut carry {
                    deterministic_sales(
                        previous_stock.revenue,
                        phase.monthly_growth,
                        &mut low[index],
                    )
                } else {
                    previous_stock.revenue
                        * (1.0 + phase.monthly_growth)
                        * (market_shock + sector_shock + company_shock).exp()
                };
                frame.stocks.push(value_company(
                    company,
                    revenue,
                    &frame,
                    sector_shock,
                    company_shock,
                    growth_sensitivity,
                )?);
            }
            frames.push(frame);
        }
    }
    Ok(Market { frames })
}
