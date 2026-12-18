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

#[test]
fn regeneration_checks_the_saved_plan_to_market_link() {
    use sha2::{Digest, Sha256};
    let p = Project::new();
    for (name, count) in [("carbon", 6), ("cap", 3)] {
        let result = p.start(name);
        let id = result["run_id"].as_str().unwrap();
        let verify = ["verify", "--run", id, "--regenerate"];
        let proof = p.call(&verify);
        assert_eq!(proof["regenerated_markets"], count);
        assert_eq!(proof["build"]["source_sha256"].as_str().unwrap().len(), 64);
        let dir = p.0.path().join("runs").join(id);
        let spec = dir.join("plan.json");
        let meta = dir.join("manifest.json");
        let mut plan: Value = serde_json::from_slice(&fs::read(&spec).unwrap()).unwrap();
        // A self-consistent archive can still contain markets from a different plan.
        plan["scenario"]["noise"]["market"] = json!(0.025);
        let bytes = serde_json::to_vec(&plan).unwrap();
        let mut manifest: Value = serde_json::from_slice(&fs::read(&meta).unwrap()).unwrap();
        manifest["sha256"]["plan.json"] = json!(format!("{:x}", Sha256::digest(&bytes)));
        fs::write(&spec, bytes).unwrap();
        fs::write(&meta, serde_json::to_vec(&manifest).unwrap()).unwrap();
        assert_eq!(p.call(&["verify", "--run", id])["verified"], true);
        assert_eq!(
            p.invoke(&verify, Value::Null, false)["error"]["code"],
            "regeneration_mismatch"
        );
    }
}

#[test]
fn different_builds_cannot_be_mixed_in_a_fee_study() {
    let p = Project::new();
    let result = p.start("cap");
    let id = result["run_id"].as_str().unwrap();
    let path = p.0.path().join("runs").join(id).join("manifest.json");
    let mut manifest: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    // A bracket in a string is not a positional record. Verification accepts
    // another target, though a fee comparison requires the current build.
    let mut alternate = manifest.clone();
    alternate["build"]["target"] = json!("test[target]");
    fs::write(&path, serde_json::to_vec_pretty(&alternate).unwrap()).unwrap();
    assert_eq!(p.call(&["verify", "--run", id])["verified"], true);
    manifest["build"]["source_sha256"] = json!("0".repeat(64));
    for legacy in [false, true] {
        if legacy {
            manifest.as_object_mut().unwrap().remove("build");
            manifest["engine"] = json!("0.2.0");
            manifest["generator"] = json!("annual-pe-v1");
        }
        fs::write(&path, serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
        assert_eq!(p.call(&["verify", "--run", id])["verified"], true);
        assert_eq!(
            p.invoke(&["cost-sensitivity", "--run", id], Value::Null, false)["error"]["code"],
            "different_build"
        );
        assert_eq!(
            p.call(&["history"])["attempts"].as_array().unwrap().len(),
            1
        );
    }
}

#[test]
fn keep_original_error_when_archiving_the_failure_fails() {
    let p = Project::new();
    fs::write(p.0.path().join("failures"), b"occupied").unwrap();
    let mut plan = p.call(&["example", "carbon"]);
    plan["comparison"]["values"] = json!([1e308, 0., 0.]);
    let result = p.invoke(&["run", "-"], plan, false);
    assert_eq!(result["error"]["code"], "numeric_range");
    assert!(
        result["error"]["hint"]
            .as_str()
            .unwrap()
            .contains(".pending-")
    );
    let pending = fs::read_dir(p.0.path().join("runs"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let failure: Value =
        serde_json::from_slice(&fs::read(pending.join("failure.json")).unwrap()).unwrap();
    assert_eq!(failure["error"]["code"], "numeric_range");
    assert_eq!(
        p.invoke(&["status"], Value::Null, false)["error"]["code"],
        "io"
    );
}

#[test]
fn a_lost_fee_effect_cannot_be_called_a_tie() {
    let p = Project::new();
    let mut plan = p.call(&["example", "cap"]);
    plan["seeds"] = json!([7]);
    plan["primary"] = json!("net_return");
    plan["scenario"]["phases"] =
        json!([{"name":"rally","months":1,"monthly_growth":1e16,"carbon_price":0}]);
    plan["control"]["cost_bps"] = json!(0.);
    plan["comparison"]["variant"]["cost_bps"] = json!(0.);
    let summary = p.invoke(&["run", "-"], plan, true);
    let id = summary["run_id"].as_str().unwrap();
    let args = ["cost-sensitivity", "--run", id, "--cost-bps", "1e-10"];
    assert_eq!(
        p.invoke(&args, Value::Null, false)["error"]["code"],
        "analysis_precision"
    );
}

#[test]
fn machine_guidance_exposes_review_checks_and_safe_seed_handling() {
    let p = Project::new();
    let info = p.call(&["capabilities"]);
    assert!(
        info["reproduction"]
            .as_str()
            .unwrap()
            .contains("--regenerate")
    );
    assert!(info["review_lenses"]["skeptic"].is_string());
    let reviews = info["review_sequence"].as_array().unwrap();
    let roles: Vec<_> = reviews
        .iter()
        .map(|step| {
            assert!(!step["task"].as_str().unwrap().trim().is_empty());
            step["role"].as_str().unwrap()
        })
        .collect();
    assert_eq!(
        roles,
        [
            "model_validator",
            "numerical_analyst",
            "simulation_statistician",
            "performance_analyst",
            "portfolio_operations",
            "rust_maintainer",
            "systems_architect",
            "research_director",
        ]
    );
    assert!(
        info["design"]["limits"]
            .as_str()
            .unwrap()
            .contains("9007199254740991")
    );
    let schema = p.call(&["schema"]);
    assert_eq!(schema["properties"]["schema_version"]["const"], 1);
    let seeds = &schema["properties"]["seeds"];
    assert_eq!(seeds["minItems"], 1);
    assert_eq!(seeds["maxItems"], 10000);
    assert_eq!(seeds["uniqueItems"], true);
    let run = p.start("cap");
    let id = run["run_id"].as_str().unwrap();
    let old = json!({"question_id":"integrity","reviewer":"name","finding":"Describe the checks and any disagreement","evidence":["plan.json","summary.json"]});
    assert_eq!(
        p.invoke(&["answer", "--run", id, "-"], old, false)["error"]["code"],
        "invalid_finding"
    );
}

#[test]
fn rule_names_match_the_schema_and_preserve_default_settings() {
    let p = Project::new();
    let plan_schema = p.call(&["schema"]);
    let search_schema = p.call(&["schema", "--search"]);
    let fields = &plan_schema["$defs"]["StrategyField"]["enum"];
    assert_eq!(fields.as_array().unwrap().len(), 6);
    assert_eq!(search_schema["$defs"]["StrategyField"]["enum"], *fields);
    let mut plan = p.call(&["example", "cap"]);
    plan["comparison"]["variant"]
        .as_object_mut()
        .unwrap()
        .remove("signal_lag_months");
    let trial = p.invoke(&["validate", "-"], plan.clone(), true);
    assert_eq!(
        trial["resolved"]["comparison"]["variant"]["signal_lag_months"],
        0
    );
    plan["comparison"]["field"] = json!("caps");
    let typo = p.invoke(&["validate", "-"], plan.clone(), false);
    assert_eq!(typo["error"]["code"], "invalid_json");
    assert!(typo["error"]["message"].as_str().unwrap().contains("caps"));
    plan["comparison"]["field"] = json!("cost_bps");
    let mismatch = p.invoke(&["validate", "-"], plan, false);
    assert_eq!(mismatch["error"]["code"], "uncontrolled_comparison");
    assert_eq!(mismatch["error"]["field"], "comparison.field");
    assert!(
        p.call(&["history"])["attempts"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn id_errors_distinguish_bad_text_from_a_missing_run_or_search() {
    let p = Project::new();
    for text in ["../outside", "00000000000000000010-2/.."] {
        let run = p.invoke(&["verify", "--run", text], Value::Null, false);
        assert_eq!(run["error"]["code"], "unknown_run");
        assert_eq!(run["error"]["field"], "run");
        let search = p.invoke(&["search", "--verify", text], Value::Null, false);
        assert_eq!(search["error"]["code"], "evidence_mismatch");
        assert_eq!(search["error"]["field"], "search_id");
    }
    // The two strings share a format. A real ID still has to exist under
    // the right project directory for the requested operation.
    let run = p.start("cap");
    let id = run["run_id"].as_str().unwrap();
    let missing = p.invoke(&["search", "--verify", id], Value::Null, false);
    assert_eq!(missing["error"]["code"], "io");
    let search = "00000000000000000011-2";
    fs::create_dir_all(p.0.path().join("searches").join(search)).unwrap();
    let missing = p.invoke(&["status", "--run", search], Value::Null, false);
    assert_eq!(missing["error"]["code"], "unknown_run");
    assert_eq!(p.call(&["verify", "--run", id])["verified"], true);
}

#[test]
fn run_and_search_agree_on_each_source_of_randomness() {
    let project = Project::new();
    let mut design = project.call(&["search", "--example"]);
    for (source, scale, deterministic) in [
        ("market", -0.0, true),
        ("market", 0.01, false),
        ("sector", 0.01, false),
        ("company", 0.01, false),
        ("market", 1e-20, false),
        ("sector", 1e-20, false),
        ("company", 1e-20, false),
    ] {
        let mut noise = json!({"market":0.0, "sector":0.0, "company":0.0});
        noise[source] = json!(scale);
        design["plan"]["scenario"]["noise"] = noise;
        let summary = project.invoke(&["run", "-"], design["plan"].clone(), true);
        assert_eq!(summary["all_noise_zero"], deterministic, "{source} {scale}");

        let check = project.invoke(
            &["search", "-", "--validate"],
            design.clone(),
            !deterministic,
        );
        if !deterministic {
            assert_eq!(check["valid"], true, "{source} {scale}");
        } else {
            assert_eq!(check["error"]["code"], "invalid_search");
            assert_eq!(check["error"]["field"], "plan.scenario.noise");
        }
    }
}

#[test]
fn a_fee_interaction_needs_four_resolvable_fee_totals() {
    let p = Project::new();
    let mut plan = p.call(&["example", "cap"]);
    plan["seeds"] = json!([7]);
    plan["primary"] = json!("fees");
    plan["scenario"]["phases"] =
        json!([{"name":"rally","months":1,"monthly_growth":1e20,"carbon_price":0}]);
    plan["control"]["cost_bps"] = json!(102.);
    plan["comparison"]["variant"]["cost_bps"] = json!(102.);
    let summary = p.invoke(&["run", "-"], plan, true);
    let id = summary["run_id"].as_str().unwrap();
    let args = [
        "cost-sensitivity",
        "--run",
        id,
        "--cost-bps",
        "102.00000000000001",
    ];
    let error = p.invoke(&args, Value::Null, false);
    assert_eq!(error["error"]["code"], "analysis_precision");
    assert_eq!(error["error"]["field"], "7/pair.json");
}

#[test]
fn industry_selloffs_can_reverse_the_cap_effect_at_the_same_market_loss() {
    let p = Project::new();
    for (common, rates, effect) in [
        (0., json!({"materials":-0.028}), 0.0032),
        (0., json!({"apparel":-0.07}), -0.008),
        (0., json!({"materials":-0.016,"apparel":-0.03}), -0.0016),
        (-0.02, json!({}), 0.),
    ] {
        let mut plan = p.call(&["example", "sector"]);
        let phase = &mut plan["scenario"]["phases"][0];
        phase["monthly_growth"] = json!(common);
        phase["sector_growth"] = rates;
        let run = p.invoke(&["run", "-"], plan, true);
        let id = run["run_id"].as_str().unwrap();
        let close = p.call(&["inspect", "--run", id, "--seed", "7", "--month", "1"]);
        assert!((close["control"]["net_return"].as_f64().unwrap() + 0.02).abs() < 1e-14);
        assert!((run["first_pairs"][0]["delta"].as_f64().unwrap() - effect).abs() < 1e-14);
        assert_eq!(p.call(&["replay", "--run", id])["pairs"], 1);
    }
}

#[test]
fn compare_sector_paths_checks_the_effective_treatment() {
    let p = Project::new();
    let mut plan = p.call(&["example", "sector"]);
    plan["comparison"] = json!({"kind":"sector_growth","sector":"materials","values":[0.]});
    let run = p.invoke(&["run", "-"], plan.clone(), true);
    let id = run["run_id"].as_str().unwrap();
    let close = p.call(&["inspect", "--run", id, "--seed", "7", "--month", "1"]);
    assert_eq!(close["variant"]["stocks"][0]["revenue"], 10_000_000.);
    assert_eq!(close["control"]["stocks"][0]["revenue"], 9_720_000.);
    assert_eq!(
        p.call(&["verify", "--run", id, "--regenerate"])["regenerated_markets"],
        2
    );
    assert_eq!(p.call(&["replay", "--run", id])["pairs"], 1);
    for (sector, values) in [
        ("materials", json!([-0.028])),
        ("apparel", json!([0.])),
        ("unknown", json!([0.01])),
        ("materials", json!([])),
        ("materials", json!([-1.])),
    ] {
        plan["comparison"] = json!({"kind":"sector_growth","sector":sector,"values":values});
        p.invoke(&["validate", "-"], plan.clone(), false);
    }
    plan["comparison"] = json!({"kind":"scenario","field":"monthly_growth","values":[0.02]});
    plan["scenario"]["phases"][0]["sector_growth"]["apparel"] = json!(0.);
    p.invoke(&["validate", "-"], plan.clone(), false);
    for rates in [json!({"materials":-1.}), json!({"Materials":0.02})] {
        plan["scenario"]["phases"][0]["sector_growth"] = rates;
        assert_eq!(
            p.invoke(&["validate", "-"], plan.clone(), false)["error"]["code"],
            "invalid_scenario"
        );
    }
}

#[test]
fn sector_comparison_resolves_inherited_and_explicit_rates_in_order() {
    let p = Project::new();
    let mut plan = p.call(&["example", "sector"]);
    plan["scenario"]["phases"] = json!([
        {"name":"up","months":1,"monthly_growth":0.1,"carbon_price":0},
        {"name":"down","months":1,"monthly_growth":-0.05,"sector_growth":{"materials":-0.2},"carbon_price":0}
    ]);
    plan["comparison"] = json!({"kind":"sector_growth","sector":"materials","values":[0.,0.1]});
    let run = p.invoke(&["run", "-"], plan, true);
    assert_eq!(run["change"]["control"], json!([0.1, -0.2]));
    let id = run["run_id"].as_str().unwrap();
    let close = p.call(&["inspect", "--run", id, "--seed", "7", "--month", "2"]);
    assert_eq!(close["control"]["stocks"][0]["revenue"], 8_800_000.);
    assert_eq!(close["variant"]["stocks"][0]["revenue"], 11_000_000.);
    for side in ["control", "variant"] {
        assert_eq!(close[side]["stocks"][2]["revenue"], 4_180_000.);
    }
}

#[test]
fn effective_phase_noise_controls_the_search_and_uncertainty_warning() {
    let p = Project::new();
    let mut design = p.call(&["search", "--example"]);
    let zero = json!({"market":0,"sector":0,"company":0});
    for phase in design["plan"]["scenario"]["phases"].as_array_mut().unwrap() {
        phase["noise"] = zero.clone();
    }
    let summary = p.invoke(&["run", "-"], design["plan"].clone(), true);
    assert_eq!(summary["all_noise_zero"], true);
    assert_eq!(
        p.invoke(&["search", "-", "--validate"], design.clone(), false)["error"]["code"],
        "invalid_search"
    );
    design["plan"]["scenario"]["noise"] = zero;
    design["plan"]["scenario"]["phases"][1]["noise"]["sector"] = json!(0.04);
    let summary = p.invoke(&["run", "-"], design["plan"].clone(), true);
    assert_eq!(summary["all_noise_zero"], false);
    assert_eq!(
        p.invoke(&["search", "-", "--validate"], design.clone(), true)["valid"],
        true
    );
    design["plan"]["scenario"]["phases"][1]["noise"]["sector"] = json!(-0.01);
    assert_eq!(
        p.invoke(&["run", "-"], design["plan"].clone(), false)["error"]["field"],
        "scenario.phases[1].noise.sector"
    );
}
