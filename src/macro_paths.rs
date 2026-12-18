//! Fictional two-quarter diagnostics, independent of signals and portfolio rules.
//! See docs/research/macro-paths.md for the equations and scope.
use crate::{
    Error, Result,
    generator::{Market, generate},
    scenario::{Company, Noise, Phase, Scenario},
};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Quarter {
    /// Real GDP growth from the previous quarter, fractional and unannualised.
    pub gdp: f64,
    /// CPI growth on the same basis.
    pub inflation: f64,
    /// Quarterly interest rate minus baseline. A 100 bp gap is 0.01.
    pub rate_gap: f64,
}

#[derive(Clone, Copy)]
pub enum Regime {
    Supply,
    Demand,
}

fn invalid(field: &str, hint: &str) -> Error {
    Error::new(
        "invalid_macro_path",
        field,
        "Invalid macro comparison",
        hint,
    )
}

fn validate(path: [Quarter; 2]) -> Result<()> {
    for q in path {
        if [q.gdp, q.inflation, q.rate_gap]
            .iter()
            .any(|x| !x.is_finite() || x.is_subnormal())
            || q.gdp <= -1.
            || q.inflation <= -1.
        {
            return Err(invalid(
                "quarter",
                "Use finite rates and growth above -100%",
            ));
        }
    }
    Ok(())
}

/// Mean under a hard Q1 growth constraint and zero-mean independent Gaussian
/// residuals. Feedback lets a higher Q1 rate depress Q2 growth.
pub fn conditional_mean(gdp: f64, regime: Regime, feedback: bool) -> Result<[Quarter; 2]> {
    let inflation = match regime {
        Regime::Supply => -0.5 * gdp,
        Regime::Demand => 0.5 * gdp,
    };
    let rate_gap = 0.5 * inflation;
    let path = [
        Quarter {
            gdp,
            inflation,
            rate_gap,
        },
        Quarter {
            gdp: 0.5 * gdp - if feedback { 0.5 * rate_gap } else { 0. },
            inflation: 0.5 * inflation,
            rate_gap: 0.5 * rate_gap,
        },
    ];
    validate(path)?;
    Ok(path)
}

/// Simple asset returns for a single fixed beta. The unit-beta asset gives
/// the factor itself. Neither quarter includes any sales-based return.
pub fn factor_returns(path: [Quarter; 2], beta: f64) -> Result<[f64; 2]> {
    validate(path)?;
    let returns = path.map(|q| beta * (q.gdp - q.inflation - q.rate_gap));
    if returns
        .iter()
        .any(|r| !r.is_finite() || r.is_subnormal() || *r <= -1.)
    {
        return Err(invalid(
            "beta",
            "Choose finite exposures with both returns above -100%",
        ));
    }
    Ok(returns)
}

/// Alternate sales route. Pass one output exposure per sector. The resulting
/// sector growth passes one-for-one into company sales over three months.
pub fn sales_market(
    companies: &[Company],
    path: [Quarter; 2],
    exposures: &BTreeMap<&str, f64>,
) -> Result<Market> {
    validate(path)?;
    if companies
        .iter()
        .any(|c| !exposures.contains_key(c.sector.as_str()))
    {
        return Err(invalid("exposures", "Supply each sector's output exposure"));
    }
    let mut phases = Vec::new();
    for (index, q) in path.into_iter().enumerate() {
        let mut sector_growth = BTreeMap::new();
        for (&sector, &exposure) in exposures {
            let growth = q.gdp * exposure;
            if !growth.is_finite() || growth.is_subnormal() || growth <= -1. {
                return Err(invalid(
                    "exposures",
                    "Keep quarterly output growth finite and above -100%",
                ));
            }
            sector_growth.insert(sector.to_owned(), (growth.ln_1p() / 3.).exp_m1());
        }
        phases.push(Phase {
            name: format!("Q{}", index + 1),
            months: 3,
            monthly_growth: 0.,
            sector_growth,
            carbon_price: 0.,
            noise: None,
        });
    }
    generate(
        &Scenario {
            generation: Default::default(),
            companies: companies.to_vec(),
            noise: Noise {
                market: 0.,
                sector: 0.,
                company: 0.,
            },
            phases,
        },
        7,
    )
}

#[derive(Debug)]
pub struct Grid {
    pub threshold: f64,
    /// Fractional six-month losses indexed by Q1 GDP decline in whole percent.
    pub losses: [f64; 11],
    pub first_hit: Option<usize>,
}

/// Search only the conditional supply path with feedback, beta one. Return
/// every grid point, including those after the first loss >= threshold.
pub fn reverse_stress(threshold: f64) -> Result<Grid> {
    if !(threshold > 0. && threshold <= 1.) {
        return Err(invalid(
            "threshold",
            "Set a positive fractional loss up to 100%",
        ));
    }
    let mut losses = [0.; 11];
    for (percent, loss) in losses.iter_mut().enumerate() {
        let path = conditional_mean(-(percent as f64) / 100., Regime::Supply, true)?;
        let [a, b] = factor_returns(path, 1.)?;
        // Every exact grid loss is a multiple of 1e-6. Restore that scale
        // before comparing with a decimal threshold at a grid point.
        *loss = ((1. - (1. + a) * (1. + b)) * 1e6).round() / 1e6;
    }
    let first_hit = losses.iter().position(|&loss| loss >= threshold);
    Ok(Grid {
        threshold,
        losses,
        first_hit,
    })
}
