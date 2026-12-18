//! Opt-in evidence checks for the lightweight history index.
use super::{archive, lineage, query, run, search};
use serde::Serialize;
use serde_json::{Value, json};
use simtick::{
    Error, Result,
    analysis::{Distribution, Metric},
};
use std::path::Path;

#[derive(Serialize)]
struct Row<'a, Base, Evidence> {
    #[serde(flatten)]
    base: &'a Base,
    #[serde(flatten)]
    evidence: Evidence,
}

// A failed check can carry an error but never partial evidence.
#[derive(Serialize)]
#[serde(tag = "integrity", rename_all = "snake_case")]
enum Integrity<Verified, Unverified> {
    Verified(Verified),
    Unverified(Unverified),
    Error { error: Error },
}

pub(super) fn details(project: &Path) -> Result<Value> {
    let index = query::index(project)?;
    let attempts: Vec<_> = index
        .attempts
        .iter()
        .map(|base| Row {
            base,
            evidence: attempt(project, base).unwrap_or_else(|error| Integrity::Error { error }),
        })
        .collect();
    let searches: Vec<_> = index
        .searches
        .iter()
        .map(|base| Row {
            base,
            evidence: search_details(project, base)
                .unwrap_or_else(|error| Integrity::Error { error }),
        })
        .collect();
    Ok(json!(query::Index {
        attempts,
        searches,
        pending: index.pending,
    }))
}

#[derive(Serialize)]
struct RunDetails {
    label: String,
    engine: String,
    build: Option<archive::Build>,
    histories: usize,
    primary: Metric,
    change: Value,
    variant_minus_control: Distribution,
    precision: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reproduction: Option<lineage::Reproduction>,
}

#[derive(Serialize)]
struct Failed {
    failure: query::Failure,
}

fn attempt(project: &Path, row: &query::Attempt) -> Result<Integrity<RunDetails, Failed>> {
    let id = &row.run_id;
    if let query::AttemptStatus::Failed = row.status {
        // A failure record has a checked shape but no manifest.
        let failure = query::failure(&project.join("failures").join(id), id)?;
        return Ok(Integrity::Unverified(Failed { failure }));
    }
    let dir = project.join("runs").join(id);
    let (plan, manifest) = archive::verify(&dir, id)?;
    let summary = run::load_summary(&dir, id, &plan)?;
    Ok(Integrity::Verified(RunDetails {
        label: summary.question,
        engine: manifest.engine,
        build: manifest.build,
        histories: plan.seeds.len(),
        primary: summary.primary,
        change: summary.change,
        variant_minus_control: summary.variant_minus_control,
        precision: summary.precision,
        reproduction: manifest.reproduction,
    }))
}

#[derive(Serialize)]
#[serde(tag = "status", rename = "completed")]
struct Completed {
    label: String,
    primary: Metric,
    prefer: search::Prefer,
    selected_index: usize,
    selected_candidate: search::SearchEntry,
    holdout: search::SearchEntry,
    scope: String,
}

#[derive(Serialize)]
#[serde(tag = "status", rename = "incomplete")]
struct Incomplete {}

fn search_details(project: &Path, row: &query::Search) -> Result<Integrity<Completed, Incomplete>> {
    if !row.result_saved {
        return Ok(Integrity::Unverified(Incomplete {}));
    }
    let checked = search::checked_result(project, &row.search_id)?;
    let result = checked.report;
    let selected_candidate = result
        .discovery
        .into_iter()
        .nth(result.selected_index)
        .ok_or_else(|| {
            Error::new(
                "evidence_mismatch",
                "result.json",
                "Missing selected candidate",
                "Recover the original search results",
            )
        })?;
    Ok(Integrity::Verified(Completed {
        label: checked.question,
        primary: result.primary,
        prefer: result.prefer,
        selected_index: result.selected_index,
        selected_candidate,
        holdout: result.holdout,
        scope: result.scope,
    }))
}
