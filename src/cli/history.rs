//! Opt-in evidence checks for the lightweight history index.
use super::{archive, query, run, search};
use serde_json::{Value, json};
use simtick::Result;
use std::path::Path;

pub(super) fn details(project: &Path) -> Result<Value> {
    let mut index = query::history(project)?;
    for row in index["attempts"].as_array_mut().unwrap() {
        let result = attempt(project, row);
        enrich(row, result);
    }
    for row in index["searches"].as_array_mut().unwrap() {
        let result = search_details(project, row);
        enrich(row, result);
    }
    Ok(index)
}

// Only attach evidence once all checks for this row have succeeded.
fn enrich(row: &mut Value, result: Result<Value>) {
    match result {
        Ok(Value::Object(fields)) => row.as_object_mut().unwrap().extend(fields),
        Ok(_) => unreachable!("history details are objects"),
        Err(error) => {
            row["integrity"] = json!("error");
            row["error"] = json!(error);
        }
    }
}

fn attempt(project: &Path, row: &Value) -> Result<Value> {
    let id = row["run_id"].as_str().unwrap();
    if row["status"] == "failed" {
        // A failure record has a checked shape but no manifest.
        let status = query::status(project, Some(id.to_owned()))?;
        return Ok(json!({"integrity":"unverified","failure":status["failure"]}));
    }
    let dir = project.join("runs").join(id);
    let (plan, manifest) = archive::verify(&dir, id)?;
    let summary = run::load_summary(&dir, id, &plan)?;
    let mut fields = json!({
        "integrity":"verified",
        "label":summary.question,
        "engine":manifest.engine,
        "build":manifest.build,
        "histories":plan.seeds.len(),
        "primary":summary.primary,
        "change":summary.change,
        "variant_minus_control":summary.variant_minus_control,
        "precision":summary.precision
    });
    if let Some(source) = manifest.reproduction {
        fields["reproduction"] = json!(source);
    }
    Ok(fields)
}

fn search_details(project: &Path, row: &Value) -> Result<Value> {
    if row["result_saved"] == false {
        return Ok(json!({"status":"incomplete","integrity":"unverified"}));
    }
    let id = row["search_id"].as_str().unwrap();
    let checked = search::checked_result(project, id)?;
    let result = checked.report;
    let selected = checked.selected_index;
    Ok(json!({
        "status":"completed",
        "integrity":"verified",
        "label":checked.question,
        "primary":result["primary"],
        "prefer":result["prefer"],
        "selected_index":selected,
        "selected_candidate":result["discovery"][selected],
        "holdout":result["holdout"],
        "scope":result["scope"]
    }))
}
