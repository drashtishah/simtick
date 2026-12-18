//! One global innovation, independent residuals per economy and per currency.
//! Company cash flows are kept at opening FX until each close is valued.
use super::draws::stream;
use crate::{
    Error, Result,
    numeric::{Sum, sum},
    scenario::{
        Calibration, Generation, Scenario,
        international::{Currency, Issuer},
    },
};
use rand::Rng;
use rand_chacha::ChaCha8Rng;
use rand_distr::StandardNormal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WorldFrame {
    pub global_z: f64,
    pub countries: BTreeMap<String, CountryMove>,
    pub currencies: BTreeMap<String, Quote>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CountryMove {
    pub log_growth: f64,
    pub shock: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Quote {
    pub usd_per_unit: f64,
    pub log_change: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Local {
    pub currency: String,
    pub price: f64,
    pub revenue: f64,
    pub macro_log_growth: f64,
}

fn invalid(field: &str) -> Error {
    Error::new(
        "numeric_range",
        format!("world.{field}"),
        "International price, growth or exchange rate outside numeric range",
        "Use less extreme betas, quotes and shock scales or shorten the horizon",
    )
}

struct Factor {
    loading: f64,
    residual: ChaCha8Rng,
}

impl Factor {
    fn draw(&mut self, z: f64) -> f64 {
        let a = self.loading;
        a * z + ((1. - a) * (1. + a)).sqrt() * self.residual.sample::<f64, _>(StandardNormal)
    }
}

pub(super) struct Paths<'a> {
    global: ChaCha8Rng,
    countries: BTreeMap<&'a str, (Calibration, Factor)>,
    fx: BTreeMap<&'a str, (&'a Currency, Factor, Sum)>,
    firms: BTreeMap<&'a str, (&'a Issuer, &'a str)>,
}

impl<'a> Paths<'a> {
    // Called only after checking all references and rejecting duplicate keys.
    pub fn new(scenario: &'a Scenario, seed: u64) -> Result<Option<Self>> {
        let Generation::International { world } = &scenario.generation else {
            return Ok(None);
        };
        let mut countries = BTreeMap::new();
        let mut home = BTreeMap::new();
        for country in &world.countries {
            let code = country.profile.code.as_str();
            home.insert(code, country.currency.as_str());
            countries.insert(
                code,
                (
                    country.profile.calibrate()?,
                    Factor {
                        loading: country.loading,
                        residual: stream(seed, 4, code),
                    },
                ),
            );
        }
        let mut fx = BTreeMap::new();
        for c in &world.currencies {
            fx.insert(
                c.code.as_str(),
                (
                    c,
                    Factor {
                        loading: c.loading,
                        residual: stream(seed, 5, &c.code),
                    },
                    Sum::default(),
                ),
            );
        }
        let firms = world
            .issuers
            .iter()
            .map(|i| (i.id.as_str(), (i, home[i.home.as_str()])))
            .collect();
        Ok(Some(Self {
            global: stream(seed, 3, ""),
            countries,
            fx,
            firms,
        }))
    }

    pub fn frame(&mut self, opening: bool) -> Result<WorldFrame> {
        let z = if opening {
            0.
        } else {
            self.global.sample(StandardNormal)
        };
        let mut countries = BTreeMap::new();
        for (&code, (fit, factor)) in &mut self.countries {
            let shock = if opening {
                0.
            } else {
                fit.monthly_market_log_sd * factor.draw(z)
            };
            let log_growth = if opening {
                0.
            } else {
                fit.annual_log_mean / 12. + shock
            };
            countries.insert(code.into(), CountryMove { log_growth, shock });
        }
        let mut currencies = BTreeMap::from([(
            "USD".into(),
            Quote {
                usd_per_unit: 1.,
                log_change: 0.,
            },
        )]);
        for (&code, (c, factor, cumulative)) in &mut self.fx {
            let log_change = if opening {
                0.
            } else {
                c.monthly_log_drift + c.monthly_log_sd * factor.draw(z)
            };
            // Repeatedly multiplying rounded factors can flip eligibility at break-even.
            let spot = c.usd_per_unit * cumulative.add(log_change).exp();
            if !spot.is_normal() || spot <= 0. {
                return Err(invalid(code));
            }
            currencies.insert(
                code.into(),
                Quote {
                    usd_per_unit: spot,
                    log_change,
                },
            );
        }
        Ok(WorldFrame {
            global_z: z,
            countries,
            currencies,
        })
    }

    pub fn translation(&self, id: &str, frame: &WorldFrame) -> Result<Translation<'a>> {
        let (issuer, currency) = self.firms[id];
        let macro_log_growth = issuer.sales_beta
            * sum(issuer
                .exposure
                .iter()
                .map(|x| x.weight * frame.countries[&x.code].log_growth));
        let spot = frame.currencies[currency].usd_per_unit;
        let initial = self.fx.get(currency).map_or(1., |(c, _, _)| c.usd_per_unit);
        let multiplier = spot / initial;
        if !macro_log_growth.is_finite() || !multiplier.is_normal() || multiplier <= 0. {
            return Err(invalid(id));
        }
        Ok(Translation {
            currency,
            spot,
            multiplier,
            macro_log_growth,
        })
    }
}

pub(super) struct Translation<'a> {
    currency: &'a str,
    spot: f64,
    pub multiplier: f64,
    pub macro_log_growth: f64,
}

impl Translation<'_> {
    pub fn local(&self, price: f64, revenue: f64) -> Result<Local> {
        let price = price / self.spot;
        let revenue = revenue / self.spot;
        if !price.is_normal() || !revenue.is_normal() {
            return Err(invalid(self.currency));
        }
        Ok(Local {
            currency: self.currency.into(),
            price,
            revenue,
            macro_log_growth: self.macro_log_growth,
        })
    }
}
