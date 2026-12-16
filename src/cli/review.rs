//! Append-only findings. A review never changes the numerical artifacts.
use super::archive::{Manifest, verify};
use super::ids::RunId;
use super::io::{disk, input, load, save, stamp};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use simtick::{Error, Result};
use std::{collections::BTreeSet, fs, path::Path};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Answer {
    question_id: String,
    reviewer: String,
    finding: String,
    evidence: Vec<String>,
}

fn placeholder(a: &Answer) -> bool {
    a.reviewer == "name" && a.finding == "Describe the checks and any disagreement"
}

fn check(answer: &Answer, review: &Value, manifest: &Manifest) -> Result<()> {
    for (field, empty) in [
        ("reviewer", answer.reviewer.trim().is_empty()),
        ("finding", answer.finding.trim().is_empty()),
        ("evidence", answer.evidence.is_empty()),
    ] {
        if empty {
            return Err(Error::new(
                "invalid_finding",
                field,
                format!("Missing {field}"),
                "Fill in the reviewer, finding and at least one run-relative evidence path",
            ));
        }
    }
    if !review["questions"]
        .as_array()
        .is_some_and(|qs| qs.iter().any(|q| q["id"] == answer.question_id))
    {
        return Err(Error::new(
            "unknown_question",
            "question_id",
            &answer.question_id,
            "Choose an id from review --run ID",
        ));
    }
    for (index, name) in answer.evidence.iter().enumerate() {
        if name != "manifest.json" && !manifest.sha256.contains_key(name) {
            return Err(Error::new(
                "invalid_finding",
                format!("evidence[{index}]"),
                format!("Unknown evidence path {name:?}"),
                "Use manifest.json or a relative path listed in its sha256 object, such as plan.json",
            ));
        }
    }
    Ok(())
}

pub(super) fn report(dir: &Path, id: &RunId, blind: bool) -> Result<Value> {
    let (report, manifest) = checked_report(dir, id, blind)?;
    let review = report.review;
    Ok(
        json!({"run_id":manifest.run_id,"version":review["version"],"questions":review["questions"],"blind":blind,"answers":report.answers,"unanswered":report.unanswered,
        "note":"Findings are human or agent judgments. An answer does not certify correctness.",
        "allowed_evidence":"manifest.json or any relative path listed in manifest.sha256","answer_format":{"question_id":"","reviewer":"","finding":"","evidence":[]}}),
    )
}

pub(super) struct CheckedReport {
    review: Value,
    answers: Vec<Answer>,
    pub unanswered: Vec<String>,
}

pub(super) fn checked_report(
    dir: &Path,
    id: &RunId,
    blind: bool,
) -> Result<(CheckedReport, Manifest)> {
    let mut answers: Vec<Answer> = vec![];
    let path = dir.join("answers");
    if !blind && path.try_exists().map_err(|e| disk(&path, e))? {
        let mut files = fs::read_dir(&path)
            .map_err(|e| disk(&path, e))?
            .collect::<std::io::Result<Vec<_>>>()
            .map_err(|e| disk(&path, e))?;
        files.sort_by_key(|f| f.file_name());
        for f in files {
            if f.path().extension().is_some_and(|ext| ext == "json") {
                answers.push(load(&f.path())?);
            }
        }
    }
    // Select only from the archive's allowlist. Never open a path from an answer directly.
    let cited: BTreeSet<_> = answers
        .iter()
        .flat_map(|a| a.evidence.iter().map(String::as_str))
        .collect();
    let (_, manifest) = super::archive::verify_selected(dir, id, |name| {
        matches!(name, "review.json" | "summary.json") || cited.contains(name)
    })?;
    let review: Value = load(&dir.join("review.json"))?;
    let mut done = BTreeSet::new();
    for answer in &answers {
        check(answer, &review, &manifest)?;
        if !placeholder(answer) {
            done.insert(answer.question_id.as_str());
        }
    }
    let pending: Vec<_> = review["questions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|q| q["id"].as_str())
        .filter(|id| !done.contains(id))
        .map(str::to_owned)
        .collect();
    Ok((
        CheckedReport {
            review,
            answers,
            unanswered: pending,
        },
        manifest,
    ))
}

pub(super) fn answer(dir: &Path, id: &RunId, file: &Path) -> Result<Value> {
    let (_, manifest) = verify(dir, id)?;
    let review = load(&dir.join("review.json"))?;
    let a: Answer = input(file)?;
    check(&a, &review, &manifest)?;
    if placeholder(&a) {
        return Err(Error::new(
            "invalid_finding",
            "finding",
            "Unedited review template",
            "Describe the calculation, disagreement or unresolved issue and identify the reviewer",
        ));
    }
    let folder = dir.join("answers");
    fs::create_dir_all(&folder).map_err(|e| disk(&folder, e))?;
    let name = stamp()?;
    let temp = folder.join(format!("{name}.pending"));
    save(&temp, &a)?;
    fs::rename(&temp, folder.join(format!("{name}.json"))).map_err(|e| disk(&folder, e))?;
    Ok(
        json!({"run_id":id,"review_version":review["version"],"question_id":a.question_id,"file":format!("answers/{name}.json")}),
    )
}
