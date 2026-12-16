//! Summaries use the post-trade value immediately before the interval as the base.
use crate::{
    Error, Result,
    backtest::Backtest,
    numeric::{Sum, sum},
    scenario::Scenario,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, JsonSchema)]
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
    pub net_return: f64,
    pub turnover: f64,
    pub mean_hhi: f64,
    pub max_drawdown: f64,
    pub fees: f64,
}

impl Measures {
    pub fn get(&self, metric: Metric) -> f64 {
        match metric {
            Metric::NetReturn => self.net_return,
            Metric::Turnover => self.turnover,
            Metric::MeanHhi => self.mean_hhi,
            Metric::MaxDrawdown => self.max_drawdown,
            Metric::Fees => self.fees,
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
    let opening = records[0].nav;
    let mut peak = opening;
    let mut drawdown = 0.0_f64;
    let mut turnover = Sum::default();
    let mut fees = Sum::default();
    let mut hhi = Sum::default();
    for pair in records.windows(2) {
        // Concentration of positions actually held through the following return.
        hhi.add(sum(pair[0].weights.values().map(|w| w * w)));
        let r = &pair[1];
        turnover.add(r.turnover);
        fees.add(r.cost);
        peak = peak.max(r.nav);
        drawdown = drawdown.max(1.0 - r.nav / peak);
    }
    let net_return = records.last().unwrap().nav / opening - 1.0;
    if net_return == -1.0 || drawdown == 1.0 {
        return Err(precision_error(
            start,
            end,
            "A positive NAV rounded to a total loss",
        ));
    }
    let (turnover, fees, hhi) = (turnover.value(), fees.value(), hhi.value());
    if ![net_return, turnover, fees, hhi, drawdown]
        .iter()
        .all(|v| v.is_finite())
    {
        return Err(numeric_error());
    }
    Ok(Measures {
        net_return,
        turnover,
        mean_hhi: hhi / f64::from(end - start),
        max_drawdown: drawdown,
        fees,
    })
}

/// Screen a difference of returns, including a difference of two paired
/// effects. Supply every arm so that large common terms remain visible.
pub fn unresolved_return(delta: f64, months: u32, arms: &[f64]) -> bool {
    let scale = arms.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    let step = 8.0 * f64::EPSILON * scale;
    let resolution = step * f64::from(months);
    // Keep ordinary ties when an individual return resolves the tolerance.
    (step > TIE || delta.abs() > TIE) && delta.abs() <= resolution
}

pub fn compare(
    seed: u64,
    scenario: &Scenario,
    primary: Metric,
    a: &Backtest,
    b: &Backtest,
) -> Result<Pair> {
    for path in [a, b] {
        if path.records.len() != scenario.months() as usize + 1
            || path
                .records
                .iter()
                .enumerate()
                .any(|(i, r)| r.month as usize != i || !r.nav.is_finite() || r.nav <= 0.)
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
        let control = measure(a, start, end)?;
        let variant = measure(b, start, end)?;
        let primary_delta = variant.get(primary) - control.get(primary);
        // Conservative screening heuristic, not a formal forward error bound.
        // Two enormous, nearly equal wealth paths can lose the entire contrast.
        if matches!(primary, Metric::NetReturn)
            && unresolved_return(
                primary_delta,
                end - start,
                &[control.net_return, variant.net_return],
            )
        {
            return Err(precision_error(
                start,
                end,
                "Return difference is unresolved at this scale and horizon",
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
    for p in &scenario.phases {
        let end = start + p.months;
        phases.push(period(start, end, p.name.clone())?);
        start = end;
    }
    Ok(Pair {
        seed,
        overall,
        phases,
    })
}

#[derive(Debug, Serialize)]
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

pub fn summarize(deltas: &[f64]) -> Result<Distribution> {
    if deltas.is_empty() || deltas.iter().any(|v| !v.is_finite()) {
        return Err(numeric_error());
    }
    // Center on the first difference to retain variation around a large offset.
    let largest = deltas.iter().fold(0.0_f64, |a, x| a.max(x.abs()));
    // Scale by powers of two only for extreme exponents. Divide after
    // summation so cancellation acts on the original significands.
    let scale = if largest > 1e150 {
        2.0_f64.powi(512)
    } else if largest < 1e-150 {
        2.0_f64.powi(-512)
    } else {
        1.0
    };
    let scaled = || deltas.iter().map(|x| x / scale);
    let origin = deltas[0] / scale;
    let n = deltas.len() as f64;
    let centered_mean = sum(scaled().map(|x| x - origin)) / n;
    let sample_sd = if deltas.len() > 1 {
        // hypot avoids squaring large residuals before scaling.
        let norm = scaled().fold(0.0_f64, |acc, d| acc.hypot((d - origin) - centered_mean));
        Some(norm / (n - 1.).sqrt() * scale)
    } else {
        None
    };
    // Try the original scale first. Rescaling a very small surviving
    // term alongside two huge opposite terms can round it away.
    let total = sum(deltas.iter().copied());
    let mean = if total.is_finite() {
        total / n
    } else {
        sum(scaled()) / n * scale
    };
    let mut d = Distribution {
        count: deltas.len(),
        mean,
        sample_sd,
        monte_carlo_se: sample_sd.map(|sd| sd / n.sqrt()),
        min: f64::INFINITY,
        max: f64::NEG_INFINITY,
        positive: 0,
        negative: 0,
        within_tolerance: 0,
    };
    for &v in deltas {
        d.min = d.min.min(v);
        d.max = d.max.max(v);
        if v > TIE {
            d.positive += 1;
        } else if v < -TIE {
            d.negative += 1;
        } else {
            d.within_tolerance += 1;
        }
    }
    if !d.mean.is_finite() || sample_sd.is_some_and(|s| !s.is_finite()) {
        return Err(numeric_error());
    }
    d.mean = d.mean.clamp(d.min, d.max);
    Ok(d)
}
