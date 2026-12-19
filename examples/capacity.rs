//! Same basket, two account sizes. All fills and costs come from the research account.
use serde::Deserialize;
use serde_json::{Value, json};
use simtick::{
    execution::{Liquidity, Method, Plan, run_with_partial_fills},
    generator::{Frame, Market, Stock},
    units::BasisPoints,
};
use std::{env, error::Error, fs};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    small_millions: f64,
    large_millions: f64,
    volume_millions: [f64; 2],
    participation: f64,
    full_spread_bps: f64,
    prices: [[f64; 2]; 3],
}

const NAMES: [&str; 2] = ["A", "B"];

impl Window {
    fn account(&self, market: &Market, size: f64) -> simtick::Result<Value> {
        let liquidity = Liquidity {
            volume: NAMES
                .into_iter()
                .zip(self.volume_millions)
                .map(|(name, amount)| (name.to_owned(), amount / size))
                .collect(),
            limit: Some(self.participation),
            impact: BasisPoints::new(0.),
        };
        let plan = Plan {
            method: Method::Equal,
            reviews: [1].into(),
            spread: Some(BasisPoints::new(self.full_spread_bps)),
            liquidity: Some(liquidity),
            ..Plan::default()
        };
        let closes = run_with_partial_fills(market, &plan, &Default::default())?;
        let trade = &closes[1];
        Ok(json!({
            "opening_millions":size,
            "month_1":{"pre_nav":trade.pre_nav.value(), "filled":trade.orders,
                       "cancelled":trade.unfilled,"spread_cost":trade.spread.value(),
                       "nav":trade.nav.value(), "weights":trade.weights},
            "final_nav":closes[2].nav.value()
        }))
    }

    fn evaluate(&self) -> Result<Value, Box<dyn Error>> {
        if !(0. < self.small_millions && self.small_millions < self.large_millions) {
            return Err("Expected two positive, increasing account sizes".into());
        }
        let market = Market {
            frames: self
                .prices
                .iter()
                .enumerate()
                .map(|(month, prices)| Frame {
                    month: month as u32,
                    stocks: NAMES
                        .into_iter()
                        .zip(prices)
                        .map(|(name, &price)| Stock {
                            id: name.into(),
                            price,
                            shares: 1.,
                            revenue: 1.,
                            ..Stock::default()
                        })
                        .collect(),
                    ..Frame::default()
                })
                .collect(),
        };
        Ok(json!({
            "units":"Signed trades, cancellations, fees and NAV in multiples of each account's opening NAV. Weights are fractions.",
            "small":self.account(&market, self.small_millions)?,
            "large":self.account(&market, self.large_millions)?
        }))
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args_os().nth(1).ok_or("Pass a window.json file")?;
    let bytes = fs::read(path)?;
    if !serde_json::from_slice::<Value>(&bytes)?.is_object() {
        return Err("Expected named fields in window.json".into());
    }
    let input: Window = serde_json::from_slice(&bytes)?;
    println!("{}", input.evaluate()?);
    Ok(())
}
