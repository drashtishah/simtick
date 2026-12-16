use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};

struct Project(tempfile::TempDir);
impl Project {
    fn new() -> Self {
        Self(tempfile::tempdir().unwrap())
    }
    fn invoke(&self, args: &[&str], data: Value, success: bool) -> Value {
        let mut child = Command::new(env!("CARGO_BIN_EXE_simtick"))
            .arg("--project")
            .arg(self.0.path())
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        if !data.is_null() {
            write!(child.stdin.take().unwrap(), "{data}").unwrap();
        }
        let out = child.wait_with_output().unwrap();
        assert_eq!(out.status.success(), success, "{args:?} {out:?}");
        let (payload, empty) = if success {
            (out.stdout, out.stderr)
        } else {
            (out.stderr, out.stdout)
        };
        assert!(empty.is_empty());
        serde_json::from_slice(&payload).unwrap()
    }
    fn call(&self, args: &[&str]) -> Value {
        self.invoke(args, Value::Null, true)
    }
    fn start(&self, example: &str) -> Value {
        self.invoke(&["run", "-"], self.call(&["example", example]), true)
    }
}

#[test]
fn paired_replays_and_inspection() {
    let p = Project::new();
    for example in ["cap", "carbon", "custom"] {
        let result = p.start(example);
        let id = result["run_id"].as_str().unwrap();
        assert_eq!(p.call(&["status"])["run_id"], id);
        assert_eq!(p.call(&["verify", "--run", id])["verified"], true);
        assert_eq!(p.call(&["replay", "--run", id])["pairs"], 3);
        let pair = p.call(&["inspect", "--run", id, "--seed", "7"]);
        assert_eq!(
            pair["overall"]["primary_delta"],
            result["first_pairs"][0]["delta"]
        );
        let close = p.call(&["inspect", "--run", id, "--seed", "7", "--month", "7"]);
        assert_eq!(close["variant"]["carbon_price"], 50.);
        if example == "carbon" {
            assert_eq!(close["control"]["carbon_price"], 0.);
            assert_eq!(
                close["control"]["stocks"][0]["company_shock"],
                close["variant"]["stocks"][0]["company_shock"]
            );
        }
        let log = p.call(&[
            "logs", "--run", id, "--seed", "7", "--month", "7", "--limit", "1",
        ]);
        assert_eq!(log["next_offset"], 1);
        assert_eq!(log["events"][0]["event"], "rebalance");
        for (flag, code) in [("--seed", "unknown_seed"), ("--month", "unknown_month")] {
            assert_eq!(
                p.invoke(&["logs", "--run", id, flag, "999"], Value::Null, false)["error"]["code"],
                code
            );
        }
    }
    assert_eq!(
        p.call(&["history"])["attempts"].as_array().unwrap().len(),
        3
    );
}

#[test]
fn malformed_plans_are_actionable_and_validation_is_read_only() {
    let p = Project::new();
    let mut plan = p.call(&["example"]);
    let valid = p.invoke(&["validate", "-"], plan.clone(), true);
    assert_eq!(valid["change"]["field"], "cap");
    plan["comparison"]["variant"]["cost_bps"] = json!(12);
    assert_eq!(
        p.invoke(&["run", "-"], plan.clone(), false)["error"]["code"],
        "uncontrolled_comparison"
    );
    plan.as_object_mut().unwrap().remove("question");
    assert_eq!(
        p.invoke(&["validate", "-"], plan, false)["error"]["field"],
        "question"
    );
    assert_eq!(p.call(&["status"])["status"], "empty");
    assert_eq!(fs::read_dir(p.0.path()).unwrap().count(), 0);
}

#[test]
fn spoiled_artifacts_are_never_used_as_evidence() {
    let p = Project::new();
    let result = p.start("cap");
    let id = result["run_id"].as_str().unwrap();
    for (name, args) in [
        (
            "7/control.json",
            vec!["inspect", "--run", id, "--seed", "7", "--month", "1"],
        ),
        ("7/events.jsonl", vec!["logs", "--run", id]),
        ("summary.json", vec!["status"]),
        ("review.json", vec!["review", "--run", id]),
        ("plan.json", vec!["verify", "--run", id]),
    ] {
        let file = p.0.path().join("runs").join(id).join(name);
        let original = fs::read(&file).unwrap();
        fs::write(&file, b"{}").unwrap();
        let rejected = p.invoke(&args, Value::Null, false);
        assert_eq!(rejected["error"]["code"], "evidence_mismatch");
        assert_eq!(rejected["error"]["field"], name);
        assert_eq!(
            p.invoke(&["replay", "--run", id], Value::Null, false)["error"]["field"],
            name
        );
        fs::write(&file, original).unwrap();
    }
}

#[test]
fn independent_review_and_saved_finding() {
    let p = Project::new();
    let result = p.start("cap");
    let id = result["run_id"].as_str().unwrap();
    let mut a = json!({"question_id":"integrity","reviewer":"test","finding":"Reproduced all three pairs","evidence":["manifest.json","7/pair.json"]});
    p.invoke(&["answer", "--run", id, "-"], a.clone(), true);
    assert_eq!(p.call(&["review", "--run", id])["answers"][0], a);
    assert_eq!(
        p.call(&["review", "--run", id, "--blind"])["answers"],
        json!([])
    );
    a["evidence"][1] = json!("missing");
    assert_eq!(
        p.invoke(&["answer", "--run", id, "-"], a, false)["error"]["field"],
        "evidence[1]"
    );
    assert_eq!(p.call(&["replay", "--run", id])["replayed"], true);
}

#[test]
fn failed_trials_cannot_pass_as_completed_runs() {
    let p = Project::new();
    let mut plan = p.call(&["example", "carbon"]);
    plan["comparison"]["values"] = json!([1e308, 0., 0.]);
    let result = p.invoke(&["run", "-"], plan, false);
    assert!(
        result["error"]["field"]
            .as_str()
            .unwrap()
            .contains("variant")
    );
    assert_eq!(p.call(&["status"])["status"], "failed");
    assert_eq!(p.call(&["history"])["attempts"][0]["status"], "failed");
}

#[test]
fn delayed_decision_can_be_traced_to_its_source_frame() {
    let p = Project::new();
    let result = p.start("lag");
    let id = result["run_id"].as_str().unwrap();
    let month = p.call(&["inspect", "--run", id, "--seed", "7", "--month", "7"]);
    assert_eq!(month["variant"]["lagged_signal"]["month"], 6);
    assert_eq!(month["variant"]["record"]["signal_month"], 6);
    assert_eq!(month["control"]["record"]["signal_month"], 7);
    assert_eq!(month["variant"]["lagged_signal"]["carbon_price"], 0.);
    assert_eq!(month["variant"]["carbon_price"], 50.);
}

#[test]
fn standalone_market_matches_both_portfolios_input() {
    let p = Project::new();
    let plan = p.call(&["example", "cap"]);
    let market = p.invoke(
        &["generate", "-", "--seed", "7", "--full"],
        plan["scenario"].clone(),
        true,
    );
    let one = p.call(&["generate", "--seed", "7", "--month", "7"]);
    assert_eq!(one["frame"], market["frames"][7]);
    let brief = p.call(&["generate", "--seed", "7"]);
    let result = p.start("cap");
    let path =
        p.0.path()
            .join("runs")
            .join(result["run_id"].as_str().unwrap());
    let manifest: Value =
        serde_json::from_slice(&fs::read(path.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["sha256"]["7/market.json"], brief["market_sha256"]);
    let raw = Command::new(env!("CARGO_BIN_EXE_simtick"))
        .args(["generate", "--seed", "7", "--full"])
        .output()
        .unwrap();
    assert!(raw.status.success());
    assert_eq!(raw.stdout, fs::read(path.join("7/market.json")).unwrap());
    let saved: Value =
        serde_json::from_slice(&fs::read(path.join("7/market.json")).unwrap()).unwrap();
    assert_eq!(saved, market);
}

#[test]
fn standalone_market_explains_how_to_fix_a_plan_input() {
    let p = Project::new();
    let error = p.invoke(
        &["generate", "-", "--seed", "7"],
        p.call(&["example"]),
        false,
    );
    assert!(
        error["error"]["hint"]
            .as_str()
            .unwrap()
            .contains("schema --scenario")
    );
    let error = p.invoke(
        &["generate", "--seed", "7", "--month", "13"],
        Value::Null,
        false,
    );
    assert_eq!(error["error"]["code"], "unknown_month");
}

#[test]
fn cost_sensitivity_matches_the_reviewed_interaction_and_rejects_confounds() {
    let p = Project::new();
    let result = p.call(&["cost-sensitivity"]);
    assert_eq!(result["matched_markets"], 64);
    let effect = &result["change_in_effect"];
    assert!((effect["mean"].as_f64().unwrap() * 100. + 0.01613784).abs() < 1e-8);
    assert!((effect["monte_carlo_se"].as_f64().unwrap() * 100. - 0.00051358).abs() < 1e-8);
    let paid = result["second"]["run_id"].as_str().unwrap();
    let reversed = p.call(&["cost-sensitivity", "--run", paid, "--cost-bps", "0"]);
    assert_eq!(reversed["first"]["run_id"], paid);
    assert_eq!(
        p.call(&["history"])["attempts"].as_array().unwrap().len(),
        3
    );
    assert_eq!(
        reversed["change_in_effect"]["mean"].as_f64(),
        effect["mean"].as_f64().map(|x| -x)
    );
    let error = p.invoke(&["cost-sensitivity", "--run", paid], Value::Null, false);
    assert_eq!(error["error"]["code"], "invalid_cost_comparison");
    let carbon = p.start("carbon");
    let error = p.invoke(
        &[
            "cost-sensitivity",
            "--run",
            carbon["run_id"].as_str().unwrap(),
        ],
        Value::Null,
        false,
    );
    assert_eq!(error["error"]["code"], "requires_rule");
}

#[test]
fn sensitivity_rejects_a_trial_where_the_fee_itself_is_the_treatment() {
    let p = Project::new();
    let mut plan = p.call(&["example", "cap"]);
    plan["comparison"]["field"] = json!("cost_bps");
    plan["comparison"]["variant"] = plan["control"].clone();
    plan["comparison"]["variant"]["cost_bps"] = json!(15.);
    let run = p.invoke(&["run", "-"], plan, true);
    let id = run["run_id"].as_str().unwrap();
    let error = p.invoke(
        &["cost-sensitivity", "--run", id, "--cost-bps", "50"],
        Value::Null,
        false,
    );
    assert_eq!(error["error"]["code"], "invalid_cost_comparison");
    assert_eq!(
        p.call(&["history"])["attempts"].as_array().unwrap().len(),
        1
    );
}
