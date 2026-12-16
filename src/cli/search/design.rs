//! Declaration and selection policy. No run storage or seed generation here.
use super::super::examples::{Example, example};
use super::mismatch;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use simtick::{
    Error, Result,
    analysis::{Metric, TIE, unresolved_return},
    backtest::Strategy,
    experiment::{Comparison, Plan},
    units::ReturnFraction,
};
use std::collections::HashSet;

#[derive(Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(in crate::cli) enum Prefer {
    Higher,
    Lower,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(in crate::cli) struct Search {
    /// Candidate zero and the common control, discovery seeds and primary metric.
    pub(super) plan: Plan,
    #[schemars(length(min = 1))]
    pub(super) additional_variants: Vec<Strategy>,
    pub(super) prefer: Prefer,
    #[schemars(range(min = 1, max = 10000))]
    pub(super) holdout_count: usize,
}

pub(in crate::cli) fn demo() -> Result<Value> {
    let mut plan = example(Example::Cap)?;
    plan.question = "After selecting a cap, how does its mean HHI compare with uncapped weights on fresh paths?".into();
    plan.hypothesis = "Tighter caps reduce mean holding-period HHI.".into();
    let additional_variant = Strategy {
        cap: Some(simtick::units::PortfolioWeight::new(0.3)),
        ..plan.control.clone()
    };
    Ok(json!(Search {
        plan,
        additional_variants: vec![additional_variant],
        prefer: Prefer::Lower,
        holdout_count: 8
    }))
}

fn invalid(field: &str, message: &str) -> Error {
    Error::new(
        "invalid_search",
        field,
        message,
        "Start with simtick search --example. Keep one common control, field and primary metric. Use a noisy scenario",
    )
}

impl Search {
    pub(super) fn validate(&self) -> Result<()> {
        self.plan.validate().map_err(|e| e.at("plan"))?;
        let Comparison::Rule { variant, .. } = &self.plan.comparison else {
            return Err(invalid(
                "plan.comparison",
                "Search requires a rule comparison",
            ));
        };
        let noise = &self.plan.scenario.noise;
        if noise.market == 0. && noise.company == 0. && noise.sector == 0. {
            return Err(invalid(
                "plan.scenario.noise",
                "All seeds would repeat the same market",
            ));
        }
        if !(1..=10_000).contains(&self.holdout_count) {
            return Err(invalid(
                "holdout_count",
                "Choose 1 to 10000 fresh histories",
            ));
        }
        if self.additional_variants.is_empty() {
            return Err(invalid(
                "additional_variants",
                "Provide at least one additional rule",
            ));
        }
        let mut seen_variants = HashSet::from([json!(variant)]);
        for (i, rule) in self.additional_variants.iter().enumerate() {
            let field = format!("additional_variants[{i}]");
            if !seen_variants.insert(json!(rule)) {
                return Err(invalid(&field, "Duplicate candidate"));
            }
            self.candidate(i + 1).validate().map_err(|mut e| {
                e.field = match e.field.strip_prefix("comparison.variant.") {
                    Some(suffix) => format!("{field}.{suffix}"),
                    None => field,
                };
                e
            })?;
        }
        Ok(())
    }

    pub(super) fn candidate(&self, index: usize) -> Plan {
        let mut plan = self.plan.clone();
        if index > 0
            && let Comparison::Rule { variant, .. } = &mut plan.comparison
        {
            *variant = self.additional_variants[index - 1].clone();
        }
        plan
    }

    pub(super) fn winner(&self, discovery_means: &[f64]) -> Result<usize> {
        let score = |variant_mean: f64| match self.prefer {
            Prefer::Higher => variant_mean,
            Prefer::Lower => -variant_mean,
        };
        let (leader_index, best_score) = discovery_means
            .iter()
            .copied()
            .map(score)
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .ok_or_else(|| mismatch("discovery"))?;
        if matches!(self.plan.primary, Metric::NetReturn)
            && discovery_means
                .iter()
                .enumerate()
                .any(|(i, &variant_mean)| {
                    i != leader_index
                        && unresolved_return(
                            best_score - score(variant_mean),
                            self.plan.scenario.months(),
                            &[
                                ReturnFraction::new(best_score),
                                ReturnFraction::new(variant_mean),
                            ],
                        )
                })
        {
            return Err(Error::new(
                "analysis_precision",
                "discovery",
                "Cannot resolve the best mean returns at this scale",
                "Inspect the discovery paths. Reduce extreme growth or shorten the horizon before a new search",
            ));
        }
        // Compare to a single anchor so near ties cannot chain.
        discovery_means
            .iter()
            .position(|&variant_mean| best_score - score(variant_mean) <= TIE)
            .ok_or_else(|| mismatch("discovery"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ties_are_anchored_to_the_best_and_unresolved_returns_stop_selection() {
        let mut search: Search = serde_json::from_value(demo().unwrap()).unwrap();
        assert_eq!(search.winner(&[1.5 * TIE, 0.75 * TIE, 0.0]).unwrap(), 1);
        search.prefer = Prefer::Higher;
        assert_eq!(search.winner(&[0.0, TIE]).unwrap(), 0);
        assert_eq!(search.winner(&[0.0, TIE.next_up()]).unwrap(), 1);
        assert_eq!(search.winner(&[0.0, 0.75 * TIE, 1.5 * TIE]).unwrap(), 1);
        search.plan.primary = Metric::NetReturn;
        // At this scale the spacing exceeds the tie tolerance. The leader
        // itself must be excluded, but a second indistinguishable arm fails.
        assert_eq!(search.winner(&[1e9, 0.0]).unwrap(), 0);
        assert_eq!(
            search.winner(&[1e9, 1e9]).unwrap_err().code,
            "analysis_precision"
        );
    }
}
