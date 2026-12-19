//! Monthly, fully invested long-only portfolios on a fixed stock universe.
//! See README.md for the timing and accounting conventions.
pub(crate) mod rules;
pub(crate) mod schedule;
pub use rules::{Expr, SectorSelection, Strategy, Weighting};

use crate::{
    Error, Result,
    generator::Market,
    numeric::sum,
    units::{Nav, PortfolioWeight, TradingCost, Turnover},
};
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
    pub pre_nav: Nav,
    pub pre_weights: BTreeMap<String, PortfolioWeight>,
    pub rebalanced: bool,
    /// Observation producing these targets. None on a hold.
    pub signal_month: Option<u32>,
    pub scores: BTreeMap<String, f64>,
    pub reasons: BTreeMap<String, String>,
    pub targets: BTreeMap<String, PortfolioWeight>,
    /// Signed changes in allocation. Initial endowment has no trades.
    pub trades: BTreeMap<String, f64>,
    pub turnover: Turnover,
    /// Amount deducted in NAV units.
    pub cost: TradingCost,
    pub nav: Nav,
    pub weights: BTreeMap<String, PortfolioWeight>,
}

fn bad_market(month: u32, message: &str) -> Error {
    Error::new(
        "invalid_market",
        format!("market.frames[{month}]"),
        message,
        "Use consecutive monthly frames with the same ordered stocks and finite positive prices and shares",
    )
}

pub(crate) fn check_market(market: &Market) -> Result<usize> {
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

/// Aggregate a set of holdings using the account's compensated summation.
pub fn sum_weights(values: impl Iterator<Item = PortfolioWeight>) -> f64 {
    sum(values.map(PortfolioWeight::value))
}

/// Start endowed at the month-zero targets. Each later close first earns
/// the return of last month's holdings, then executes any scheduled reset.
pub fn run(market: &Market, strategy: &Strategy) -> Result<Backtest> {
    strategy.validate(check_market(market)?)?;
    if matches!(strategy.weighting, Weighting::Sector(_)) {
        let initial = &market.frames[0].stocks;
        for frame in market.frames.iter().skip(1) {
            if frame
                .stocks
                .iter()
                .zip(initial)
                .any(|(s, first)| s.sector != first.sector)
            {
                return Err(bad_market(
                    frame.month,
                    "Sector budgets require stable stock classifications",
                ));
            }
        }
    }
    let mut records: Vec<Record> = Vec::new();
    for (i, frame) in market.frames.iter().enumerate() {
        let month = frame.month;
        let mut pre_weights = BTreeMap::new();
        let mut pre_nav = Nav::new(1.0);
        if let Some(previous_record) = records.last() {
            let mut relative_holdings = Vec::with_capacity(frame.stocks.len());
            for (stock, previous_stock) in frame.stocks.iter().zip(&market.frames[i - 1].stocks) {
                let previous_weight = previous_record.weights[&stock.id].value();
                // Even an unrepresentable price relative cannot move an empty position.
                if previous_weight == 0.0 {
                    relative_holdings.push((&stock.id, 0.0));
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
                relative_holdings.push((&stock.id, unnormalized_weight));
            }
            // Preserve the stock-ID summation order used in saved accounts.
            relative_holdings.sort_unstable_by_key(|&(id, _)| id);
            let portfolio_growth_factor =
                sum(relative_holdings.iter().map(|&(_, holding)| holding));
            pre_nav = Nav::new(previous_record.nav.value() * portfolio_growth_factor);
            if !pre_nav.value().is_normal() || pre_nav.value() <= 0.0 {
                return Err(bad_market(
                    month,
                    "Price changes took NAV outside its numeric range",
                ));
            }
            for (id, holding) in relative_holdings {
                let weight = holding / portfolio_growth_factor;
                if holding > 0.0 && !weight.is_normal() {
                    return Err(bad_market(month, "Holding underflow during normalization"));
                }
                pre_weights.insert(id.clone(), PortfolioWeight::new(weight));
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
                trades.insert(id.clone(), weight.value() - pre_weights[id].value());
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
        let turnover = Turnover::new(turnover.min(1.0));
        let cost = strategy.cost_bps.cost_on(pre_nav, turnover);
        let nav = pre_nav.after_cost(cost);
        if !nav.value().is_normal() || nav.value() <= 0.0 {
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
