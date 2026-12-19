//! Group actual marked and closing holdings. A budget applies only to the
//! account that declared it, even when both accounts share a stock universe.
use super::inspect::Close;
use serde::Serialize;
use simtick::{
    Error, Result,
    analysis::{TIE, unresolved_return},
    backtest::sum_weights,
    experiment::{Comparison, Plan},
    scenario::Company,
    units::{PortfolioWeight, ReturnFraction},
};
use std::collections::BTreeMap;

type Weights = BTreeMap<String, PortfolioWeight>;

pub(super) struct Sectors<'a> {
    companies: &'a [Company],
    groups: BTreeMap<&'a str, Vec<&'a str>>,
    control: Option<Weights>,
    variant: Option<Weights>,
}

#[derive(Serialize)]
pub(super) struct Exposure {
    month: u32,
    control_rebalanced: bool,
    variant_rebalanced: bool,
    gross_active_return: Option<f64>,
    pub(super) net_active_return: Option<f64>,
    sectors: BTreeMap<String, Sector>,
}

#[derive(Serialize)]
struct Sector {
    control_budget: Option<f64>,
    variant_budget: Option<f64>,
    pre_trade: Option<Allocation>,
    after_trade: Allocation,
}

#[derive(Serialize)]
struct Allocation {
    control: f64,
    variant: f64,
    active: f64,
    control_drift: Option<f64>,
    variant_drift: Option<f64>,
}

fn active_return(control: ReturnFraction, variant: ReturnFraction) -> Option<f64> {
    let delta = variant.value() - control.value();
    // A positive NAV can round to an apparent total loss.
    (control.value() > -1.
        && variant.value() > -1.
        && delta.is_finite()
        && !unresolved_return(delta, 1, &[control, variant]))
    .then_some(delta)
}

impl<'a> Sectors<'a> {
    pub(super) fn from_plan(plan: &'a Plan) -> Option<Self> {
        let control = plan.control.weighting.sector_targets();
        let variant = match &plan.comparison {
            Comparison::Rule { variant, .. } => variant.weighting.sector_targets(),
            Comparison::Scenario { .. } | Comparison::SectorGrowth { .. } => control.clone(),
        };
        if control.is_none() && variant.is_none() {
            return None;
        }
        let companies = &plan.scenario.companies;
        let mut groups: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for company in companies {
            groups.entry(&company.sector).or_default().push(&company.id);
        }
        for ids in groups.values_mut() {
            ids.sort_unstable();
        }
        Some(Self {
            companies,
            groups,
            control,
            variant,
        })
    }

    // Inspect checks file digests, but unlike attribution it does not replay.
    fn check(&self, point: &Close<'_>, month: u32) -> Result<()> {
        let valid = |weights: &Weights| {
            weights.len() == self.companies.len()
                && self.companies.iter().all(|c| weights.contains_key(&c.id))
                && weights
                    .values()
                    .all(|w| (0.0..=1.0 + TIE).contains(&w.value()))
                && (sum_weights(weights.values().copied()) - 1.).abs() <= TIE
        };
        let record = point.record;
        let opening = record.month == 0;
        if record.month != month
            || point.frame.stocks.len() != self.companies.len()
            || point
                .frame
                .stocks
                .iter()
                .zip(self.companies)
                .any(|(s, c)| s.id != c.id || s.sector != c.sector)
            || record.pre_nav.value() <= 0.
            || !valid(&record.weights)
            || (opening
                && (!record.pre_weights.is_empty()
                    || record.pre_nav.value() != 1.
                    || record.nav.value() != 1.))
            || (!opening && !valid(&record.pre_weights))
        {
            return Err(Error::new(
                "invalid_evidence",
                format!("sector_exposure[{}]", record.month),
                "Inconsistent holdings or sector assignments at this close",
                "Verify the market and account records against the plan",
            ));
        }
        Ok(())
    }

    pub(super) fn at(&self, control: &Close<'_>, variant: &Close<'_>) -> Result<Exposure> {
        let a = control.record;
        let b = variant.record;
        self.check(control, a.month)?;
        self.check(variant, a.month)?;
        let mut sectors = BTreeMap::new();
        for (&name, ids) in &self.groups {
            let budget = |map: Option<&Weights>| map.and_then(|m| m.get(name)).map(|w| w.value());
            let control_budget = budget(self.control.as_ref());
            let variant_budget = budget(self.variant.as_ref());
            let allocation = |left: &Weights, right: &Weights| {
                // Both maps were checked against all plan IDs above.
                let total = |weights: &Weights| sum_weights(ids.iter().map(|&id| weights[id]));
                let control = total(left);
                let variant = total(right);
                Allocation {
                    control,
                    variant,
                    active: variant - control,
                    control_drift: control_budget.map(|target| control - target),
                    variant_drift: variant_budget.map(|target| variant - target),
                }
            };
            sectors.insert(
                name.to_owned(),
                Sector {
                    control_budget,
                    variant_budget,
                    pre_trade: (a.month != 0).then(|| allocation(&a.pre_weights, &b.pre_weights)),
                    after_trade: allocation(&a.weights, &b.weights),
                },
            );
        }
        Ok(Exposure {
            month: a.month,
            control_rebalanced: a.rebalanced,
            variant_rebalanced: b.rebalanced,
            gross_active_return: active_return(control.gross_return, variant.gross_return),
            net_active_return: active_return(control.net_return, variant.net_return),
            sectors,
        })
    }
}
