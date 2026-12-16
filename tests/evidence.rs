//! Exercise discovery and review against a disposable on-disk project.
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};

fn cli(project: &Path, args: &[&str], success: bool) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_simtick"))
        .arg("--project")
        .arg(project)
        .args(args)
        .output()
        .unwrap();
    assert_eq!(out.status.success(), success, "{args:?} {out:?}");
    serde_json::from_slice(if success { &out.stdout } else { &out.stderr }).unwrap()
}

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
    let history = cli(p, &["history"], true);
    assert_eq!(history["attempts"].as_array().unwrap().len(), 1);
    assert_eq!(cli(p, &["status"], true)["run_id"], id);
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
