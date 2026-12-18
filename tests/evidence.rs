//! Exercise discovery and review against a disposable on-disk project.
pub mod common;

use common::cli;
use serde_json::json;
use std::{fs, path::Path};

fn start(project: &Path) -> String {
    let plan = cli(project, &["example", "cap"], true);
    let file = project.join("plan.json");
    fs::write(&file, plan.to_string()).unwrap();
    cli(project, &["run", file.to_str().unwrap()], true)["run_id"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn partial_copies_and_interrupted_writes_do_not_shadow_the_latest_attempt() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let id = start(p);
    let later = "09999999999999999999-1";
    for (folder, marker) in [("runs", "manifest.json"), ("failures", "failure.json")] {
        let dir = p.join(folder);
        fs::create_dir_all(dir.join(later)).unwrap();
        fs::write(dir.join(later).join("plan.json"), "{}").unwrap();
        fs::write(dir.join("09999999999999999999-2"), "{}").unwrap();
        let pending = dir.join(format!(".pending-{later}"));
        fs::create_dir(&pending).unwrap();
        fs::write(pending.join(marker), "{}").unwrap();
    }
    for args in [&["history"][..], &["history", "--details"]] {
        let history = cli(p, args, true);
        assert_eq!(history["attempts"].as_array().unwrap().len(), 1);
        assert_eq!(history["attempts"][0]["run_id"], id);
        assert_eq!(
            history["pending"],
            json!([{"path":format!("runs/.pending-{later}"),"integrity":"unverified"}])
        );
    }
    let status = cli(p, &["status"], true);
    assert_eq!(status["run_id"], id);
    assert!(status.get("pending").is_none());
}

#[test]
fn pending_folders_are_visible_without_reading_or_promoting_their_contents() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let older = "00000000000000000001-1";
    let newer = "00000000000000000002-1";
    let first = format!("runs/.pending-{older}");
    let second = format!("runs/.pending-{newer}");
    fs::create_dir_all(p.join(&first)).unwrap();
    fs::create_dir(p.join(&second)).unwrap();
    for marker in ["manifest.json", "failure.json"] {
        fs::write(p.join(&second).join(marker), "{").unwrap();
    }
    let pending = json!([
        {"path":second,"integrity":"unverified"},
        {"path":first,"integrity":"unverified"}
    ]);
    for args in [&["history"][..], &["history", "--details"]] {
        assert_eq!(
            cli(p, args, true),
            json!({"attempts":[],"searches":[],"pending":pending})
        );
    }
    assert_eq!(
        cli(p, &["status"], true),
        json!({"status":"no_standalone_runs","pending":pending,"next":"simtick history"})
    );
    assert_eq!(
        cli(p, &["status", "--run", newer], false)["error"]["code"],
        "unknown_run"
    );
    fs::create_dir_all(p.join("searches").join(older)).unwrap();
    let status = cli(p, &["status"], true);
    assert_eq!(status["latest_search"]["search_id"], older);
    assert_eq!(status["pending"], pending);
}

#[test]
fn unrelated_names_files_and_links_do_not_create_pending_work() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let runs = p.join("runs");
    fs::create_dir_all(runs.join(".pending-1-2")).unwrap();
    fs::create_dir(runs.join(".pending-00000000000000000001-1.old")).unwrap();
    fs::write(runs.join(".pending-00000000000000000002-1"), "{}").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(p, runs.join(".pending-00000000000000000003-1")).unwrap();
    for args in [&["history"][..], &["history", "--details"]] {
        assert_eq!(cli(p, args, true), json!({"attempts":[],"searches":[]}));
    }
    assert_eq!(
        cli(p, &["status"], true),
        json!({"status":"empty","next":"simtick example"})
    );
}

#[cfg(unix)]
#[test]
fn links_to_pending_directories_or_markers_cannot_publish_an_attempt() {
    use std::os::unix::fs::symlink;

    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let id = start(p);
    let run = p.join("runs").join(&id);
    let pending = p.join(format!("runs/.pending-{id}"));
    fs::rename(&run, &pending).unwrap();
    symlink(&pending, &run).unwrap();
    let failure = p.join("failures").join(&id);
    fs::create_dir_all(&failure).unwrap();
    fs::write(pending.join("failure.json"), "{").unwrap();
    symlink(pending.join("failure.json"), failure.join("failure.json")).unwrap();

    let history = cli(p, &["history", "--details"], true);
    assert_eq!(history["attempts"], json!([]));
    assert_eq!(history["pending"].as_array().unwrap().len(), 1);
    assert_eq!(cli(p, &["status"], true)["status"], "no_standalone_runs");
    for command in ["status", "verify"] {
        assert_eq!(
            cli(p, &[command, "--run", &id], false)["error"]["code"],
            "unknown_run"
        );
    }
}

#[test]
fn empty_answer_template_leaves_all_questions_open() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let id = start(p);
    let review = cli(p, &["review", "--run", &id], true);
    let template = &review["answer_format"];
    let file = p.join("answer.json");
    fs::write(&file, template.to_string()).unwrap();
    let rejected = cli(p, &["answer", "--run", &id, file.to_str().unwrap()], false);
    assert_eq!(rejected["error"]["code"], "invalid_finding");
    assert_eq!(
        template,
        &json!({"question_id":"","reviewer":"","finding":"","evidence":[]})
    );
    assert_eq!(cli(p, &["review", "--run", &id], true), review);
}

#[test]
fn review_checks_cited_files_and_blind_review_ignores_prior_findings() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let id = start(p);
    let review = ["review", "--run", &id];
    let blind = ["review", "--run", &id, "--blind"];
    let initial = cli(p, &blind, true);
    let finding = json!({"question_id":"integrity","reviewer":"test","finding":"Checked pair 7","evidence":["manifest.json","7/pair.json"]});
    let file = p.join("answer.json");
    fs::write(&file, finding.to_string()).unwrap();
    cli(p, &["answer", "--run", &id, file.to_str().unwrap()], true);
    let dir = p.join("runs").join(&id);
    fs::write(dir.join("19/pair.json"), "{}").unwrap();
    assert_eq!(cli(p, &review, true)["answers"][0], finding);
    fs::write(dir.join("7/pair.json"), "{}").unwrap();
    for args in [&review[..], &["status"]] {
        let result = cli(p, args, false);
        assert_eq!(result["error"]["code"], "evidence_mismatch");
        assert_eq!(result["error"]["field"], "7/pair.json");
    }
    assert_eq!(cli(p, &blind, true), initial);
}

#[test]
fn inspect_warns_when_a_large_fee_exposes_lost_precision() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    // A wins the initial tie. Its carbon charge then forces a full switch to B.
    let control = json!({"top_k":1,"weighting":{"score":{"sub":[{"constant":1},"carbon_cost"]}},"cost_bps":0});
    let mut variant = control.clone();
    variant["cost_bps"] = json!(9999.999999999998);
    let company = |id: &str, tonnes: u32| {
        json!({"id":id,"sector":"test","margin":1,"pe":1,
        "shares":1,"revenue":1,"tonnes":tonnes,"pass_through":0})
    };
    let plan = json!({
        "schema_version":1,"seeds":[7],"primary":"net_return",
        "question":"Does the fee reduce returns?","hypothesis":"Yes",
        "scenario":{
            "noise":{"company":0,"market":0,"sector":0},
            "companies":[company("A",1),company("B",0)],
            "phases":[{"name":"p","months":1,"monthly_growth":1e16,"carbon_price":1}]
        },
        "control":control,"comparison":{"kind":"rule","field":"cost_bps","variant":variant}
    });
    let file = p.join("fee.json");
    fs::write(&file, plan.to_string()).unwrap();
    let result = cli(p, &["run", file.to_str().unwrap()], true);
    let id = result["run_id"].as_str().unwrap();
    let close = cli(
        p,
        &["inspect", "--run", id, "--seed", "7", "--month", "1"],
        true,
    );
    assert!(close["control"].get("attribution_warning").is_none());
    let variant = &close["variant"];
    let stock = variant["contributions"]["A"]["contribution"]
        .as_f64()
        .unwrap();
    assert_eq!(stock + variant["cost_return"].as_f64().unwrap(), 2.);
    assert_eq!(variant["net_return"], 1.);
    assert!(variant["attribution_warning"].is_string());
}

#[cfg(unix)]
#[test]
fn a_project_using_a_linked_storage_root_can_read_its_published_run() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let storage = p.join("storage");
    fs::create_dir(&storage).unwrap();
    std::os::unix::fs::symlink(&storage, p.join("runs")).unwrap();
    let id = start(p);
    assert_eq!(cli(p, &["status"], true)["run_id"], id);
    assert_eq!(cli(p, &["history"], true)["attempts"][0]["run_id"], id);
    assert_eq!(cli(p, &["verify", "--run", &id], true)["verified"], true);
}
