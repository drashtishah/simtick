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

pub fn generate(scenario: &Scenario, seed: u64) -> Result<Market> {
    scenario.validate()?;
    let mut streams = draws::Streams::new(scenario, seed);
    let mut opening = Frame {
        phase: "opening".into(),
        ..Frame::default()
    };
    for company in &scenario.companies {
        opening
            .stocks
            .push(value_company(company, company.revenue, &opening, 0.0, 0.0)?);
    }
    let mut frames = vec![opening];
    for phase in &scenario.phases {
        for _ in 0..phase.months {
            let previous_frame = frames.last().expect("opening frame exists");
            let market_shock = streams.advance(&scenario.noise);
            let mut frame = Frame {
                month: previous_frame.month + 1,
                phase: phase.name.clone(),
                carbon_price: phase.carbon_price,
                market_shock,
                stocks: Vec::with_capacity(scenario.companies.len()),
            };
            for (company, previous_stock) in scenario.companies.iter().zip(&previous_frame.stocks) {
                let (sector_shock, company_shock) = streams.shocks(company, &scenario.noise);
                let revenue = previous_stock.revenue
                    * (1.0 + phase.monthly_growth)
                    * (market_shock + sector_shock + company_shock).exp();
                frame.stocks.push(value_company(
                    company,
                    revenue,
                    &frame,
                    sector_shock,
                    company_shock,
                )?);
            }
            frames.push(frame);
        }
    }
    Ok(Market { frames })
}
