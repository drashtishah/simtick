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
fn value(
    c: &Company,
    revenue: f64,
    frame: &Frame,
    sector_shock: f64,
    company_shock: f64,
) -> Result<Stock> {
    let bill = c.tonnes * frame.carbon_price;
    let carbon_cost = bill * (1.0 - c.pass_through);
    let gross = revenue * c.margin;
    // Tiny cancellation residues can change eligibility. Compare at the scale
    // of the two annual flows, before dividing or multiplying by any multiple.
    // Decimal pass-through is rounded on input. Half a step of that
    // fraction acts on the entire bill. Zero and full recovery are exact.
    let fraction_error = if c.pass_through > 0.0 && c.pass_through < 1.0 {
        (c.pass_through.next_up() - c.pass_through) * 0.5
    } else {
        0.0
    };
    let tolerance = 8.0 * f64::EPSILON * gross.max(carbon_cost) + bill * fraction_error;
    let net = gross - carbon_cost;
    let earnings = if net.abs() <= tolerance { 0.0 } else { net };
    let valuation = earnings * c.pe;
    let floor = c.revenue * c.margin * c.pe * 0.01;
    let equity_value = valuation.max(floor);
    let price = equity_value / c.shares;
    if ![revenue, gross, floor, price]
        .iter()
        .all(|x| x.is_normal() && *x > 0.0)
        || !(carbon_cost.is_normal()
            || (carbon_cost == 0.0
                && (c.tonnes == 0.0 || frame.carbon_price == 0.0 || c.pass_through == 1.0)))
        || !valuation.is_finite()
    {
        return Err(Error::new(
            "numeric_range",
            format!("month[{}].{}", frame.month, c.id),
            "Financial calculation exceeded numeric range",
            "Reduce extreme inputs or shorten the history",
        ));
    }
    Ok(Stock {
        id: c.id.clone(),
        sector: c.sector.clone(),
        shares: c.shares,
        price,
        revenue,
        carbon_cost,
        earnings,
        equity_value,
        // A boundary touch is not a binding floor. The max above always
        // enforces the minimum price, even within rounding distance.
        floor_applied: valuation < floor
            && (earnings <= 0.0 || floor / c.pe - earnings > tolerance),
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
    for c in &scenario.companies {
        opening
            .stocks
            .push(value(c, c.revenue, &opening, 0.0, 0.0)?);
    }
    let mut frames = vec![opening];
    for phase in &scenario.phases {
        for _ in 0..phase.months {
            let previous = frames.last().expect("opening frame exists");
            let market_shock = streams.advance(&scenario.noise);
            let mut frame = Frame {
                month: previous.month + 1,
                phase: phase.name.clone(),
                carbon_price: phase.carbon_price,
                market_shock,
                stocks: Vec::with_capacity(scenario.companies.len()),
            };
            for (c, last) in scenario.companies.iter().zip(&previous.stocks) {
                let (sector, company) = streams.shocks(c, &scenario.noise);
                let revenue = last.revenue
                    * (1.0 + phase.monthly_growth)
                    * (market_shock + sector + company).exp();
                frame
                    .stocks
                    .push(value(c, revenue, &frame, sector, company)?);
            }
            frames.push(frame);
        }
    }
    Ok(Market { frames })
}
