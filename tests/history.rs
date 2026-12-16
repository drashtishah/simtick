use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};

fn history(project: &Path, details: bool) -> Value {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_simtick"));
    cmd.arg("--project").arg(project).arg("history");
    if details {
        cmd.arg("--details");
    }
    let out = cmd.output().unwrap();
    assert!(out.status.success(), "{out:?}");
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn details_read_previous_engine_and_separate_discovery_from_holdout() {
    let project = Path::new("tests/fixtures/0.2.1");
    let plain = history(project, false);
    assert!(plain["attempts"][0].get("label").is_none());
    assert!(plain["searches"][0].get("holdout").is_none());

    let index = history(project, true);
    let run = &index["attempts"][0];
    assert_eq!(run["run_id"], plain["attempts"][0]["run_id"]);
    assert_eq!(run["status"], "completed");
    assert_eq!(run["integrity"], "verified");
    assert_eq!(run["engine"], "0.2.1");
    assert_eq!(run["build"]["target"], "x86_64-apple-darwin");
    assert!(run["label"].as_str().unwrap().contains("carbon price"));
    assert_eq!(run["histories"], 2);
    assert_eq!(run["primary"], "net_return");
    assert_eq!(run["change"]["field"], "carbon_price");
    assert_eq!(run["variant_minus_control"]["negative"], 2);
    assert!(run.get("reproduction").is_none());

    let search = &index["searches"][0];
    assert_eq!(search["integrity"], "verified");
    assert!(
        search["label"]
            .as_str()
            .unwrap()
            .contains("selecting a cap")
    );
    assert_eq!(search["primary"], "mean_hhi");
    assert_eq!(search["selected_index"], 1);
    assert_eq!(search["selected_candidate"]["change"]["variant"], 0.3);
    assert_eq!(search["holdout"]["variant_minus_control"]["count"], 1);
    assert_ne!(
        search["holdout"]["run_id"],
        search["selected_candidate"]["run_id"]
    );
}

#[test]
fn damage_is_local_and_unfinished_attempts_claim_no_verified_result() {
    let temp = tempfile::tempdir().unwrap();
    let project = temp.path();
    let older = "00000000000000000001-1";
    let newer = "00000000000000000002-1";
    let failure = json!({"event":"failure","severity":"error","run_id":older,
        "error":{"code":"invalid","field":"plan","message":"Bad plan",
                 "hint":"Revise plan","retryable":false}});
    for (folder, id, name, body) in [
        ("failures", older, "failure.json", failure.to_string()),
        ("runs", newer, "manifest.json", "{".to_owned()),
        ("searches", older, "design.json", "{}".to_owned()),
        ("searches", newer, "result.json", "{}".to_owned()),
    ] {
        let path = project.join(folder).join(id);
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join(name), body).unwrap();
    }
    let index = history(project, true);
    for row in [&index["attempts"][0], &index["searches"][0]] {
        assert_eq!(row["integrity"], "error");
        assert!(row["error"]["code"].is_string());
        assert!(row.get("variant_minus_control").is_none());
        assert!(row.get("holdout").is_none());
    }
    let failed = &index["attempts"][1];
    assert_eq!(failed["status"], "failed");
    assert_eq!(failed["integrity"], "unverified");
    assert_eq!(failed["failure"], failure);
    let incomplete = &index["searches"][1];
    assert_eq!(incomplete["status"], "incomplete");
    assert_eq!(incomplete["integrity"], "unverified");
    assert!(incomplete.get("holdout").is_none());
    assert_eq!(incomplete["next_argv"][0][3], "history");
}

fn status(project: &Path) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_simtick"))
        .arg("--project")
        .arg(project)
        .arg("status")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn latest_search_and_failure_keep_their_original_index_and_diagnostics() {
    let temp = tempfile::tempdir().unwrap();
    let project = temp.path().join("two words");
    let id = "00000000000000000001-1";
    let nested = project.join("searches").join(id);
    fs::create_dir_all(&nested).unwrap();
    let search = json!({"project":nested,"search_id":id,"result_saved":false,
        "next_argv":[["simtick","--project",nested,"history"]]});
    assert_eq!(
        status(&project),
        json!({"status":"no_standalone_runs",
        "next":"simtick history","latest_search":search})
    );

    let dir = project.join("failures").join(id);
    fs::create_dir_all(&dir).unwrap();
    let failure = json!({"event":"failure","severity":"error","run_id":id,
        "seed":9,"error":{"code":"invalid","field":"plan","message":"Bad plan",
                 "hint":"Revise plan","retryable":true,"source":"example"}});
    let path = dir.join("failure.json");
    fs::write(&path, failure.to_string()).unwrap();
    assert_eq!(
        history(&project, false),
        json!({"attempts":[{"run_id":id,
        "path":format!("failures/{id}"),"status":"failed"}],"searches":[search]})
    );
    assert_eq!(status(&project)["failure"], failure);
    assert_eq!(history(&project, true)["attempts"][0]["failure"], failure);

    let mut bad_diagnostic = failure.clone();
    bad_diagnostic["error"] = json!(["invalid", "plan", "Bad plan", "Revise plan", true]);
    for bad in [
        json!([id, "failure", "error", failure["error"]]),
        bad_diagnostic,
    ] {
        fs::write(&path, bad.to_string()).unwrap();
        assert_eq!(history(&project, true)["attempts"][0]["integrity"], "error");
    }
    fs::write(path, "{}").unwrap();
    let details = history(&project, true);
    let bad = &details["attempts"][0];
    assert_eq!(bad["error"]["code"], "evidence_mismatch");
    assert!(bad.get("failure").is_none());
    assert_eq!(details["searches"][0]["status"], "incomplete");
}
