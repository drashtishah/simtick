//! Compare verified saved observations without replaying either engine.
use super::ids::RunId;
use super::{
    archive::{Build, Manifest, verify},
    io::load,
    run::load_summary,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use simtick::{
    Error, Result,
    analysis::{Distribution, Metric, Pair, Period, summarize},
    experiment::Plan,
};
use std::{collections::BTreeSet, path::Path};

#[derive(Serialize)]
struct ComparedRun {
    run_id: RunId,
    engine: String,
    generator: String,
    primary: Metric,
    seed_count: usize,
    change: Value,
    build: Option<Build>,
    variant_minus_control: Distribution,
}

#[derive(Serialize)]
pub(super) struct Report {
    left: ComparedRun,
    right: ComparedRun,
    pub same_plan: bool,
    changed_fields: Vec<String>,
    same_seeds: bool,
    shared_seed_count: usize,
    pub same_markets: bool,
    same_primary: bool,
    matching_pair_count: usize,
    same_pairs: bool,
    same_portfolios: bool,
    same_aggregate: bool,
    pub same_results: bool,
    pub primary_delta_difference: Option<Difference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precision_warning: Option<String>,
    scope: &'static str,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Difference {
    pub mean_right_minus_left: f64,
    pub max_absolute: f64,
}

// Compare parsed plans so omitted defaults in older runs are normalized.
// Group array changes under one field, including long seed and company lists.
fn changed_fields(a: &Value, b: &Value, path: &str, out: &mut Vec<String>) {
    if let (Some(a), Some(b)) = (a.as_object(), b.as_object()) {
        for key in a.keys().chain(b.keys()).collect::<BTreeSet<_>>() {
            let field = if path.is_empty() {
                key.clone()
            } else {
                format!("{path}.{key}")
            };
            match (a.get(key), b.get(key)) {
                (Some(x), Some(y)) => changed_fields(x, y, &field, out),
                _ => out.push(field),
            }
        }
    } else if a != b {
        out.push(path.to_owned());
    }
}

fn markets(manifest: &Manifest, seed: u64) -> [&str; 2] {
    let control = &manifest.sha256[&format!("{seed}/market.json")];
    let variant = manifest
        .sha256
        .get(&format!("{seed}/variant_market.json"))
        .unwrap_or(control);
    [control, variant]
}

fn overall(dir: &Path, seed: u64) -> Result<Period> {
    let file = format!("{seed}/pair.json");
    let pair: Pair = load(&dir.join(&file))?;
    if pair.seed != seed {
        return Err(Error::new(
            "evidence_mismatch",
            file,
            "Pair belongs to another seed",
            "Recover the original run folder",
        ));
    }
    Ok(pair.overall)
}

fn describe(dir: &Path, plan: &Plan, manifest: &Manifest) -> Result<ComparedRun> {
    let summary = load_summary(dir, &manifest.run_id, plan)?;
    Ok(ComparedRun {
        run_id: summary.run_id,
        engine: manifest.engine.clone(),
        generator: manifest.generator.clone(),
        primary: plan.primary,
        seed_count: plan.seeds.len(),
        change: summary.change,
        build: manifest.build.clone(),
        variant_minus_control: summary.variant_minus_control,
    })
}

// Return the checked right manifest too. A reproduction extends this exact
// snapshot with its record before publishing the new run.
pub(super) fn compare_runs(
    left_dir: &Path,
    left: &RunId,
    right_dir: &Path,
    right: &RunId,
) -> Result<(Report, Manifest)> {
    let (a, ma) = verify(left_dir, left)?;
    let (b, mb) = verify(right_dir, right)?;
    let left = describe(left_dir, &a, &ma)?;
    let right = describe(right_dir, &b, &mb)?;
    let mut changes = vec![];
    changed_fields(&json!(a), &json!(b), "", &mut changes);

    let seeds: BTreeSet<_> = a.seeds.iter().copied().collect();
    let shared = b.seeds.iter().filter(|s| seeds.contains(*s)).count();
    let same_seeds = shared == seeds.len() && shared == b.seeds.len();
    let same_primary = left.primary == right.primary;
    let same_aggregate =
        same_primary && same_seeds && left.variant_minus_control == right.variant_minus_control;
    let same_markets = same_seeds && seeds.iter().all(|&s| markets(&ma, s) == markets(&mb, s));
    let matching_pairs = b
        .seeds
        .iter()
        .filter(|s| {
            let file = format!("{s}/pair.json");
            ma.sha256.get(&file) == Some(&mb.sha256[&file])
        })
        .count();
    let same_pairs = same_seeds && matching_pairs == shared;
    let same_portfolios = same_seeds
        && seeds.iter().all(|s| {
            ["control.json", "variant.json"].iter().all(|name| {
                let path = format!("{s}/{name}");
                ma.sha256[&path] == mb.sha256[&path]
            })
        });
    let mut precision_warning = None;
    let difference = if same_primary && same_seeds {
        let mut differences = Vec::with_capacity(seeds.len());
        for seed in seeds {
            let lhs = overall(left_dir, seed)?;
            let rhs = overall(right_dir, seed)?;
            if precision_warning.is_none() && a.primary.unresolved_change(&lhs, &rhs) {
                precision_warning = Some(format!(
                    "The effect difference is unresolved at this scale for seed {seed}. Stored numbers can match even when the underlying effects differ. Check the four levels before interpreting the summary."
                ));
            }
            differences.push(rhs.primary_delta - lhs.primary_delta);
        }
        // Reuse compensated summation and reject nonfinite differences.
        let stats = summarize(&differences)?;
        Some(Difference {
            mean_right_minus_left: stats.mean,
            max_absolute: stats.min.abs().max(stats.max.abs()),
        })
    } else {
        None
    };

    let report = Report {
        left,
        right,
        same_plan: changes.is_empty(),
        changed_fields: changes,
        same_seeds,
        shared_seed_count: shared,
        same_markets,
        same_primary,
        matching_pair_count: matching_pairs,
        same_pairs,
        same_portfolios,
        same_aggregate,
        same_results: same_primary && same_pairs && same_aggregate && same_portfolios,
        primary_delta_difference: difference,
        precision_warning,
        scope: "Each effect is variant minus control. Differences use right minus left on identical seed sets and primary measures. Matching seeds alone do not guarantee the same markets or isolate a cause.",
    };
    Ok((report, mb))
}
