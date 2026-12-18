//! Summaries use the post-trade value immediately before the interval as the base.
use crate::{
    Error, Result,
    backtest::Backtest,
    numeric::{Sum, sum},
    scenario::Scenario,
    units::{ReturnFraction, TradingCost, Turnover},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
    NetReturn,
    Turnover,
    MeanHhi,
    MaxDrawdown,
    Fees,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Measures {
    pub net_return: ReturnFraction,
    pub turnover: Turnover,
    pub mean_hhi: f64,
    pub max_drawdown: f64,
    pub fees: TradingCost,
}

impl Measures {
    pub fn get(&self, metric: Metric) -> f64 {
        match metric {
            Metric::NetReturn => self.net_return.value(),
            Metric::Turnover => self.turnover.value(),
            Metric::MeanHhi => self.mean_hhi,
            Metric::MaxDrawdown => self.max_drawdown,
            Metric::Fees => self.fees.value(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Period {
    pub phase: String,
    pub start: u32,
    pub end: u32,
    pub control: Measures,
    pub variant: Measures,
    pub primary_delta: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Pair {
    pub seed: u64,
    pub overall: Period,
    pub phases: Vec<Period>,
}

fn numeric_error() -> Error {
    Error::new(
        "analysis_range",
        "records",
        "Invalid interval or nonfinite result",
        "Check the history length and lower extreme model inputs",
    )
}

pub const TIE: f64 = 1e-12;

fn precision_error(start: u32, end: u32, message: &str) -> Error {
    Error::new(
        "analysis_precision",
        format!("months[{start}..{end}]"),
        message,
        "Shorten the interval or reduce extreme growth or fees. Check the effect independently before interpreting its sign",
    )
}

fn measure(path: &Backtest, start: u32, end: u32) -> Result<Measures> {
    let records = path
        .records
        .get(start as usize..=end as usize)
        .ok_or_else(numeric_error)?;
    if records.len() < 2 {
        return Err(numeric_error());
    }
    let opening_nav = records[0].nav;
    let mut peak_nav = opening_nav.value();
    let mut max_drawdown = 0.0_f64;
    let mut turnover = Sum::default();
    let mut fees = Sum::default();
    let mut total_hhi = Sum::default();
    for holding_month in records.windows(2) {
        // Concentration of positions actually held through the following return.
        let opening_record = &holding_month[0];
        total_hhi.add(sum(opening_record
            .weights
            .values()
            .map(|w| w.value() * w.value())));
        let closing_record = &holding_month[1];
        turnover.add(closing_record.turnover.value());
        fees.add(closing_record.cost.value());
        peak_nav = peak_nav.max(closing_record.nav.value());
        max_drawdown = max_drawdown.max(1.0 - closing_record.nav.value() / peak_nav);
    }
    let net_return = records.last().unwrap().nav.return_since(opening_nav);
    if net_return.value() == -1.0 || max_drawdown == 1.0 {
        return Err(precision_error(
            start,
            end,
            "A positive NAV rounded to a total loss",
        ));
    }
    let (turnover, fees, total_hhi) = (turnover.value(), fees.value(), total_hhi.value());
    if ![net_return.value(), turnover, fees, total_hhi, max_drawdown]
        .iter()
        .all(|v| v.is_finite())
    {
        return Err(numeric_error());
    }
    Ok(Measures {
        net_return,
        turnover: Turnover::new(turnover),
        mean_hhi: total_hhi / f64::from(end - start),
        max_drawdown,
        fees: TradingCost::new(fees),
    })
}

/// Screen a difference of returns, including a difference of two paired
/// effects. Supply every arm so that large common terms remain visible.
pub fn unresolved_return(delta: f64, months: u32, arms: &[ReturnFraction]) -> bool {
    let scale = arms.iter().fold(0.0_f64, |m, x| m.max(x.value().abs()));
    unresolved_at_scale(delta, months, scale)
}

impl Metric {
    /// The absolute tie tolerance can be smaller than one floating-point step.
    /// Supply all levels in the selected measure's units, before subtraction.
    pub fn unresolved_difference(self, delta: f64, months: u32, levels: &[f64]) -> bool {
        if !matches!(self, Self::NetReturn | Self::Fees) {
            return false;
        }
        let scale = levels.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
        unresolved_at_scale(delta, months, scale)
    }

    /// Two variant-minus-control effects share four potentially large terms.
    pub fn unresolved_change(self, left: &Period, right: &Period) -> bool {
        self.unresolved_difference(
            right.primary_delta - left.primary_delta,
            left.end
                .saturating_sub(left.start)
                .max(right.end.saturating_sub(right.start)),
            &[
                left.control.get(self),
                left.variant.get(self),
                right.control.get(self),
                right.variant.get(self),
            ],
        )
    }
}

fn unresolved_at_scale(delta: f64, months: u32, scale: f64) -> bool {
    let step = 8.0 * f64::EPSILON * scale;
    let resolution = step * f64::from(months);
    // Keep ordinary ties when an individual return resolves the tolerance.
    (step > TIE || delta.abs() > TIE) && delta.abs() <= resolution
}

pub fn compare(
    seed: u64,
    scenario: &Scenario,
    primary: Metric,
    control_backtest: &Backtest,
    variant_backtest: &Backtest,
) -> Result<Pair> {
    for path in [control_backtest, variant_backtest] {
        if path.records.len() != scenario.months() as usize + 1
            || path.records.iter().enumerate().any(|(i, r)| {
                r.month as usize != i || !r.nav.value().is_finite() || r.nav.value() <= 0.
            })
        {
            return Err(Error::new(
                "invalid_timeline",
                "records",
                "Missing or misaligned months, or invalid portfolio value",
                "Use one positive finite NAV per month from 0 through the end of the scenario",
            ));
        }
    }
    let period = |start, end, phase| {
        let control = measure(control_backtest, start, end)?;
        let variant = measure(variant_backtest, start, end)?;
        let primary_delta = variant.get(primary) - control.get(primary);
        // Conservative screening heuristic, not a formal forward error bound.
        // Two enormous, nearly equal wealth paths can lose the entire contrast.
        if primary.unresolved_difference(
            primary_delta,
            end - start,
            &[control.get(primary), variant.get(primary)],
        ) {
            return Err(precision_error(
                start,
                end,
                match primary {
                    Metric::Fees => "Fee difference is unresolved at this scale and horizon",
                    _ => "Return difference is unresolved at this scale and horizon",
                },
            ));
        }
        Ok(Period {
            phase,
            start,
            end,
            control,
            variant,
            primary_delta,
        })
    };
    let overall = period(0, scenario.months(), "overall".into())?;
    let mut phases = vec![];
    let mut start = 0;
    for phase in &scenario.phases {
        let end = start + phase.months;
        phases.push(period(start, end, phase.name.clone())?);
        start = end;
    }
    Ok(Pair {
        seed,
        overall,
        phases,
    })
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Distribution {
    pub count: usize,
    pub mean: f64,
    pub sample_sd: Option<f64>,
    pub monte_carlo_se: Option<f64>,
    pub min: f64,
    pub max: f64,
    pub positive: usize,
    pub negative: usize,
    pub within_tolerance: usize,
}

pub fn summarize(values: &[f64]) -> Result<Distribution> {
    if values.is_empty() || values.iter().any(|v| !v.is_finite()) {
        return Err(numeric_error());
    }
    // Center on the first value to retain variation around a large offset.
    let largest_abs_value = values.iter().fold(0.0_f64, |a, x| a.max(x.abs()));
    // Scale by powers of two only for extreme exponents. Divide after
    // summation so cancellation acts on the original significands.
    let scale = if largest_abs_value > 1e150 {
        2.0_f64.powi(512)
    } else if largest_abs_value < 1e-150 {
        2.0_f64.powi(-512)
    } else {
        1.0
    };
    let scaled_values = || values.iter().map(|x| x / scale);
    let first_scaled_value = values[0] / scale;
    let n = values.len() as f64;
    let centered_mean = sum(scaled_values().map(|x| x - first_scaled_value)) / n;
    let sample_sd = if values.len() > 1 {
        // hypot avoids squaring large residuals before scaling.
        let residual_norm = scaled_values().fold(0.0_f64, |acc, d| {
            acc.hypot((d - first_scaled_value) - centered_mean)
        });
        Some(residual_norm / (n - 1.).sqrt() * scale)
    } else {
        None
    };
    // Try the original scale first. Rescaling a very small surviving
    // term alongside two huge opposite terms can round it away.
    let total = sum(values.iter().copied());
    let mean = if total.is_finite() {
        total / n
    } else {
        sum(scaled_values()) / n * scale
    };
    let mut distribution = Distribution {
        count: values.len(),
        mean,
        sample_sd,
        monte_carlo_se: sample_sd.map(|sd| sd / n.sqrt()),
        min: f64::INFINITY,
        max: f64::NEG_INFINITY,
        positive: 0,
        negative: 0,
        within_tolerance: 0,
    };
    for &value in values {
        distribution.min = distribution.min.min(value);
        distribution.max = distribution.max.max(value);
        if value > TIE {
            distribution.positive += 1;
        } else if value < -TIE {
            distribution.negative += 1;
        } else {
            distribution.within_tolerance += 1;
        }
    }
    if !distribution.mean.is_finite() || sample_sd.is_some_and(|s| !s.is_finite()) {
        return Err(numeric_error());
    }
    distribution.mean = distribution.mean.clamp(distribution.min, distribution.max);
    Ok(distribution)
}
