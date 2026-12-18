pub mod common;

use common::cli_in_project as cli;
use serde_json::{Value, json};
use std::{fs, path::Path};

fn run(project: &Path, plan: &Value) -> String {
    fs::write(project.join("input.json"), plan.to_string()).unwrap();
    cli(project, &["run", "input.json"], true)["run_id"]
        .as_str()
        .unwrap()
        .into()
}

#[test]
fn compares_by_seed_and_measures_right_minus_left() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let mut plan = cli(p, &["example", "cap"], true);
    let a = run(p, &plan);
    let b = run(p, &plan);
    let equal = cli(p, &["compare", &a, &b], true);
    for field in [
        "same_plan",
        "same_markets",
        "same_results",
        "same_aggregate",
        "same_pairs",
    ] {
        assert_eq!(equal[field], true, "{field}");
    }
    assert_eq!(equal["primary_delta_difference"]["max_absolute"], 0.0);

    plan["seeds"] = json!([42, 19, 7]);
    plan["comparison"]["variant"]["cap"] = json!(0.3);
    let c = run(p, &plan);
    let diff = cli(p, &["compare", &a, &c], true);
    assert_eq!(
        diff["changed_fields"],
        json!(["comparison.variant.cap", "seeds"])
    );
    assert_eq!(diff["same_seeds"], true);
    assert_eq!(diff["same_markets"], true);
    assert_eq!(diff["same_results"], false);

    let delta = |id: &str, seed| {
        let file = p.join("runs").join(id).join(format!("{seed}/pair.json"));
        let pair: Value = serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
        pair["overall"]["primary_delta"].as_f64().unwrap()
    };
    let differences = [7, 19, 42].map(|s| delta(&c, s) - delta(&a, s));
    let mean = differences.iter().sum::<f64>() / 3.0;
    let max = differences.into_iter().map(f64::abs).fold(0.0, f64::max);
    assert!(max > 0.0);
    let stats = &diff["primary_delta_difference"];
    assert_eq!(stats["max_absolute"], max);
    assert!((stats["mean_right_minus_left"].as_f64().unwrap() - mean).abs() < 1e-15);
}

#[test]
fn incompatible_inputs_and_unverified_evidence() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let mut plan = cli(p, &["example", "carbon"], true);
    let a = run(p, &plan);
    plan["comparison"]["values"][1] = json!(35.0);
    let b = run(p, &plan);
    let diff = cli(p, &["compare", &a, &b], true);
    assert_eq!(diff["same_markets"], false);
    assert_eq!(diff["changed_fields"], json!(["comparison.values"]));
    plan["seeds"] = json!([7, 19, 43]);
    let c = run(p, &plan);
    let seeds = cli(p, &["compare", &b, &c], true);
    assert_eq!(seeds["shared_seed_count"], 2);
    assert_eq!(seeds["matching_pair_count"], 2);
    assert_eq!(seeds["same_results"], false);
    assert_eq!(seeds["primary_delta_difference"], Value::Null);

    plan["primary"] = json!("turnover");
    let d = run(p, &plan);
    let metrics = cli(p, &["compare", &c, &d], true);
    assert_eq!(metrics["same_primary"], false);
    assert_eq!(metrics["same_results"], false);
    assert_eq!(metrics["primary_delta_difference"], Value::Null);

    fs::write(p.join("runs").join(&d).join("43/events.jsonl"), "changed").unwrap();
    for ids in [[&c, &d], [&d, &c]] {
        let error = cli(p, &["compare", ids[0], ids[1]], false);
        assert_eq!(error["error"]["code"], "evidence_mismatch");
    }
}

#[test]
fn identical_zero_effects_still_require_the_same_measure_and_seeds() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let mut plan = cli(p, &["example", "cap"], true);
    plan["comparison"]["variant"]["cap"] = json!(1.0);
    plan["primary"] = json!("turnover");
    let a = run(p, &plan);
    plan["primary"] = json!("fees");
    let b = run(p, &plan);
    plan["seeds"] = json!([8, 20, 43]);
    let c = run(p, &plan);
    for ids in [[&a, &b], [&b, &c]] {
        let report = cli(p, &["compare", ids[0], ids[1]], true);
        assert_eq!(
            report["left"]["variant_minus_control"],
            report["right"]["variant_minus_control"]
        );
        // A pair file records all measures, and the selected delta can be zero
        // in both. Byte equality alone cannot identify the chosen measure.
        if ids[0] == &a {
            assert_eq!(report["same_primary"], false);
            assert_eq!(report["matching_pair_count"], 3);
            assert_eq!(report["same_pairs"], true);
        }
        assert_eq!(report["same_aggregate"], false);
        assert_eq!(report["same_results"], false);
        assert!(report["primary_delta_difference"].is_null());
    }
}

#[test]
fn a_stored_zero_can_hide_a_difference_between_fee_regimes() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let mut plan = cli(p, &["example", "cap"], true);
    plan["seeds"] = json!([7]);
    plan["primary"] = json!("net_return");
    plan["scenario"]["phases"] =
        json!([{"name":"rally","months":1,"monthly_growth":1e16,"carbon_price":0}]);
    let mut at = |bps| {
        plan["control"]["cost_bps"] = json!(bps);
        plan["comparison"]["variant"]["cost_bps"] = json!(bps);
        run(p, &plan)
    };
    let free = at(0.);
    let tiny = at(1e-10);
    let comparison = cli(p, &["compare", &free, &tiny], true);
    assert_eq!(comparison["same_markets"], true);
    assert_eq!(comparison["same_portfolios"], false);
    assert_eq!(comparison["primary_delta_difference"]["max_absolute"], 0.);
    assert!(
        comparison["precision_warning"]
            .as_str()
            .unwrap()
            .contains("7")
    );
    // The transient diagnostic must not change the archived record.
    let repeated = cli(p, &["reproduce", &free], true);
    assert_eq!(repeated["reproduction"]["same_results"], true);
    assert!(repeated["precision_warning"].is_string());
    assert!(repeated["reproduction"].get("precision_warning").is_none());
    let id = repeated["run_id"].as_str().unwrap();
    assert_eq!(cli(p, &["verify", "--run", id], true)["verified"], true);
    let large = at(100.);
    let resolved = cli(p, &["compare", &free, &large], true);
    assert!(resolved.get("precision_warning").is_none());
    assert!(
        resolved["primary_delta_difference"]["max_absolute"]
            .as_f64()
            .unwrap()
            > 0.
    );
}
