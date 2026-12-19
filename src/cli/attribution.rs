//! Saved-study return attribution. Link each arm on its own opening capital
//! before subtracting. See docs/research/attribution.md for the identities.
use super::{
    archive::{self, Manifest},
    ids::RunId,
    inspect::{Evidence, close},
    io::load,
    query::locate,
    run,
    sectors::{Exposure, Sectors},
    sensitivity::{require_same_market, require_seed},
};
use serde::Serialize;
use serde_json::{Value, json};
use simtick::{
    Error, Result,
    analysis::{Measures, Metric, Pair, Period, TIE, summarize},
    backtest::Backtest,
    experiment::Plan,
    generator::Market,
    units::{Nav, PortfolioWeight, TradingCost, Turnover},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

struct Study {
    dir: PathBuf,
    plan: Plan,
    manifest: Manifest,
}

impl Study {
    fn read(project: &Path, id: &RunId) -> Result<Self> {
        let dir = locate(project, id)?;
        // Replay verifies every digest and recomputes both accounts and pair files.
        run::replay(&dir, id)?;
        let (plan, manifest) = archive::verify_selected(&dir, id, |_| false)?;
        // A self-consistent substituted market can replay. Also test its origin.
        run::regenerate(&plan, &manifest)?;
        Ok(Self {
            dir,
            plan,
            manifest,
        })
    }

    fn align(&self, other: &Self) -> Result<()> {
        let a = &self.plan;
        let b = &other.plan;
        let mismatch = |field, message| {
            Error::new(
                "incompatible_studies",
                field,
                message,
                "Use the same primary metric, seed set, phase names and boundaries and matching markets for both arms",
            )
        };
        let seeds: BTreeSet<_> = a.seeds.iter().copied().collect();
        if seeds != b.seeds.iter().copied().collect() {
            return Err(mismatch("seeds", "Seed sets differ"));
        }
        if a.primary != b.primary {
            return Err(mismatch(
                "primary",
                "The primary measures have different meanings or units",
            ));
        }
        let calendar = |plan: &Plan| {
            plan.scenario
                .phases
                .iter()
                .map(|phase| (phase.name.clone(), phase.months))
                .collect::<Vec<_>>()
        };
        if calendar(a) != calendar(b) {
            return Err(mismatch("scenario.phases", "Phase calendars differ"));
        }
        for seed in seeds {
            let control = format!("{seed}/market.json");
            let variant = format!("{seed}/variant_market.json");
            for file in [&control, &variant] {
                let left = &self.manifest.sha256;
                let right = &other.manifest.sha256;
                require_same_market(
                    file,
                    left.get(file).unwrap_or(&left[&control]),
                    right.get(file).unwrap_or(&right[&control]),
                )?;
            }
        }
        Ok(())
    }

    fn seed(&self, seed: u64) -> Result<Vec<Attribution>> {
        let dir = self.dir.join(seed.to_string());
        let pair: Pair = load(&dir.join("pair.json"))?;
        require_seed(&format!("{seed}/pair.json"), seed, pair.seed)?;
        let evidence = Evidence::read(&dir, &self.plan)?;
        let mut intervals = Vec::new();
        for period in std::iter::once(&pair.overall).chain(&pair.phases) {
            let control = attribute(
                &evidence.control_market,
                &evidence.control,
                period,
                &period.control,
            )?;
            let variant = attribute(
                evidence.variant_market(),
                &evidence.variant,
                period,
                &period.variant,
            )?;
            let effect = difference(
                &control.returns,
                &variant.returns,
                period.end - period.start,
                &[],
            )?;
            intervals.push(Attribution {
                control,
                variant,
                effect,
                sector_exposure: None,
            });
        }
        // Keep each close once, including the endowment and shared phase boundaries.
        if let Some(sectors) = Sectors::from_plan(&self.plan) {
            let mut history = Vec::new();
            for month in 0..=pair.overall.end {
                let control = close(&evidence.control_market, &evidence.control, month)?;
                let variant = close(evidence.variant_market(), &evidence.variant, month)?;
                history.push(sectors.at(&control, &variant)?);
            }
            intervals[0].sector_exposure = Some(history);
        }
        let mut control = 1.;
        let mut variant = 1.;
        for phase in &intervals[1..] {
            control *= 1. + phase.control.returns.net_return;
            variant *= 1. + phase.variant.returns.net_return;
        }
        reconcile(
            control - 1.,
            intervals[0].control.returns.net_return,
            "control phase compounding",
        )?;
        reconcile(
            variant - 1.,
            intervals[0].variant.returns.net_return,
            "variant phase compounding",
        )?;
        Ok(intervals)
    }
}

#[derive(Serialize)]
struct Attribution {
    control: Arm,
    variant: Arm,
    effect: Returns,
    #[serde(skip_serializing_if = "Option::is_none")]
    sector_exposure: Option<Vec<Exposure>>,
}

#[derive(Serialize)]
struct Arm {
    opening_nav: Nav,
    opening_weights: BTreeMap<String, PortfolioWeight>,
    absolute_trades: BTreeMap<String, f64>,
    turnover: Turnover,
    fees: TradingCost,
    last_close_fee: TradingCost,
    #[serde(flatten)]
    returns: Returns,
}

#[derive(Serialize)]
struct Returns {
    net_return: f64,
    cost_return: f64,
    contributions: BTreeMap<String, f64>,
}

fn precision(field: &str) -> Error {
    Error::new(
        "analysis_precision",
        field,
        "Return attribution is unresolved at this scale or does not reconcile",
        "Inspect monthly holdings, prices and fees. Shorten the horizon or reduce extreme inputs",
    )
}

fn reconcile(actual: f64, expected: f64, field: &str) -> Result<()> {
    if !actual.is_finite()
        || !expected.is_finite()
        || (actual - expected).abs() > TIE * expected.abs().max(1.)
    {
        return Err(precision(field));
    }
    Ok(())
}

impl Returns {
    fn checked(self) -> Result<Self> {
        let attributed = self.contributions.values().sum::<f64>() + self.cost_return;
        reconcile(attributed, self.net_return, "contributions")?;
        Ok(self)
    }
}

fn attribute(
    market: &Market,
    account: &Backtest,
    interval: &Period,
    saved: &Measures,
) -> Result<Arm> {
    // Replay already checked these boundaries and the common stock universe.
    let entry = &account.records[interval.start as usize];
    let mut contributions: BTreeMap<_, _> =
        entry.weights.keys().map(|id| (id.clone(), 0.)).collect();
    let mut absolute_trades = contributions.clone();
    for month in interval.start + 1..=interval.end {
        let point = close(market, account, month)?;
        if point.attribution_warning.is_some() {
            return Err(precision(&format!("month[{month}]")));
        }
        let scale = point.opening_nav.value() / entry.nav.value();
        if !scale.is_normal() {
            return Err(precision("opening_nav"));
        }
        for (stock, item) in point.contributions {
            *contributions.get_mut(stock).unwrap() += scale * item.contribution.value();
        }
        for (stock, trade) in &account.records[month as usize].trades {
            *absolute_trades.get_mut(stock).unwrap() += trade.abs();
        }
    }
    reconcile(
        absolute_trades.values().sum::<f64>() / 2.,
        saved.turnover.value(),
        "turnover",
    )?;
    let returns = Returns {
        net_return: saved.net_return.value(),
        cost_return: -saved.fees.value() / entry.nav.value(),
        contributions,
    }
    .checked()?;
    Ok(Arm {
        opening_nav: entry.nav,
        opening_weights: entry.weights.clone(),
        absolute_trades,
        turnover: saved.turnover,
        fees: saved.fees,
        last_close_fee: account.records[interval.end as usize].cost,
        returns,
    })
}

// Check all four original levels for a change in two paired effects.
// The two differences alone may hide an unresolved subtraction.
fn difference(a: &Returns, b: &Returns, months: u32, original: &[&Returns]) -> Result<Returns> {
    let delta = |field: &str, get: &dyn Fn(&Returns) -> f64| -> Result<f64> {
        let value = get(b) - get(a);
        let levels = if original.is_empty() {
            vec![get(a), get(b)]
        } else {
            original.iter().map(|x| get(x)).collect()
        };
        if !value.is_finite() || Metric::NetReturn.unresolved_difference(value, months, &levels) {
            return Err(precision(field));
        }
        Ok(value)
    };
    let mut contributions = BTreeMap::new();
    for stock in a.contributions.keys() {
        contributions.insert(stock.clone(), delta(stock, &|r| r.contributions[stock])?);
    }
    Returns {
        net_return: delta("net_return", &|r| r.net_return)?,
        cost_return: delta("cost_return", &|r| r.cost_return)?,
        contributions,
    }
    .checked()
}

pub(super) fn report(project: &Path, run: RunId, against: Option<RunId>) -> Result<Value> {
    let first = Study::read(project, &run)?;
    let second = against
        .as_ref()
        .map(|id| Study::read(project, id))
        .transpose()?;
    if let Some(other) = &second {
        first.align(other)?;
    }
    let mut periods = vec![("overall", 0, first.plan.scenario.months())];
    let mut start = 0;
    for phase in &first.plan.scenario.phases {
        periods.push((phase.name.as_str(), start, start + phase.months));
        start += phase.months;
    }
    let mut rows = vec![Vec::new(); periods.len()];
    let mut effects = vec![Vec::new(); periods.len()];
    for &seed in &first.plan.seeds {
        let a = first
            .seed(seed)
            .map_err(|e| e.at(&format!("{run}/{seed}")))?;
        let b = second
            .as_ref()
            .map(|s| {
                s.seed(seed)
                    .map_err(|e| e.at(&format!("{}/{seed}", s.manifest.run_id)))
            })
            .transpose()?;
        for (index, (_, start, end)) in periods.iter().enumerate() {
            let left = &a[index];
            let mut row = json!({"seed":seed,"first":left});
            let observed = if let Some(right) = b.as_ref().map(|v| &v[index]) {
                let levels = [
                    &left.control.returns,
                    &left.variant.returns,
                    &right.control.returns,
                    &right.variant.returns,
                ];
                let change = difference(&left.effect, &right.effect, end - start, &levels)
                    .map_err(|e| e.at(&format!("seed[{seed}].months[{start}..{end}]")))?;
                row["second"] = json!(right);
                row["change"] = json!(change);
                change.net_return
            } else {
                left.effect.net_return
            };
            effects[index].push(observed);
            rows[index].push(row);
        }
    }
    let mut results = Vec::new();
    for (i, (phase, start, end)) in periods.iter().enumerate() {
        results.push(json!({"phase":phase,"start":start,"end":end,
            "summary":summarize(&effects[i])?, "seeds":rows[i]}));
    }
    let overall = results.remove(0);
    Ok(json!({
        "run_id":run, "against":against, "verified":true, "replayed":true, "regenerated":true,
        "plan_primary":first.plan.primary, "measure":"net_return",
        "units":{"returns":"fractions of interval opening NAV", "fees":"original NAV units", "trades":"absolute weight changes"},
        "summary_of":if second.is_some() {"second_minus_first_effect"} else {"variant_minus_control"},
        "overall":overall, "phases":results,
        "scope":"Each effect is variant minus control. Matched markets alone cannot isolate a cause. Simulation uncertainty excludes model risk."
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_arm_change_needs_the_precision_of_the_original_levels() {
        let level = |net_return| Returns {
            net_return,
            cost_return: 0.,
            contributions: BTreeMap::from([("A".into(), net_return)]),
        };
        let [a, b, c, d] = [1e15, 1e15 + 10., 1e15, 1e15 + 10.125].map(level);
        let first = difference(&a, &b, 1, &[]).unwrap();
        let second = difference(&c, &d, 1, &[]).unwrap();
        assert_eq!(first.net_return, 10.);
        assert_eq!(second.net_return, 10.125);
        // The apparent change is exactly one floating-point step at 1e15.
        assert_eq!(
            difference(&first, &second, 1, &[]).unwrap().net_return,
            0.125
        );
        let error = difference(&first, &second, 1, &[&a, &b, &c, &d])
            .err()
            .unwrap();
        assert_eq!(error.code, "analysis_precision");
    }
}
