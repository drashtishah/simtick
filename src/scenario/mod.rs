//! Economic inputs. See scenarios/README.md for units and interpretation.
use crate::{Error, Result};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub companies: Vec<Company>,
    pub noise: Noise,
    pub phases: Vec<Phase>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Company {
    pub id: String,
    pub sector: String,
    pub revenue: f64,
    pub margin: f64,
    pub shares: f64,
    pub pe: f64,
    pub tonnes: f64,
    pub pass_through: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Noise {
    pub market: f64,
    pub sector: f64,
    pub company: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Phase {
    pub name: String,
    pub months: u32,
    pub monthly_growth: f64,
    pub carbon_price: f64,
}

fn invalid(field: impl Into<String>, hint: &str) -> Error {
    Error::new("invalid_scenario", field, "Invalid scenario input", hint)
}

fn number(field: String, value: f64, valid: bool, hint: &str) -> Result<()> {
    if !value.is_finite() || !valid {
        return Err(invalid(field, hint));
    }
    Ok(())
}

impl Scenario {
    pub fn months(&self) -> u32 {
        self.phases
            .iter()
            .fold(0u32, |sum, p| sum.saturating_add(p.months))
    }

    pub fn validate(&self) -> Result<()> {
        if self.companies.is_empty() {
            return Err(invalid("companies", "Supply at least one company"));
        }
        if self.phases.is_empty() {
            return Err(invalid("phases", "Supply at least one phase"));
        }
        let mut ids = HashSet::new();
        for (i, c) in self.companies.iter().enumerate() {
            let path = |field: &str| format!("companies[{i}].{field}");
            if c.id.len() > 96 || c.id.trim().is_empty() || !ids.insert(&c.id) {
                return Err(invalid(
                    path("id"),
                    "Choose a nonblank, unique company ID (up to 96 UTF-8 bytes)",
                ));
            }
            if c.sector.len() > 96 || c.sector.trim().is_empty() {
                return Err(invalid(
                    path("sector"),
                    "Name the sector (up to 96 UTF-8 bytes)",
                ));
            }
            for (key, value) in [("shares", c.shares), ("revenue", c.revenue), ("pe", c.pe)] {
                number(
                    path(key),
                    value,
                    value > 0.0,
                    "Use a positive finite number",
                )?;
            }
            number(
                path("margin"),
                c.margin,
                c.margin > 0.0 && c.margin <= 1.0,
                "Use a margin above zero and at most one",
            )?;
            number(
                path("pass_through"),
                c.pass_through,
                (0.0..=1.0).contains(&c.pass_through),
                "Use a fraction from zero to one",
            )?;
            number(
                path("tonnes"),
                c.tonnes,
                c.tonnes >= 0.0,
                "Use nonnegative annual emissions",
            )?;
        }
        for (key, value) in [
            ("market", self.noise.market),
            ("sector", self.noise.sector),
            ("company", self.noise.company),
        ] {
            number(
                format!("noise.{key}"),
                value,
                value >= 0.0,
                "Use a nonnegative standard deviation",
            )?;
        }
        for (i, p) in self.phases.iter().enumerate() {
            let path = |field: &str| format!("phases[{i}].{field}");
            if p.name.len() > 96 || p.name.trim().is_empty() {
                return Err(invalid(
                    path("name"),
                    "Name the phase (up to 96 UTF-8 bytes)",
                ));
            }
            if p.months == 0 {
                return Err(invalid(path("months"), "Use at least one month"));
            }
            number(
                path("monthly_growth"),
                p.monthly_growth,
                p.monthly_growth > -1.0,
                "Use fractional growth above -1",
            )?;
            number(
                path("carbon_price"),
                p.carbon_price,
                p.carbon_price >= 0.0,
                "Use a nonnegative charge per tonne",
            )?;
        }
        if (u64::from(self.months()) + 1) * self.companies.len() as u64 > 1_000_000 {
            return Err(invalid(
                "phases",
                "Limit a history to one million company observations including month zero",
            ));
        }
        Ok(())
    }
}
