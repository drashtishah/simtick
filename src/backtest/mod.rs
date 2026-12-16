//! Monthly, fully invested long-only portfolios on a fixed stock universe.
//! See README.md for the timing and accounting conventions.
mod rules;
mod schedule;
pub use rules::{Expr, Strategy, Weighting};

use crate::{Error, Result, generator::Market, numeric::sum};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Backtest {
    pub records: Vec<Record>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Record {
    pub month: u32,
    /// Portfolio value after price changes, before transaction costs.
    pub pre_nav: f64,
    pub pre_weights: BTreeMap<String, f64>,
    pub rebalanced: bool,
    /// Observation producing these targets. None on a hold.
    pub signal_month: Option<u32>,
    pub scores: BTreeMap<String, f64>,
    pub reasons: BTreeMap<String, String>,
    pub targets: BTreeMap<String, f64>,
    /// Signed changes in allocation. Initial endowment has no trades.
    pub trades: BTreeMap<String, f64>,
    pub turnover: f64,
    /// Amount deducted in NAV units.
    pub cost: f64,
    pub nav: f64,
    pub weights: BTreeMap<String, f64>,
}

fn bad_market(month: u32, message: &str) -> Error {
    Error::new(
        "invalid_market",
        format!("market.frames[{month}]"),
        message,
        "Use consecutive monthly frames with the same ordered stocks and finite positive prices and shares",
    )
}

fn check_market(market: &Market) -> Result<usize> {
    let first = market
        .frames
        .first()
        .ok_or_else(|| bad_market(0, "Missing initial frame"))?;
    let mut ids = BTreeSet::new();
    for stock in &first.stocks {
        if stock.id.trim().is_empty() || !ids.insert(&stock.id) {
            return Err(bad_market(0, "Empty or duplicate stock ID"));
        }
    }
    for (i, frame) in market.frames.iter().enumerate() {
        if frame.month as usize != i || frame.stocks.len() != ids.len() || ids.is_empty() {
            return Err(bad_market(i as u32, "Missing month or changing universe"));
        }
        for (stock, initial) in frame.stocks.iter().zip(&first.stocks) {
            if stock.id != initial.id
                || !stock.price.is_finite()
                || stock.price <= 0.0
                || !stock.shares.is_finite()
                || stock.shares <= 0.0
            {
                return Err(bad_market(frame.month, "Invalid stock ID, price or shares"));
            }
        }
    }
    Ok(ids.len())
}

/// Start endowed at the month-zero targets. Each later close first earns
/// the return of last month's holdings, then executes any scheduled reset.
pub fn run(market: &Market, strategy: &Strategy) -> Result<Backtest> {
    strategy.validate(check_market(market)?)?;
    let mut records: Vec<Record> = Vec::new();
    for (i, frame) in market.frames.iter().enumerate() {
        let month = frame.month;
        let mut pre_weights = BTreeMap::new();
        let mut pre_nav = 1.0;
        if let Some(previous_record) = records.last() {
            for (stock, previous_stock) in frame.stocks.iter().zip(&market.frames[i - 1].stocks) {
                let previous_weight = previous_record.weights[&stock.id];
                // Even an unrepresentable price relative cannot move an empty position.
                if previous_weight == 0.0 {
                    pre_weights.insert(stock.id.clone(), 0.0);
                    continue;
                }
                let price_ratio = stock.price / previous_stock.price;
                let unnormalized_weight = previous_weight * price_ratio;
                if !price_ratio.is_normal() || !unnormalized_weight.is_normal() {
                    return Err(bad_market(
                        month,
                        "Price relative or holding outside normal numeric range",
                    ));
                }
                pre_weights.insert(stock.id.clone(), unnormalized_weight);
            }
            let portfolio_growth_factor = sum(pre_weights.values().copied());
            pre_nav = previous_record.nav * portfolio_growth_factor;
            if !pre_nav.is_normal() || pre_nav <= 0.0 {
                return Err(bad_market(
                    month,
                    "Price changes took NAV outside its numeric range",
                ));
            }
            for weight in pre_weights.values_mut() {
                if *weight > 0.0 && !(*weight / portfolio_growth_factor).is_normal() {
                    return Err(bad_market(month, "Holding underflow during normalization"));
                }
                *weight /= portfolio_growth_factor;
            }
        }
        let signal_month =
            schedule::signal_month(month, strategy.rebalance_months, strategy.signal_lag_months);
        let rebalanced = signal_month.is_some();
        let decision = if let Some(observed) = signal_month {
            rules::decide(&market.frames[observed as usize].stocks, strategy, observed)?
        } else {
            rules::Decision::default()
        };
        let weights = if rebalanced {
            decision.targets.clone()
        } else {
            pre_weights.clone()
        };
        let mut trades = BTreeMap::new();
        if rebalanced && month > 0 {
            for (id, weight) in &weights {
                trades.insert(id.clone(), weight - pre_weights[id]);
            }
        }
        let turnover = sum(trades.values().map(|trade| trade.abs())) / 2.0;
        if !turnover.is_finite() || turnover > 1.0 + 1e-12 {
            return Err(bad_market(
                month,
                "Turnover exceeded a full long-only switch",
            ));
        }
        // A full switch can round a few bits above the one-way limit.
        let turnover = turnover.min(1.0);
        let cost = strategy.transaction_cost(pre_nav, turnover);
        let nav = pre_nav - cost;
        if !nav.is_normal() || nav <= 0.0 {
            return Err(bad_market(
                month,
                "Costs took NAV outside its numeric range",
            ));
        }
        records.push(Record {
            month,
            pre_nav,
            pre_weights,
            rebalanced,
            signal_month,
            scores: decision.scores,
            reasons: decision.reasons,
            targets: decision.targets,
            trades,
            turnover,
            cost,
            nav,
            weights,
        });
    }
    Ok(Backtest { records })
}
