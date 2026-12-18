use super::ids::{self, RunId, SearchId};
use super::{
    io::{disk, load, parse},
    review,
};
use clap::Args;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use simtick::{Error, Result, experiment::Plan};
use std::{
    fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
};

// A link to a staging directory or its marker does not publish a run.
fn has_marker(path: &Path, marker: &str) -> bool {
    path.symlink_metadata().is_ok_and(|m| m.is_dir())
        && path
            .join(marker)
            .symlink_metadata()
            .is_ok_and(|m| m.is_file())
}

pub(super) fn locate(project: &Path, id: &RunId) -> Result<PathBuf> {
    let path = project.join("runs").join(id);
    if !has_marker(&path, "manifest.json") {
        return Err(Error::new(
            "unknown_run",
            "run",
            id.to_string(),
            "Use history to find a completed run ID under this --project",
        ));
    }
    Ok(path)
}

#[derive(Serialize)]
pub(super) struct Index<A = Attempt, S = Search> {
    pub attempts: Vec<A>,
    pub searches: Vec<S>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pending: Vec<Pending>,
}

#[derive(Serialize)]
#[serde(tag = "integrity", rename = "unverified")]
pub(super) struct Pending {
    path: String,
}

#[derive(Serialize)]
pub(super) struct Attempt {
    pub run_id: RunId,
    pub status: AttemptStatus,
    path: String,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum AttemptStatus {
    Completed,
    Failed,
}

#[derive(Serialize)]
pub(super) struct Search {
    pub search_id: SearchId,
    project: PathBuf,
    pub result_saved: bool,
    next_argv: Vec<Vec<String>>,
}

pub(super) fn history(project: &Path) -> Result<Value> {
    Ok(json!(index(project)?))
}

pub(super) fn index(project: &Path) -> Result<Index> {
    let mut entries = vec![];
    let mut pending = vec![];
    for (folder, status, marker) in [
        ("runs", AttemptStatus::Completed, "manifest.json"),
        ("failures", AttemptStatus::Failed, "failure.json"),
    ] {
        let path = project.join(folder);
        if !path.try_exists().map_err(|e| disk(&path, e))? {
            continue;
        }
        for f in fs::read_dir(&path).map_err(|e| disk(&path, e))? {
            let item = f.map_err(|e| disk(&path, e))?;
            let name = item.file_name();
            let Some(name) = name.to_str() else { continue };
            // Both outcomes stage under runs/. Never inspect files still being written.
            if folder == "runs"
                && name.strip_prefix(".pending-").is_some_and(ids::valid)
                && item.file_type().is_ok_and(|kind| kind.is_dir())
            {
                pending.push(Pending {
                    path: format!("{folder}/{name}"),
                });
            } else if let Ok(id) = RunId::try_from(name.to_owned())
                && has_marker(&item.path(), marker)
            {
                entries.push(Attempt {
                    path: format!("{folder}/{id}"),
                    run_id: id,
                    status,
                });
            }
        }
    }
    entries.sort_by(|a, b| b.run_id.cmp(&a.run_id));
    pending.sort_by(|a, b| b.path.cmp(&a.path));
    let root = project.join("searches");
    let mut searches = Vec::new();
    if root.try_exists().map_err(|e| disk(&root, e))? {
        for item in fs::read_dir(&root).map_err(|e| disk(&root, e))? {
            let path = item.map_err(|e| disk(&root, e))?.path();
            if let Some(id) = path
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(|id| SearchId::try_from(id.to_owned()).ok())
                && path.is_dir()
            {
                let result_saved = path.join("result.json").is_file();
                let target = if result_saved { project } else { &path };
                let mut next = vec![
                    "simtick".into(),
                    "--project".into(),
                    target.display().to_string(),
                ];
                if result_saved {
                    next.extend(["search".into(), "--verify".into(), id.to_string()]);
                } else {
                    next.push("history".into());
                }
                searches.push(Search {
                    search_id: id,
                    project: path,
                    result_saved,
                    next_argv: vec![next],
                });
            }
        }
    }
    searches.sort_by(|a, b| b.search_id.cmp(&a.search_id));
    Ok(Index {
        attempts: entries,
        searches,
        pending,
    })
}

// Retain additional diagnostic fields written by other versions.
#[derive(Deserialize, Serialize)]
pub(super) struct Failure {
    run_id: RunId,
    event: String,
    severity: String,
    error: Diagnostic,
    #[serde(flatten)]
    extra: serde_json::Map<String, Value>,
}

#[derive(Deserialize, Serialize)]
struct Diagnostic {
    code: String,
    field: String,
    message: String,
    hint: String,
    retryable: bool,
    #[serde(flatten)]
    extra: serde_json::Map<String, Value>,
}

pub(super) fn failure(dir: &Path, id: &RunId) -> Result<Failure> {
    // Keep malformed JSON distinct from a well-formed but inconsistent record.
    let raw: Value = load(&dir.join("failure.json"))?;
    let mismatch = || {
        Error::new(
            "evidence_mismatch",
            "failure.json",
            "Incomplete failure record or mismatched run ID",
            "Recover the original failure record for this ID. Do not rely on its diagnosis",
        )
    };
    let record: Failure = serde_json::from_value(raw).map_err(|_| mismatch())?;
    let e = &record.error;
    if record.run_id != *id
        || record.event != "failure"
        || record.severity != "error"
        || [&e.code, &e.field, &e.message, &e.hint]
            .iter()
            .any(|s| s.trim().is_empty())
    {
        return Err(mismatch());
    }
    Ok(record)
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum Status {
    Empty {
        next: &'static str,
    },
    NoStandaloneRuns {
        #[serde(skip_serializing_if = "Option::is_none")]
        latest_search: Option<Search>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        pending: Vec<Pending>,
        next: &'static str,
    },
    Failed {
        run_id: RunId,
        failure: Box<Failure>,
        path: PathBuf,
        next: &'static str,
    },
    Completed(Box<Completed>),
}

#[derive(Serialize)]
struct Completed {
    run_id: RunId,
    summary: Value,
    control: simtick::backtest::Strategy,
    unanswered: Vec<String>,
    path: PathBuf,
    paths: Paths,
    integrity: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    reproduction: Option<super::lineage::Reproduction>,
}

#[derive(Serialize)]
struct Paths {
    plan: &'static str,
    manifest: &'static str,
    review: &'static str,
    events: &'static str,
    results: &'static str,
    findings: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    reproduction: Option<&'static str>,
}

pub(super) fn status(project: &Path, run: Option<RunId>) -> Result<Value> {
    Ok(json!(read_status(project, run)?))
}

fn read_status(project: &Path, run: Option<RunId>) -> Result<Status> {
    let id = if let Some(id) = run {
        id
    } else {
        let list = index(project)?;
        match list.attempts.into_iter().next() {
            Some(row) => row.run_id,
            None => {
                let latest_search = list.searches.into_iter().next();
                return Ok(if latest_search.is_some() || !list.pending.is_empty() {
                    Status::NoStandaloneRuns {
                        latest_search,
                        pending: list.pending,
                        next: "simtick history",
                    }
                } else {
                    Status::Empty {
                        next: "simtick example",
                    }
                });
            }
        }
    };
    let failed = project.join("failures").join(&id);
    if has_marker(&failed, "failure.json") {
        return Ok(Status::Failed {
            failure: Box::new(failure(&failed, &id)?),
            run_id: id,
            path: failed,
            next: "Inspect failure.json and revise plan.json in a new file",
        });
    }
    let dir = locate(project, &id)?;
    let (report, manifest) = review::checked_report(&dir, &id, false)?;
    let plan: Plan = load(&dir.join("plan.json"))?;
    let mut summary = json!(super::run::load_summary(&dir, &id, &plan)?);
    super::add_commands(&mut summary, project);
    Ok(Status::Completed(Box::new(Completed {
        run_id: id,
        summary,
        control: plan.control,
        unanswered: report.unanswered,
        path: dir,
        paths: Paths {
            plan: "plan.json",
            manifest: "manifest.json",
            review: "review.json",
            events: "SEED/events.jsonl",
            results: "SEED/pair.json",
            findings: "answers/",
            reproduction: manifest.reproduction.as_ref().map(|_| super::lineage::FILE),
        },
        reproduction: manifest.reproduction,
        integrity: "Use verify to check files and replay to recompute results.",
    })))
}

#[derive(Args)]
pub(super) struct Filter {
    #[arg(long)]
    seed: Option<u64>,
    #[arg(long)]
    month: Option<u32>,
    #[arg(long,value_parser=["initial","hold","rebalance"])]
    event: Option<String>,
    #[arg(long,value_parser=["info","warning"])]
    severity: Option<String>,
    #[arg(long,default_value_t=20,value_parser=clap::value_parser!(u32).range(1..=1000))]
    limit: u32,
    #[arg(long, default_value_t = 0)]
    offset: usize,
}

pub(super) fn logs(dir: &Path, id: &RunId, filter: Filter) -> Result<Value> {
    let (plan, _) = super::archive::verify_selected(dir, id, |name| {
        name.ends_with("events.jsonl")
            && filter
                .seed
                .is_none_or(|s| name == format!("{s}/events.jsonl"))
    })?;
    if let Some(s) = filter.seed
        && !plan.seeds.contains(&s)
    {
        return Err(Error::new(
            "unknown_seed",
            "seed",
            format!("Seed {s} was not run"),
            "Choose a seed from plan.json",
        ));
    }
    if let Some(m) = filter.month
        && m > plan.scenario.months()
    {
        return Err(Error::new(
            "unknown_month",
            "month",
            format!("Month {m} was not run"),
            format!("Choose 0 to {}", plan.scenario.months()),
        ));
    }
    let mut entries = vec![];
    let mut skip = filter.offset;
    for seed in plan.seeds {
        if filter.seed.is_some_and(|s| s != seed) {
            continue;
        }
        let path = dir.join(format!("{seed}/events.jsonl"));
        let reader = BufReader::new(fs::File::open(&path).map_err(|e| disk(&path, e))?);
        for line in reader.lines() {
            let v: Value = parse(line.map_err(|e| disk(&path, e))?.as_bytes())?;
            if filter.month.is_some_and(|m| v["month"] != m)
                || filter.event.as_ref().is_some_and(|s| v["event"] != *s)
                || filter
                    .severity
                    .as_ref()
                    .is_some_and(|s| v["severity"] != *s)
            {
                continue;
            }
            if skip > 0 {
                skip -= 1;
                continue;
            }
            if entries.len() == filter.limit as usize {
                return Ok(json!({"events":entries,"next_offset":filter.offset+entries.len()}));
            }
            entries.push(v);
        }
    }
    Ok(json!({"events":entries,"next_offset":null}))
}
