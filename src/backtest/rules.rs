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
    /// Rank positive scores independently inside each declared sector.
    Sector(
        #[serde(deserialize_with = "named_sector")]
        #[schemars(with = "SectorSelection")]
        SectorSelection,
    ),
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SectorSelection {
    /// Fraction of the entire account assigned to each sector at a reset.
    #[serde(deserialize_with = "unique_budgets")]
    #[schemars(with = "BTreeMap<String, f64>")]
    pub budgets: BTreeMap<String, PortfolioWeight>,
    pub score: Expr,
    #[serde(default)]
    #[schemars(range(min = 1))]
    pub top_per_sector: Option<usize>,
}

// Serde also accepts positional arrays for structs. Preserve the schema's
// named fields and duplicate detection without a lossy JSON value round trip.
fn named_sector<'de, D: serde::Deserializer<'de>>(
    reader: D,
) -> std::result::Result<SectorSelection, D::Error> {
    use serde::de::{MapAccess, Visitor, value::MapAccessDeserializer};
    struct Named;
    impl<'de> Visitor<'de> for Named {
        type Value = SectorSelection;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("a sector rule with named fields")
        }
        fn visit_map<A: MapAccess<'de>>(
            self,
            map: A,
        ) -> std::result::Result<Self::Value, A::Error> {
            SectorSelection::deserialize(MapAccessDeserializer::new(map))
        }
    }
    reader.deserialize_map(Named)
}

// Validation tolerates rounded input. Never invest the rounding residual
// anew at every close. Use this same target for reporting and allocation.
fn normalized(budgets: &BTreeMap<String, PortfolioWeight>) -> BTreeMap<String, PortfolioWeight> {
    let total = super::sum_weights(budgets.values().copied());
    budgets
        .iter()
        .map(|(name, weight)| (name.clone(), PortfolioWeight::new(weight.value() / total)))
        .collect()
}

impl Weighting {
    /// Effective sector fractions of a validated strategy, after rounding correction.
    pub fn sector_targets(&self) -> Option<BTreeMap<String, PortfolioWeight>> {
        match self {
            Self::Sector(rule) => Some(normalized(&rule.budgets)),
            _ => None,
        }
    }
}

// Do not let the JSON map keep only the last of two conflicting mandates.
fn unique_budgets<'de, D: serde::Deserializer<'de>>(
    reader: D,
) -> std::result::Result<BTreeMap<String, PortfolioWeight>, D::Error> {
    use serde::de::{Error as _, MapAccess, Visitor};
    struct Budgets;
    impl<'de> Visitor<'de> for Budgets {
        type Value = BTreeMap<String, PortfolioWeight>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("one target weight per sector")
        }
        fn visit_map<A: MapAccess<'de>>(
            self,
            mut map: A,
        ) -> std::result::Result<Self::Value, A::Error> {
            let mut weights = BTreeMap::new();
            while let Some((sector, weight)) = map.next_entry()? {
                if weights.insert(sector, weight).is_some() {
                    return Err(A::Error::custom("duplicate sector budget"));
                }
            }
            Ok(weights)
        }
    }
    reader.deserialize_map(Budgets)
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
        match &self.weighting {
            Weighting::Sector(SectorSelection {
                budgets,
                score,
                top_per_sector,
            }) => {
                if self.cap.is_some() || self.top_k.is_some() {
                    return Err(invalid(
                        "weighting.sector",
                        "Global cap and top_k cannot be combined with sector budgets",
                        "Omit both and use top_per_sector for a local cutoff",
                    ));
                }
                if matches!(top_per_sector, Some(k) if *k == 0 || *k > universe) {
                    return Err(invalid(
                        "weighting.sector.top_per_sector",
                        "Invalid sector cutoff",
                        "Choose a positive count up to the universe size, or omit for all positive scores",
                    ));
                }
                if budgets.is_empty()
                    || budgets.len() > universe
                    || budgets.iter().any(|(name, w)| {
                        name.trim().is_empty()
                            || name.len() > 96
                            || !w.value().is_normal()
                            || w.value() <= 0.
                            || w.value() > 1.
                    })
                    || (super::sum_weights(budgets.values().copied()) - 1.).abs() > 1e-12
                {
                    return Err(invalid(
                        "weighting.sector.budgets",
                        "Invalid sector budgets",
                        "Declare a positive weight for every sector, summing to one within 1e-12",
                    ));
                }
                score.validate(1, &mut 255)?;
            }
            Weighting::Score(expr) => expr.validate(1, &mut 255)?,
            _ => {}
        }
        Ok(())
    }

    pub(crate) fn check_sectors<'a>(&self, labels: impl Iterator<Item = &'a str>) -> Result<()> {
        if let Weighting::Sector(SectorSelection { budgets, .. }) = &self.weighting {
            let actual: std::collections::BTreeSet<_> = labels.collect();
            if !actual.into_iter().eq(budgets.keys().map(String::as_str)) {
                return Err(invalid(
                    "weighting.sector.budgets",
                    "Sector budgets differ from the stock universe",
                    "Match the sector names exactly, with no missing or extra sectors",
                ));
            }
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
    if let Weighting::Sector(SectorSelection {
        budgets,
        top_per_sector,
        ..
    }) = &rule.weighting
    {
        rule.check_sectors(stocks.iter().map(|s| s.sector.as_str()))?;
        let mut groups = BTreeMap::<&str, Vec<&Stock>>::new();
        for stock in stocks {
            groups.entry(&stock.sector).or_default().push(stock);
        }
        let targets = normalized(budgets);
        for (name, members) in groups {
            let mut group = allocate(members, rule, *top_per_sector, month).map_err(|mut e| {
                e.message = format!("Sector {name} at signal month {month}. {}", e.message);
                e
            })?;
            let budget = targets[name].value();
            for weight in group.targets.values_mut() {
                let scaled = weight.value() * budget;
                if weight.value() > 0. && !scaled.is_normal() {
                    return Err(invalid(
                        "weighting.sector.budgets",
                        format!("Lost positive weight in {name} at month {month}"),
                        "Reduce the score and budget range",
                    ));
                }
                *weight = PortfolioWeight::new(scaled);
            }
            decision.targets.extend(group.targets);
            decision.scores.extend(group.scores);
            decision.reasons.extend(group.reasons);
        }
        reconcile_budget(&mut decision)?;
        return Ok(decision);
    }
    allocate(stocks, rule, rule.top_k, month)
}

// A one-bit deficit at every reset compounds even with flat prices. Include
// the unit budget inside the compensated sum to retain the low bits of the
// residual. Assign it only to the largest position, with ID as the tie break.
fn reconcile_budget(decision: &mut Decision) -> Result<()> {
    let weights = &mut decision.targets;
    if super::sum_weights(weights.values().copied()) == 1. {
        return Ok(());
    }
    let precision = || {
        invalid(
            "weighting.sector.budgets",
            "Sector allocation precision loss",
            "Reduce the score range",
        )
    };
    let residual = crate::numeric::sum(weights.values().map(|w| w.value()).chain([-1.]));
    let largest = weights
        .values_mut()
        .max_by(|a, b| a.value().total_cmp(&b.value()))
        .ok_or_else(precision)?;
    let corrected = largest.value() - residual;
    if !(0.0..=1.0).contains(&corrected) || !corrected.is_normal() {
        return Err(precision());
    }
    *largest = PortfolioWeight::new(corrected);
    if super::sum_weights(weights.values().copied()) != 1. {
        return Err(precision());
    }
    Ok(())
}

// Share cutoff, tie, score and normalization semantics across both universes.
fn allocate<'a>(
    stocks: impl IntoIterator<Item = &'a Stock>,
    rule: &Strategy,
    top_k: Option<usize>,
    month: u32,
) -> Result<Decision> {
    let mut decision = Decision::default();
    let mut ranked = Vec::new();
    for stock in stocks {
        let score = match &rule.weighting {
            Weighting::Market => Expr::MarketCap.eval(stock),
            Weighting::Equal => Some(1.0),
            Weighting::Score(expr) | Weighting::Sector(SectorSelection { score: expr, .. }) => {
                expr.eval(stock)
            }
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
    if let Some(k) = top_k {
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
