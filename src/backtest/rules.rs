//! Rules only receive the current stock. There is no clock, file access or future frame.
use crate::{
    Error, Result,
    generator::Stock,
    numeric::Sum,
    units::{BasisPoints, PortfolioWeight},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Strategy {
    pub weighting: Weighting,
    pub top_k: Option<usize>,
    /// Fraction of total portfolio value at a decision, never a percentage.
    pub cap: Option<PortfolioWeight>,
    pub rebalance_months: u32,
    /// Number of months from the signal close to the scheduled fill, except the opening endowment.
    pub signal_lag_months: u32,
    /// Basis points per unit of one-way turnover.
    pub cost_bps: BasisPoints,
}

impl Default for Strategy {
    fn default() -> Self {
        Self {
            weighting: Weighting::Market,
            top_k: None,
            cap: None,
            rebalance_months: 1,
            signal_lag_months: 0,
            cost_bps: BasisPoints::new(10.0),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Weighting {
    Market,
    Equal,
    Score(Expr),
}

/// A positive score is both an eligibility test and a relative weight.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Expr {
    Price,
    Shares,
    MarketCap,
    Earnings,
    Revenue,
    CarbonCost,
    Constant(f64),
    Add(Box<[Expr; 2]>),
    Sub(Box<[Expr; 2]>),
    Mul(Box<[Expr; 2]>),
    Div(Box<[Expr; 2]>),
    Min(Box<[Expr; 2]>),
    Max(Box<[Expr; 2]>),
}

fn invalid(field: &str, message: impl Into<String>, hint: &str) -> Error {
    Error::new(
        "invalid_strategy",
        format!("strategy.{field}"),
        message,
        hint,
    )
}

impl Strategy {
    pub fn validate(&self, universe: usize) -> Result<()> {
        if self.rebalance_months == 0 {
            return Err(invalid(
                "rebalance_months",
                "Zero rebalance interval",
                "Choose one or more months",
            ));
        }
        if !(0.0..10_000.0).contains(&self.cost_bps.value()) {
            return Err(invalid(
                "cost_bps",
                "Invalid turnover cost",
                "Use 0 <= cost_bps < 10000",
            ));
        }
        let count = self.top_k.unwrap_or(universe);
        if count == 0 || count > universe {
            return Err(invalid(
                "top_k",
                format!("Cannot select {count} of {universe} stocks"),
                "Select between one and the universe size",
            ));
        }
        if let Some(cap) = self.cap.map(PortfolioWeight::value)
            && !(1.0 / count as f64..=1.0).contains(&cap)
        {
            return Err(invalid(
                "cap",
                format!("Cannot fully invest with {count} stocks and cap {cap}"),
                "Choose a fraction between 1 / selected count and 1",
            ));
        }
        if let Weighting::Score(expr) = &self.weighting {
            expr.validate(1, &mut 255)?;
        }
        Ok(())
    }
}

impl Expr {
    fn validate(&self, depth: u8, remaining_nodes: &mut usize) -> Result<()> {
        if depth > 16 || *remaining_nodes == 0 {
            return Err(invalid(
                "weighting.score",
                "Expression too large",
                "Use up to 16 levels and 255 nodes",
            ));
        }
        *remaining_nodes -= 1;
        match self {
            Self::Constant(c) if !c.is_finite() => {
                return Err(invalid(
                    "weighting.score",
                    "Nonfinite constant",
                    "Use a finite number",
                ));
            }
            Self::Add(pair)
            | Self::Sub(pair)
            | Self::Mul(pair)
            | Self::Div(pair)
            | Self::Min(pair)
            | Self::Max(pair) => {
                for child in pair.iter() {
                    child.validate(depth + 1, remaining_nodes)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn eval(&self, stock: &Stock) -> Option<f64> {
        let value = match self {
            Self::Price => stock.price,
            Self::Shares => stock.shares,
            Self::MarketCap => product(stock.price, stock.shares)?,
            Self::Revenue => stock.revenue,
            Self::CarbonCost => stock.carbon_cost,
            Self::Earnings => stock.earnings,
            Self::Constant(c) => *c,
            Self::Add(operands) => operands[0].eval(stock)? + operands[1].eval(stock)?,
            Self::Sub(operands) => operands[0].eval(stock)? - operands[1].eval(stock)?,
            Self::Mul(operands) => product(operands[0].eval(stock)?, operands[1].eval(stock)?)?,
            Self::Div(operands) => {
                let numerator = operands[0].eval(stock)?;
                let quotient = numerator / operands[1].eval(stock)?;
                if numerator != 0.0 && quotient == 0.0 {
                    return None;
                }
                quotient
            }
            Self::Min(operands) => operands[0].eval(stock)?.min(operands[1].eval(stock)?),
            Self::Max(operands) => operands[0].eval(stock)?.max(operands[1].eval(stock)?),
        };
        (value == 0.0 || value.is_normal()).then_some(value)
    }
}

fn product(a: f64, b: f64) -> Option<f64> {
    let value = a * b;
    (value != 0.0 || a == 0.0 || b == 0.0).then_some(value)
}

// Scan strictly sorted groups from the top. The largest score in each
// group anchors membership, so chained near ties cannot move the cutoff.
// Resolve only the split group by ID and restore raw order for capping.
fn resolve_cutoff(ranked: &mut [(&String, f64)], k: usize) {
    if k >= ranked.len() {
        return;
    }
    let mut group_start = 0;
    while group_start < k {
        let highest_score = ranked[group_start].1;
        let tolerance = 8.0 * f64::EPSILON * highest_score;
        let mut group_end = group_start + 1;
        while group_end < ranked.len() && highest_score - ranked[group_end].1 <= tolerance {
            group_end += 1;
        }
        if group_end > k {
            ranked[group_start..group_end].sort_by_key(|r| r.0);
            ranked[group_start..k].sort_by(|a, b| b.1.total_cmp(&a.1));
        }
        group_start = group_end;
    }
}

#[derive(Default)]
pub(crate) struct Decision {
    pub targets: BTreeMap<String, PortfolioWeight>,
    pub scores: BTreeMap<String, f64>,
    pub reasons: BTreeMap<String, String>,
}

pub(crate) fn decide(stocks: &[Stock], rule: &Strategy, month: u32) -> Result<Decision> {
    let mut decision = Decision::default();
    let mut ranked = Vec::new();
    for stock in stocks {
        let score = match &rule.weighting {
            Weighting::Market => Expr::MarketCap.eval(stock),
            Weighting::Equal => Some(1.0),
            Weighting::Score(expr) => expr.eval(stock),
        }
        .ok_or_else(|| {
            invalid(
                "weighting",
                format!("Undefined score for {} at month {month}", stock.id),
                "Check for zero denominators, overflow or underflow. Rescale the inputs",
            )
        })?;
        decision.scores.insert(stock.id.clone(), score);
        decision
            .targets
            .insert(stock.id.clone(), PortfolioWeight::new(0.0));
        if score > 0.0 {
            ranked.push((&stock.id, score));
        } else {
            decision
                .reasons
                .insert(stock.id.clone(), "nonpositive".into());
        }
    }
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
    if let Some(k) = rule.top_k {
        resolve_cutoff(&mut ranked, k);
        for (id, _) in ranked.iter().skip(k) {
            decision
                .reasons
                .insert((*id).clone(), "outside_top_k".into());
        }
        ranked.truncate(k);
    }

    let cap = rule.cap.map_or(1.0, PortfolioWeight::value);
    if ranked.is_empty() || cap < 1.0 / ranked.len() as f64 {
        return Err(invalid(
            "weighting",
            format!(
                "Only {} eligible stocks at month {month} with cap {cap}",
                ranked.len()
            ),
            "Allow more positive scores or loosen the cap",
        ));
    }

    // Distribute the remaining budget proportionally. Fix the largest at
    // its cap first. Summing from the small end preserves tiny residuals.
    let mut running_score_sum = Sum::default();
    let mut score_sum_from_rank = vec![0.0; ranked.len()];
    for i in (0..ranked.len()).rev() {
        score_sum_from_rank[i] = running_score_sum.add(ranked[i].1);
    }
    if !score_sum_from_rank[0].is_finite() {
        return Err(invalid(
            "weighting",
            format!("Total score overflow at month {month}"),
            "Scale down the scores",
        ));
    }
    let mut budget_after_caps = 1.0;
    let mut allocation_pool = None;
    for (i, (id, score)) in ranked.into_iter().enumerate() {
        let (pool_budget, pool_score_sum) =
            *allocation_pool.get_or_insert((budget_after_caps, score_sum_from_rank[i]));
        let uncapped_weight = pool_budget * (score / pool_score_sum);
        if !uncapped_weight.is_normal() || uncapped_weight <= 0.0 {
            return Err(invalid(
                "weighting",
                format!("Positive score lost its weight for {id} at month {month}"),
                "Reduce the score range",
            ));
        }
        let reason = if uncapped_weight > cap {
            budget_after_caps = (-(i as f64 + 1.0)).mul_add(cap, 1.0);
            allocation_pool = None;
            "capped"
        } else {
            "proportional"
        };
        decision
            .targets
            .insert(id.clone(), PortfolioWeight::new(uncapped_weight.min(cap)));
        decision.reasons.insert(id.clone(), reason.into());
    }
    Ok(decision)
}
