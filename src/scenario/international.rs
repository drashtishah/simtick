//! A shared USD account can contain issuers with different home currencies
//! and sales exposures. See docs/research/international.md for the conventions.
use super::{Profile, Scenario};
use crate::{Error, Result, numeric::sum};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct World {
    pub countries: Vec<Country>,
    /// Non-USD quotes only. One path per currency, even across countries.
    pub currencies: Vec<Currency>,
    pub issuers: Vec<Issuer>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Country {
    pub profile: Profile,
    pub currency: String,
    /// Correlation of the standardized GDP innovation with the global draw.
    pub loading: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Currency {
    pub code: String,
    pub usd_per_unit: f64,
    pub monthly_log_drift: f64,
    pub monthly_log_sd: f64,
    pub loading: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Issuer {
    pub id: String,
    /// WDI economy that determines the reporting currency.
    pub home: String,
    /// Hypothetical response of local log sales to exposure-weighted log growth.
    pub sales_beta: f64,
    pub exposure: Vec<Exposure>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Exposure {
    pub code: String,
    pub weight: f64,
}

fn invalid(field: &str, message: impl Into<String>) -> Error {
    Error::new(
        "invalid_generation",
        format!("generation.world.{field}"),
        message,
        "Start with simtick example international. Use simtick economies CODE for complete country profiles",
    )
}

fn loading(x: f64) -> bool {
    (-1.0..=1.0).contains(&x)
}

impl World {
    pub(super) fn drives_prices(&self) -> bool {
        if self.issuers.iter().any(|i| i.sales_beta != 0.) {
            return true;
        }
        // A sales destination with no domestic issuer has no FX translation.
        let active: BTreeSet<_> = self
            .currencies
            .iter()
            .filter(|c| c.monthly_log_sd > 0.)
            .map(|c| c.code.as_str())
            .collect();
        let homes: BTreeSet<_> = self.issuers.iter().map(|i| i.home.as_str()).collect();
        self.countries.iter().any(|c| {
            homes.contains(c.profile.code.as_str()) && active.contains(c.currency.as_str())
        })
    }

    pub(super) fn validate(&self, s: &Scenario) -> Result<()> {
        if s.noise.market != 0.
            || s.phases.iter().any(|p| {
                p.monthly_growth != 0.
                    || !p.sector_growth.is_empty()
                    || p.noise.as_ref().is_some_and(|n| n.market != 0.)
            })
        {
            return Err(invalid(
                "countries",
                "Set common growth and market noise to zero and omit sector growth. Country paths supply these inputs",
            ));
        }
        let mut currencies = BTreeSet::from(["USD"]);
        for fx in &self.currencies {
            if fx.code.len() != 3
                || !fx.code.bytes().all(|c| c.is_ascii_uppercase())
                || !currencies.insert(&fx.code)
                || !fx.usd_per_unit.is_normal()
                || fx.usd_per_unit <= 0.
                || !fx.monthly_log_drift.is_finite()
                || !fx.monthly_log_sd.is_finite()
                || fx.monthly_log_sd < 0.
                || !loading(fx.loading)
            {
                return Err(invalid(
                    "currencies",
                    "Use unique three-letter non-USD codes, positive USD quotes, finite drift, nonnegative SD and loadings in [-1,1]",
                ));
            }
        }
        let mut codes = BTreeSet::new();
        let mut assigned = BTreeSet::from(["USD"]);
        for country in &self.countries {
            let p = &country.profile;
            p.calibrate().map_err(|e| invalid("countries", e.message))?;
            if p.region.is_none()
                || !codes.insert(p.code.as_str())
                || !currencies.contains(country.currency.as_str())
                || !loading(country.loading)
            {
                return Err(invalid(
                    "countries",
                    "Use distinct economies with regions, declared currencies and loadings in [-1,1]",
                ));
            }
            assigned.insert(country.currency.as_str());
        }
        if codes.len() < 2 || assigned != currencies {
            return Err(invalid(
                "countries",
                "Use at least two economies and remove unassigned FX quotes",
            ));
        }
        let mut ids: BTreeSet<_> = s.companies.iter().map(|c| c.id.as_str()).collect();
        let mut used = BTreeSet::new();
        let mut terms = 0u64;
        for issuer in &self.issuers {
            if !ids.remove(issuer.id.as_str())
                || !codes.contains(issuer.home.as_str())
                || !issuer.sales_beta.is_finite()
            {
                return Err(invalid(
                    "issuers",
                    "Match each issuer once to a company, home economy and finite sales beta",
                ));
            }
            used.insert(issuer.home.as_str());
            let mut exposures = BTreeSet::new();
            for x in &issuer.exposure {
                if !codes.contains(x.code.as_str())
                    || !exposures.insert(x.code.as_str())
                    || !(x.weight > 0. && x.weight <= 1.)
                {
                    return Err(invalid(
                        "issuers.exposure",
                        "Use distinct declared economies and positive fractional weights",
                    ));
                }
                used.insert(x.code.as_str());
                terms += 1;
            }
            if (sum(issuer.exposure.iter().map(|x| x.weight)) - 1.).abs() > 1e-12 {
                return Err(invalid(
                    "issuers.exposure",
                    "Sales exposure weights must sum to one per issuer",
                ));
            }
        }
        if !ids.is_empty() || used != codes {
            return Err(invalid(
                "issuers",
                "Map every company and use each country as a home or sales exposure",
            ));
        }
        if (1 + u64::from(s.months())) * (terms + codes.len() as u64 + currencies.len() as u64)
            > 4_000_000
        {
            return Err(invalid(
                "issuers",
                "Limit a path to four million country, currency and sales exposure observations",
            ));
        }
        Ok(())
    }
}
