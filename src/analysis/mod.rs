//! Summaries use the post-trade value immediately before the interval as the base.
use crate::{Error, Result, backtest::Backtest, scenario::Scenario};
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
    fn get(&self, metric: Metric) -> f64 {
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
    let mut turnover = 0.0;
    let mut fees = 0.0;
    let mut hhi = 0.0;
    for pair in records.windows(2) {
        // Concentration of positions actually held through the following return.
        hhi += pair[0].weights.values().map(|w| w * w).sum::<f64>();
        let r = &pair[1];
        turnover += r.turnover;
        fees += r.cost;
        peak = peak.max(r.nav);
        drawdown = drawdown.max(1.0 - r.nav / peak);
    }
    let net_return = records.last().unwrap().nav / opening - 1.0;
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
    pub min: f64,
    pub max: f64,
    pub positive: usize,
    pub negative: usize,
    pub within_tolerance: usize,
}

pub fn summarize(deltas: &[f64]) -> Result<Distribution> {
    let mut d = Distribution {
        count: deltas.len(),
        mean: 0.0,
        min: f64::INFINITY,
        max: f64::NEG_INFINITY,
        positive: 0,
        negative: 0,
        within_tolerance: 0,
    };
    for &v in deltas {
        d.mean += v / d.count as f64;
        d.min = d.min.min(v);
        d.max = d.max.max(v);
        if v > 1e-12 {
            d.positive += 1;
        } else if v < -1e-12 {
            d.negative += 1;
        } else {
            d.within_tolerance += 1;
        }
    }
    if d.count == 0 || !d.mean.is_finite() {
        return Err(numeric_error());
    }
    Ok(d)
}
