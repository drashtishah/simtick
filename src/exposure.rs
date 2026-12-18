//! Retrospective, single-driver activity studies. No plan or generator is mutated.
use crate::{Error, Result, numeric::sum};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    /// Calendar quarter in YYYY-Q1 through YYYY-Q4 form.
    #[schemars(regex(pattern = "^[0-9]{4}-Q[1-4]$"))]
    pub quarter: String,
    /// Simple year-on-year growth in percent, strictly above -100.
    #[schemars(extend("exclusiveMinimum" = -100))]
    pub driver_yoy_pct: f64,
    /// Same horizon, scope and units throughout the study.
    #[schemars(extend("exclusiveMinimum" = -100))]
    pub activity_yoy_pct: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Study {
    pub series: String,
    pub driver: String,
    pub activity: String,
    /// Last quarter included in estimation. All subsequent quarters are scored.
    #[schemars(regex(pattern = "^[0-9]{4}-Q[1-4]$"))]
    pub train_through: String,
    /// Consecutive observations, at least four for training and one for testing.
    #[schemars(length(min = 5, max = 400))]
    pub observations: Vec<Observation>,
}

#[derive(Debug, Serialize)]
pub struct Estimates {
    pub fitted: f64,
    pub unit: f64,
    pub previous: f64,
    pub train_mean: f64,
}

#[derive(Debug, Serialize)]
pub struct Score<'a> {
    #[serde(flatten)]
    pub observed: &'a Observation,
    pub prediction_pct: Estimates,
    pub absolute_error_pp: Estimates,
}

#[derive(Debug, Serialize)]
pub struct Stability {
    pub leave_one_out_min: f64,
    pub leave_one_out_max: f64,
    pub sign_flip: bool,
}

#[derive(Debug, Serialize)]
pub struct Report<'a> {
    pub scope: &'static str,
    pub series: &'a str,
    pub driver: &'a str,
    pub activity: &'a str,
    pub train_through: &'a str,
    pub training_count: usize,
    pub log_elasticity: f64,
    pub stability: Stability,
    pub train_mean_pct: f64,
    pub tests: Vec<Score<'a>>,
    pub mae_pp: Estimates,
    pub worst_error_pp: Estimates,
}

fn invalid(field: impl Into<String>, message: &str) -> Error {
    Error::new(
        "invalid_exposure",
        field,
        message,
        "See simtick exposure --example and docs/research/exposure.md.",
    )
}

fn ordinal(s: &str) -> Option<u32> {
    let [y @ .., b'-', b'Q', q @ b'1'..=b'4'] = s.as_bytes() else {
        return None;
    };
    if y.len() != 4 || !y.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let year = s[..4].parse::<u32>().ok()?;
    (year > 0).then_some(year * 4 + u32::from(*q - b'1'))
}

fn log_growth(pct: f64) -> f64 {
    // Near a total loss, dividing first would round away part of the remainder.
    if pct < -50. {
        ((100. + pct) / 100.).ln()
    } else {
        (pct / 100.).ln_1p()
    }
}

// Recompute on the retained rows. Subtracting a dominant point from a
// full-sample cross product can erase all the remaining information.
fn fit(rows: &[Observation], omit: Option<usize>) -> Result<f64> {
    let pairs = rows
        .iter()
        .enumerate()
        .filter(|(i, _)| Some(*i) != omit)
        .map(|(_, row)| {
            (
                log_growth(row.driver_yoy_pct),
                log_growth(row.activity_yoy_pct),
            )
        });
    let energy = sum(pairs.clone().map(|(x, _)| x * x));
    if energy <= 1e-12 {
        return Err(invalid(
            "observations",
            "Training driver has too little variation away from zero for the fit or a deletion check",
        ));
    }
    Ok(sum(pairs.map(|(x, y)| x * y)) / energy)
}

fn summarize(scores: &[Score<'_>], worst: bool) -> Result<Estimates> {
    let aggregate = |field: fn(&Estimates) -> f64| {
        let values = scores.iter().map(|row| field(&row.absolute_error_pp));
        let result = if worst {
            values.fold(0., f64::max)
        } else {
            sum(values) / scores.len() as f64
        };
        result
            .is_finite()
            .then_some(result)
            .ok_or_else(|| invalid("observations", "Error aggregation overflowed"))
    };
    Ok(Estimates {
        fitted: aggregate(|v| v.fitted)?,
        unit: aggregate(|v| v.unit)?,
        previous: aggregate(|v| v.previous)?,
        train_mean: aggregate(|v| v.train_mean)?,
    })
}

impl Study {
    /// Fit a through-origin log slope once and score conditional activity growth.
    /// Only the persistence benchmark reads earlier test outcomes.
    pub fn evaluate(&self) -> Result<Report<'_>> {
        for (field, value) in [
            ("series", &self.series),
            ("driver", &self.driver),
            ("activity", &self.activity),
        ] {
            if value.trim().is_empty() {
                return Err(invalid(field, "Provide a nonempty label"));
            }
        }
        let rows = &self.observations;
        if !(5..=400).contains(&rows.len()) {
            return Err(invalid(
                "observations",
                "Supply 5 to 400 consecutive quarters",
            ));
        }
        let mut previous = None;
        for (i, row) in rows.iter().enumerate() {
            let date = ordinal(&row.quarter);
            if date.is_none() || previous.is_some_and(|q| date != Some(q + 1)) {
                return Err(invalid(
                    format!("observations[{i}].quarter"),
                    "Expected consecutive calendar quarters in YYYY-Qn form",
                ));
            }
            previous = date;
            for (name, rate) in [
                ("driver_yoy_pct", row.driver_yoy_pct),
                ("activity_yoy_pct", row.activity_yoy_pct),
            ] {
                if !rate.is_finite() || rate <= -100. {
                    return Err(invalid(
                        format!("observations[{i}].{name}"),
                        "Expected finite growth above -100 percent",
                    ));
                }
            }
        }
        let n = rows
            .iter()
            .position(|r| r.quarter == self.train_through)
            .map(|i| i + 1)
            .filter(|n| (4..rows.len()).contains(n))
            .ok_or_else(|| {
                invalid(
                    "train_through",
                    "Leave at least four training quarters and one test quarter",
                )
            })?;
        let train = &rows[..n];
        let beta = fit(train, None)?;
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        for i in 0..n {
            let b = fit(train, Some(i))?;
            low = low.min(b);
            high = high.max(b);
        }
        let mean = sum(train.iter().map(|r| r.activity_yoy_pct)) / n as f64;
        if !mean.is_finite() {
            return Err(invalid("observations", "Training mean overflowed"));
        }
        let mut tests = Vec::new();
        for i in n..rows.len() {
            let row = &rows[i];
            let fitted = if beta == 1. {
                row.driver_yoy_pct
            } else {
                (beta * log_growth(row.driver_yoy_pct)).exp_m1() * 100.
            };
            if !fitted.is_finite() || fitted <= -100. {
                return Err(invalid(
                    format!("observations[{i}].driver_yoy_pct"),
                    "Implied growth is outside the representable range",
                ));
            }
            let prediction = Estimates {
                fitted,
                unit: row.driver_yoy_pct,
                previous: rows[i - 1].activity_yoy_pct,
                train_mean: mean,
            };
            let error = |x: f64| (x - row.activity_yoy_pct).abs();
            tests.push(Score {
                observed: row,
                absolute_error_pp: Estimates {
                    fitted: error(fitted),
                    unit: error(prediction.unit),
                    previous: error(prediction.previous),
                    train_mean: error(mean),
                },
                prediction_pct: prediction,
            });
        }
        Ok(Report {
            scope: "Conditional on observed same-quarter drivers. No forecast or change to scenario parameters.",
            series: &self.series,
            driver: &self.driver,
            activity: &self.activity,
            train_through: &self.train_through,
            training_count: n,
            log_elasticity: beta,
            stability: Stability {
                leave_one_out_min: low,
                leave_one_out_max: high,
                sign_flip: low < 0. && high > 0.,
            },
            train_mean_pct: mean,
            mae_pp: summarize(&tests, false)?,
            worst_error_pp: summarize(&tests, true)?,
            tests,
        })
    }
}
