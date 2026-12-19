//! Resolve the treatment before generating a path. An experiment has exactly one control.
use crate::{
    Error, Result,
    analysis::Metric,
    backtest::Strategy,
    scenario::{Phase, Scenario},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    #[schemars(extend("const" = 1))]
    pub schema_version: u32,
    pub question: String,
    pub hypothesis: String,
    pub primary: Metric,
    #[schemars(length(min = 1, max = 10000), extend("uniqueItems" = true))]
    pub seeds: Vec<u64>,
    pub scenario: Scenario,
    pub control: Strategy,
    pub comparison: Comparison,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Comparison {
    Rule {
        #[serde(deserialize_with = "field_name")]
        #[schemars(with = "StrategyField")]
        field: StrategyField,
        variant: Strategy,
    },
    Scenario {
        #[serde(deserialize_with = "field_name")]
        #[schemars(with = "PhaseField")]
        field: PhaseField,
        values: Vec<f64>,
    },
    SectorGrowth {
        sector: String,
        values: Vec<f64>,
    },
}

/// One top-level setting in the resolved strategy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StrategyField {
    Weighting,
    TopK,
    Cap,
    RebalanceMonths,
    SignalLagMonths,
    CostBps,
}

// Serde also accepts unit variants as objects like {"cap":null}. Plans require a string.
fn field_name<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> std::result::Result<T, D::Error> {
    use serde::de::IntoDeserializer;
    T::deserialize(String::deserialize(deserializer)?.into_deserializer())
}

impl StrategyField {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Weighting => "weighting",
            Self::TopK => "top_k",
            Self::Cap => "cap",
            Self::RebalanceMonths => "rebalance_months",
            Self::SignalLagMonths => "signal_lag_months",
            Self::CostBps => "cost_bps",
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PhaseField {
    CarbonPrice,
    MonthlyGrowth,
}

pub struct Design {
    pub change: Value,
    pub strategy: Strategy,
    // None means reuse the same Market object for both strategies.
    pub alternative: Option<Scenario>,
}

fn invalid(field: &str, problem: impl Into<String>, hint: &str) -> Error {
    Error::new("invalid_experiment", field, problem, hint)
}

fn check_strategy(strategy: &Strategy, scenario: &Scenario, at: &str) -> Result<()> {
    strategy
        .validate(scenario.companies.len())
        .and_then(|()| strategy.check_sectors(scenario.companies.iter().map(|c| c.sector.as_str())))
        .map_err(|mut e| {
            e.field = format!("{at}.{}", e.field.trim_start_matches("strategy."));
            e
        })
}

impl Plan {
    pub fn validate(&self) -> Result<Design> {
        if self.schema_version != 1 {
            return Err(invalid(
                "schema_version",
                "Unsupported plan version",
                "Use 1 and check simtick schema",
            ));
        }
        for (field, value) in [
            ("question", &self.question),
            ("hypothesis", &self.hypothesis),
        ] {
            if value.trim().is_empty() {
                return Err(invalid(
                    field,
                    "Blank research statement",
                    "Write down the question and expected outcome",
                ));
            }
        }
        if self.seeds.is_empty()
            || self.seeds.len() > 10_000
            || self.seeds.iter().collect::<BTreeSet<_>>().len() != self.seeds.len()
        {
            return Err(invalid(
                "seeds",
                "Empty, repeated or excessive seed list",
                "Use 1 to 10000 distinct unsigned integers",
            ));
        }
        let scenario = &self.scenario;
        scenario.validate().map_err(|e| e.at("scenario"))?;
        if !scenario.generation.is_fictional()
            && matches!(
                self.comparison,
                Comparison::Scenario {
                    field: PhaseField::MonthlyGrowth,
                    ..
                } | Comparison::SectorGrowth { .. }
            )
        {
            return Err(invalid(
                "comparison.field",
                "Cannot replace growth under a declared generation mode",
                "Use a rule or carbon-price comparison, or specify fictional rates",
            ));
        }
        check_strategy(&self.control, scenario, "control")?;
        match &self.comparison {
            Comparison::Rule { field, variant } => {
                check_strategy(variant, scenario, "comparison.variant")?;
                let field = field.as_str();
                let control_fields = json!(self.control);
                let variant_fields = json!(variant);
                let changed_fields: Vec<_> = control_fields
                    .as_object()
                    .unwrap()
                    .keys()
                    .map(String::as_str)
                    .filter(|k| control_fields[*k] != variant_fields[*k])
                    .collect();
                if changed_fields != [field] {
                    return Err(Error::new(
                        "uncontrolled_comparison",
                        "comparison.field",
                        format!(
                            "Declared {field:?}, observed {changed_fields:?} after resolving defaults"
                        ),
                        "Copy control to comparison.variant and modify exactly the declared top-level strategy field",
                    ));
                }
                Ok(Design {
                    change: json!({"kind":"rule","field":field,"control":control_fields[field],"variant":variant_fields[field]}),
                    strategy: variant.clone(),
                    alternative: None,
                })
            }
            Comparison::Scenario { field, values } => self.phase_design(
                values,
                json!({"kind":"scenario","field":field}),
                |phase, value| {
                    std::mem::replace(
                        match field {
                            PhaseField::CarbonPrice => &mut phase.carbon_price,
                            PhaseField::MonthlyGrowth => &mut phase.monthly_growth,
                        },
                        value,
                    )
                },
            ),
            Comparison::SectorGrowth { sector, values } => {
                if !scenario.companies.iter().any(|c| c.sector == *sector) {
                    return Err(invalid(
                        "comparison.sector",
                        "Unknown sector",
                        "Match a company sector exactly",
                    ));
                }
                self.phase_design(
                    values,
                    json!({"kind":"sector_growth","sector":sector}),
                    |phase, value| {
                        let original = phase.growth_for(sector);
                        phase.sector_growth.insert(sector.clone(), value);
                        original
                    },
                )
            }
        }
    }

    fn phase_design(
        &self,
        values: &[f64],
        mut change: Value,
        replace: impl Fn(&mut Phase, f64) -> f64,
    ) -> Result<Design> {
        let mut alternative = self.scenario.clone();
        if values.len() != alternative.phases.len() {
            return Err(invalid(
                "comparison.values",
                "Phase count mismatch",
                "Set one number for each phase in order",
            ));
        }
        let original: Vec<_> = alternative
            .phases
            .iter_mut()
            .zip(values)
            .map(|(phase, &value)| replace(phase, value))
            .collect();
        alternative.validate().map_err(|mut e| {
            // The base was valid, so this points at the overridden phase.
            if let Some((phase, _)) = e.field.split_once('.') {
                e.field = phase.replace("phases", "comparison.values");
            }
            e
        })?;
        // A common rate can be masked by overrides for every company.
        let effective = self
            .scenario
            .phases
            .iter()
            .zip(&alternative.phases)
            .any(|(a, b)| {
                a.carbon_price != b.carbon_price
                    || self
                        .scenario
                        .companies
                        .iter()
                        .any(|c| a.growth_for(&c.sector) != b.growth_for(&c.sector))
            });
        if !effective {
            return Err(invalid(
                "comparison.values",
                "No change",
                "Change at least one effective phase value",
            ));
        }
        change["control"] = json!(original);
        change["variant"] = json!(values);
        Ok(Design {
            change,
            alternative: Some(alternative),
            strategy: self.control.clone(),
        })
    }
}
