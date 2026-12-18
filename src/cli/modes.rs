//! CLI choices only. The scenario module owns the economics and validation.
use super::examples::{Example, example};
use clap::{Args, ValueEnum};
use serde_json::{Value, json};
use simtick::{
    Error, Result,
    experiment::Plan,
    scenario::{Generation, Profile, Scenario, economies},
};

#[derive(Clone, Copy, ValueEnum)]
enum Mode {
    Fictional,
    Calibrated,
    Stress,
}

#[derive(Args)]
pub(super) struct Options {
    /// Use fictional inputs by default, a GDP calibration or a hypothetical stress.
    #[arg(long, value_enum)]
    mode: Option<Mode>,
    /// WDI economy or aggregate code. Required for calibration, optional for stress.
    #[arg(long)]
    economy: Option<String>,
    /// Cumulative percentage sales loss relative to trend. Stress only, default 25.
    #[arg(long, allow_negative_numbers = true)]
    loss_pct: Option<f64>,
    /// One-based phase over which to spread the loss. Stress only, default 2.
    #[arg(long)]
    phase: Option<u32>,
}

fn invalid(message: &str) -> Error {
    Error::new(
        "invalid_generation",
        "mode",
        message,
        "Try --mode calibrated --economy USA or --mode stress --loss-pct 25 --phase 2",
    )
}

impl Options {
    pub(super) fn resolve(&self, scenario: Scenario) -> Result<Scenario> {
        if self.mode.is_none()
            && self.economy.is_none()
            && self.loss_pct.is_none()
            && self.phase.is_none()
        {
            return Ok(scenario);
        }
        let mode = self.mode.unwrap_or(Mode::Fictional);
        if !matches!(mode, Mode::Stress) && (self.loss_pct.is_some() || self.phase.is_some()) {
            return Err(invalid("--phase and --loss-pct require stress mode"));
        }
        let profile = || {
            self.economy
                .as_ref()
                .map(|s| Profile::load(&s.to_ascii_uppercase()).map(Box::new))
                .transpose()
        };
        let generation = match mode {
            Mode::Fictional if self.economy.is_none() => Generation::default(),
            Mode::Fictional => {
                return Err(invalid(
                    "Specify calibrated or stress mode to use an economy",
                ));
            }
            Mode::Calibrated => Generation::Calibrated {
                profile: profile()?
                    .ok_or_else(|| invalid("Calibration requires --economy CODE"))?,
            },
            Mode::Stress => {
                return scenario.with_stress(
                    profile()?,
                    self.phase.unwrap_or(2),
                    self.loss_pct.unwrap_or(25.),
                );
            }
        };
        scenario.with_generation(generation)
    }

    pub(super) fn plan(&self, which: Example) -> Result<Plan> {
        let mut plan = example(which)?;
        plan.scenario = self.resolve(plan.scenario)?;
        if !plan.scenario.generation.is_fictional() {
            label_periods(&mut plan.scenario);
            if matches!(which, Example::Cap) {
                plan.question =
                    "Does a 40% stock cap reduce concentration on these synthetic paths?".into();
            }
        }
        plan.validate()?;
        Ok(plan)
    }
}

// The built-in rally/selloff/recovery names describe the original rates only.
pub(super) fn label_periods(scenario: &mut Scenario) {
    if !scenario.generation.is_fictional() {
        for (i, phase) in scenario.phases.iter_mut().enumerate() {
            phase.name = format!("period_{}", i + 1);
        }
    }
}

pub(super) fn catalogue(code: Option<String>) -> Result<Value> {
    if let Some(code) = code {
        let profile = Profile::load(&code.to_ascii_uppercase())?;
        let settings = profile.calibrate()?;
        Ok(json!({"profile":profile, "calibration":settings,
            "scope":"Annual real GDP growth is a proxy for the common log sales process only. Other shocks and company inputs are illustrative."}))
    } else {
        Ok(json!({"profiles":economies(),
            "usage":"Choose an available WDI code. A null region denotes an aggregate or unclassified entry. Use simtick economies CODE for inputs and monthly parameters."}))
    }
}

pub(super) fn international(regional: bool) -> Result<Generation> {
    use simtick::scenario::international::{Country, Currency, Exposure, Issuer, Regional, World};
    let europe = || {
        Some(Regional {
            group: "Europe".into(),
            loading: 0.6,
        })
    };
    let mut countries = Vec::new();
    for (code, currency, loading) in [
        ("USA", "USD", 0.6),
        ("DEU", "EUR", 0.5),
        ("JPN", "JPY", -0.2),
    ] {
        countries.push(Country {
            profile: Profile::load(code)?,
            regional: if regional && code == "DEU" {
                europe()
            } else {
                None
            },
            currency: currency.into(),
            loading,
        });
    }
    let quote = |code: &str, usd_per_unit, monthly_log_sd, loading| Currency {
        code: code.into(),
        regional: if regional && matches!(code, "EUR" | "GBP") {
            europe()
        } else {
            None
        },
        usd_per_unit,
        monthly_log_drift: 0.,
        monthly_log_sd,
        loading,
    };
    let firm = |id: &str, home: &str, weights: &[(&str, f64)]| Issuer {
        id: id.into(),
        home: home.into(),
        sales_beta: 1.,
        exposure: weights
            .iter()
            .map(|&(code, weight)| Exposure {
                code: code.into(),
                weight,
            })
            .collect(),
    };
    let mut world = World {
        base_currency: if regional { "EUR" } else { "USD" }.into(),
        countries,
        currencies: vec![
            quote("EUR", 1.10, 0.02, 0.3),
            quote("JPY", 0.007, 0.025, -0.4),
        ],
        issuers: vec![
            firm("kiln", "USA", &[("USA", 0.7), ("DEU", 0.3)]),
            firm("forge", "DEU", &[("DEU", 1.)]),
            firm("loom", "JPN", &[("JPN", 1.)]),
            firm("thread", "DEU", &[("DEU", 0.5), ("JPN", 0.5)]),
        ],
    };
    if regional {
        for (code, currency) in [("FRA", "EUR"), ("GBR", "GBP")] {
            world.countries.push(Country {
                profile: Profile::load(code)?,
                currency: currency.into(),
                loading: 0.5,
                regional: europe(),
            });
        }
        world.currencies.push(quote("GBP", 1.30, 0.02, 0.3));
        world.issuers[3] = firm("thread", "GBR", &[("FRA", 0.5), ("JPN", 0.5)]);
    }
    Ok(Generation::International {
        world: Box::new(world),
    })
}
