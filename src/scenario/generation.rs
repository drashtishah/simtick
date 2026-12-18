//! Resolve a declared macro assumption into the existing monthly inputs.
//! Every saved scenario carries the actual rates, so generation never fetches data.
use super::Scenario;
use crate::{Error, Result, numeric::sum};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::LazyLock};

const YEARS: usize = 10;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    source: String,
    indicator: String,
    vintage: String,
    license: String,
    first_year: u32,
    profiles: BTreeMap<String, Series>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Series {
    name: String,
    region: String,
    annual_pct: [Option<f64>; YEARS],
}

// This vintage is part of the versioned build. Keep it available for replay.
static WDI: LazyLock<Snapshot> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../scenarios/wdi-growth.json"))
        .expect("verified WDI snapshot")
});

fn invalid(field: &str, message: impl Into<String>) -> Error {
    Error::new(
        "invalid_generation",
        format!("generation.{field}"),
        message,
        "Use simtick economies for available codes and simtick example cap --mode calibrated --economy WLD for a resolved plan",
    )
}

#[derive(Serialize)]
pub struct Availability<'a> {
    pub code: &'a str,
    pub name: &'a str,
    /// None for WDI aggregates and unclassified entries.
    pub region: Option<&'a str>,
    pub available: bool,
    pub missing_years: Vec<u32>,
}

pub fn economies() -> Vec<Availability<'static>> {
    WDI.profiles
        .iter()
        .map(|(code, series)| {
            let missing_years: Vec<_> = series
                .annual_pct
                .iter()
                .enumerate()
                .filter_map(|(index, p)| p.is_none().then_some(WDI.first_year + index as u32))
                .collect();
            Availability {
                code,
                name: &series.name,
                region: (!series.region.is_empty()).then_some(series.region.as_str()),
                available: missing_years.is_empty(),
                missing_years,
            }
        })
        .collect()
}

/// Observations and provenance, never a historical equity path.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub code: String,
    pub name: String,
    pub region: Option<String>,
    pub indicator: String,
    pub vintage: String,
    pub source: String,
    pub license: String,
    pub first_year: u32,
    pub annual_pct: [f64; YEARS],
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Calibration {
    pub annual_log_mean: f64,
    pub annual_log_sd: f64,
    pub monthly_growth: f64,
    pub monthly_market_log_sd: f64,
}

impl Profile {
    pub fn load(code: &str) -> Result<Self> {
        let row = WDI
            .profiles
            .get(code)
            .ok_or_else(|| invalid("profile.code", format!("Unknown WDI code {code}")))?;
        let mut annual_pct = [0.; YEARS];
        for (index, value) in row.annual_pct.iter().enumerate() {
            annual_pct[index] = value
                .filter(|p| p.is_finite() && *p > -100.)
                .ok_or_else(|| {
                    invalid(
                        "profile.annual_pct",
                        format!(
                            "Missing or unusable {code} GDP growth for {}",
                            WDI.first_year + index as u32
                        ),
                    )
                })?;
        }
        Ok(Self {
            code: code.into(),
            name: row.name.clone(),
            region: (!row.region.is_empty()).then(|| row.region.clone()),
            indicator: WDI.indicator.clone(),
            source: WDI.source.clone(),
            license: WDI.license.clone(),
            vintage: WDI.vintage.clone(),
            first_year: WDI.first_year,
            annual_pct,
        })
    }

    pub fn calibrate(&self) -> Result<Calibration> {
        if self != &Self::load(&self.code)? {
            return Err(invalid(
                "profile",
                "Observations or provenance differ from the pinned WDI vintage",
            ));
        }
        let logs = self.annual_pct.map(|p| (p / 100.).ln_1p());
        let mean = sum(logs) / YEARS as f64;
        let variance = sum(logs.map(|x| (x - mean).powi(2))) / (YEARS - 1) as f64;
        // Match the first two moments of summed independent monthly log changes.
        Ok(Calibration {
            annual_log_mean: mean,
            annual_log_sd: variance.sqrt(),
            monthly_growth: (mean / 12.).exp_m1(),
            monthly_market_log_sd: (variance / 12.).sqrt(),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
pub enum Generation {
    Fictional {},
    International {
        world: Box<super::international::World>,
    },
    Calibrated {
        profile: Box<Profile>,
    },
    Stress {
        profile: Option<Box<Profile>>,
        /// Unstressed monthly rate for the affected phase.
        baseline_growth: f64,
        /// One-based phase receiving the loss.
        phase: u32,
        /// Cumulative percentage loss relative to the unstressed trajectory.
        loss_pct: f64,
    },
}

impl Default for Generation {
    fn default() -> Self {
        Self::Fictional {}
    }
}

impl Generation {
    pub fn is_fictional(&self) -> bool {
        matches!(self, Self::Fictional {})
    }

    fn settings(&self, scenario: &Scenario) -> Result<(Option<f64>, Vec<f64>)> {
        let fit = match self {
            Self::Fictional {} | Self::International { .. } => {
                return Err(invalid(
                    "mode",
                    "Fictional scenarios already specify their rates",
                ));
            }
            Self::Calibrated { profile } => Some(profile.calibrate()?),
            Self::Stress { profile, .. } => profile.as_ref().map(|p| p.calibrate()).transpose()?,
        };
        let mut rates: Vec<_> = scenario
            .phases
            .iter()
            .map(|p| fit.map_or(p.monthly_growth, |c| c.monthly_growth))
            .collect();
        if let Self::Stress {
            phase,
            loss_pct,
            baseline_growth: base,
            ..
        } = *self
        {
            let index = phase_index(scenario, phase)?;
            if !base.is_finite()
                || base <= -1.
                || fit.is_some_and(|c| differs(c.monthly_growth, base))
            {
                return Err(invalid(
                    "baseline_growth",
                    "Invalid unstressed monthly growth",
                ));
            }
            if !(loss_pct > 0. && loss_pct < 100.) {
                return Err(invalid(
                    "loss_pct",
                    "Choose a total sales loss above 0 and below 100 percent",
                ));
            }
            let months = f64::from(scenario.phases[index].months);
            let shift = if loss_pct < 50. {
                (-loss_pct / 100.).ln_1p()
            } else {
                ((100. - loss_pct) / 100.).ln()
            };
            rates[index] = (base.ln_1p() + shift / months).exp_m1();
        }
        Ok((fit.map(|c| c.monthly_market_log_sd), rates))
    }

    pub(super) fn validate(&self, scenario: &Scenario) -> Result<()> {
        if let Self::International { world } = self {
            return world.validate(scenario);
        }
        if self.is_fictional() {
            return Ok(());
        }
        let (scale, rates) = self.settings(scenario)?;
        if let Self::Stress {
            phase,
            baseline_growth,
            loss_pct,
            ..
        } = *self
        {
            let p = &scenario.phases[phase_index(scenario, phase)?];
            // Compare the smaller of the lost and surviving shares. A tiny
            // change in a rate near -1 can multiply the remaining sales.
            let ratio = (1. + p.monthly_growth) / (1. + baseline_growth);
            let total = ratio.ln() * f64::from(p.months);
            let (actual, target) = if loss_pct <= 50. {
                (-total.exp_m1(), loss_pct / 100.)
            } else {
                (total.exp(), (100. - loss_pct) / 100.)
            };
            // Require a monthly gap larger than the roundoff in a growth
            // factor and a revenue update, even for deterministic sales.
            if ratio >= 1. - 16. * f64::EPSILON
                || !actual.is_finite()
                || (actual - target).abs() > f64::EPSILON.sqrt() * target
            {
                return Err(invalid(
                    "loss_pct",
                    "The stored monthly rates cannot reproduce this loss accurately",
                ));
            }
        }
        if scale.is_some_and(|s| differs(s, scenario.noise.market)) {
            return Err(invalid(
                "profile",
                "Market noise differs from the declared calibration",
            ));
        }
        for (i, (p, rate)) in scenario.phases.iter().zip(rates).enumerate() {
            if differs(p.monthly_growth, rate)
                || !p.sector_growth.is_empty()
                || p.noise
                    .as_ref()
                    .is_some_and(|n| scale.is_some_and(|s| differs(s, n.market)))
            {
                return Err(invalid(
                    "mode",
                    format!(
                        "Growth or noise overrides conflict with the declared mode in phase {}",
                        i + 1
                    ),
                ));
            }
        }
        Ok(())
    }
}

// Allow only evaluation roundoff when checking saved formulas on another platform.
fn differs(a: f64, b: f64) -> bool {
    (a - b).abs() > 16. * f64::EPSILON * a.abs().max(b.abs())
}

fn phase_index(scenario: &Scenario, phase: u32) -> Result<usize> {
    if phase == 0 || phase as usize > scenario.phases.len() {
        return Err(invalid(
            "phase",
            "Choose an existing phase numbered from one",
        ));
    }
    Ok(phase as usize - 1)
}

impl Scenario {
    /// Spread a single level loss over the phase. If no economy is given,
    /// preserve the original fictional trends and all shock scales.
    pub fn with_stress(
        &self,
        profile: Option<Box<Profile>>,
        phase: u32,
        loss_pct: f64,
    ) -> Result<Self> {
        let index = phase_index(self, phase)?;
        let baseline_growth = match &profile {
            Some(p) => p.calibrate()?.monthly_growth,
            None => self.phases[index].monthly_growth,
        };
        self.with_generation(Generation::Stress {
            profile,
            phase,
            loss_pct,
            baseline_growth,
        })
    }

    /// Return an independent resolved scenario. The original remains a control.
    pub fn with_generation(&self, generation: Generation) -> Result<Self> {
        self.validate()?;
        if !self.generation.is_fictional() {
            return Err(invalid(
                "mode",
                "Start from the original fictional scenario to avoid stacking assumptions",
            ));
        }
        if let Generation::Stress {
            profile: None,
            phase,
            baseline_growth,
            ..
        } = &generation
            && self.phases[phase_index(self, *phase)?].monthly_growth != *baseline_growth
        {
            return Err(invalid(
                "baseline_growth",
                "Stress must use the original fictional growth rate",
            ));
        }
        let mut result = self.clone();
        if matches!(generation, Generation::International { .. }) {
            result.noise.market = 0.;
            for phase in &mut result.phases {
                phase.monthly_growth = 0.;
                if let Some(noise) = &mut phase.noise {
                    noise.market = 0.;
                }
            }
            result.generation = generation;
            result.validate()?;
        } else if !generation.is_fictional() {
            let (scale, rates) = generation.settings(self)?;
            if let Some(sd) = scale {
                result.noise.market = sd;
            }
            for (phase, rate) in result.phases.iter_mut().zip(rates) {
                phase.monthly_growth = rate;
                if let (Some(sd), Some(noise)) = (scale, &mut phase.noise) {
                    noise.market = sd;
                }
            }
            result.generation = generation;
            result.validate()?;
        }
        Ok(result)
    }
}
