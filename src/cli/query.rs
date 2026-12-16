use super::{
    io::{disk, load, parse},
    review,
};
use clap::Args;
use serde_json::{Value, json};
use simtick::{Error, Result, experiment::Plan};
use std::{
    fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
};

pub(super) fn valid(id: &str) -> bool {
    id.split_once('-').is_some_and(|(t, p)| {
        t.len() == 20 && !p.is_empty() && t.bytes().chain(p.bytes()).all(|x| x.is_ascii_digit())
    })
}

pub(super) fn locate(project: &Path, id: &str) -> Result<PathBuf> {
    let path = project.join("runs").join(id);
    if !valid(id) || !path.join("manifest.json").is_file() {
        return Err(Error::new(
            "unknown_run",
            "run",
            id,
            "Use history to find a completed run ID under this --project",
        ));
    }
    Ok(path)
}

pub(super) fn history(project: &Path) -> Result<Value> {
    let mut entries = vec![];
    for (folder, status, marker) in [
        ("runs", "completed", "manifest.json"),
        ("failures", "failed", "failure.json"),
    ] {
        let path = project.join(folder);
        if !path.try_exists().map_err(|e| disk(&path, e))? {
            continue;
        }
        for f in fs::read_dir(&path).map_err(|e| disk(&path, e))? {
            let name = f.map_err(|e| disk(&path, e))?.file_name();
            let id = name.to_string_lossy();
            if valid(&id) && path.join(id.as_ref()).join(marker).is_file() {
                entries.push(json!({"run_id":id,"status":status,"path":format!("{folder}/{id}")}));
            }
        }
    }
    entries.sort_by(|a, b| b["run_id"].as_str().cmp(&a["run_id"].as_str()));
    let root = project.join("searches");
    let mut searches = Vec::new();
    if root.try_exists().map_err(|e| disk(&root, e))? {
        for item in fs::read_dir(&root).map_err(|e| disk(&root, e))? {
            let path = item.map_err(|e| disk(&root, e))?.path();
            if let Some(id) = path
                .file_name()
                .and_then(|name| name.to_str())
                .filter(|id| valid(id))
                && path.is_dir()
            {
                let result_saved = path.join("result.json").is_file();
                let next = if result_saved {
                    json!(["simtick", "--project", project, "search", "--verify", id])
                } else {
                    json!(["simtick", "--project", path, "history"])
                };
                searches.push(
                    json!({"search_id":id,"project":path,"result_saved":result_saved,
                    "next_argv":[next]}),
                );
            }
        }
    }
    searches.sort_by(|a, b| b["search_id"].as_str().cmp(&a["search_id"].as_str()));
    Ok(json!({"attempts":entries,"searches":searches}))
}

pub(super) fn status(project: &Path, run: Option<String>) -> Result<Value> {
    let id = if let Some(id) = run {
        id
    } else {
        let list = history(project)?;
        match list["attempts"][0]["run_id"].as_str() {
            Some(id) => id.to_owned(),
            None if !list["searches"][0].is_null() => {
                return Ok(
                    json!({"status":"no_standalone_runs","latest_search":list["searches"][0],"next":"simtick history"}),
                );
            }
            None => return Ok(json!({"status":"empty","next":"simtick example"})),
        }
    };
    if valid(&id) {
        let failed = project.join("failures").join(&id);
        if failed.join("failure.json").is_file() {
            let failure: Value = load(&failed.join("failure.json"))?;
            if failure["run_id"] != id
                || failure["event"] != "failure"
                || failure["severity"] != "error"
                || !failure["error"]["retryable"].is_boolean()
                || ["code", "field", "message", "hint"].iter().any(|&name| {
                    failure["error"][name]
                        .as_str()
                        .is_none_or(|s| s.trim().is_empty())
                })
            {
                return Err(Error::new(
                    "evidence_mismatch",
                    "failure.json",
                    "Incomplete failure record or mismatched run ID",
                    "Recover the original failure record for this ID. Do not rely on its diagnosis",
                ));
            }
            return Ok(
                json!({"status":"failed","run_id":id,"failure":failure,"path":failed,"next":"Inspect failure.json and revise plan.json in a new file"}),
            );
        }
    }
    let dir = locate(project, &id)?;
    let (report, manifest) = review::checked_report(&dir, &id, false)?;
    let plan: Plan = load(&dir.join("plan.json"))?;
    let mut summary = json!(super::run::load_summary(&dir, &id, &plan)?);
    super::add_commands(&mut summary, project);
    let mut result = json!({"run_id":id,"status":"completed","summary":summary,"control":plan.control,
        "unanswered":report["unanswered"],"path":dir,"paths":{"plan":"plan.json","manifest":"manifest.json","review":"review.json",
        "events":"SEED/events.jsonl","results":"SEED/pair.json","findings":"answers/"},
        "integrity":"Use verify to check files and replay to recompute results."});
    if let Some(record) = manifest.reproduction {
        result["reproduction"] = json!(record);
        result["paths"]["reproduction"] = json!(super::lineage::FILE);
    }
    Ok(result)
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

pub(super) fn logs(dir: &Path, id: &str, filter: Filter) -> Result<Value> {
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
