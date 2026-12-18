mod common;

use common::{cli, cli_in_project};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

fn start(project: &Path, plan: &Value) -> String {
    fs::write(project.join("plan.json"), plan.to_string()).unwrap();
    cli_in_project(project, &["run", "plan.json"], true)["run_id"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn known(project: &Path) -> Value {
    let mut plan = cli(project, &["example", "sector"], true);
    let firms = &plan["scenario"]["companies"];
    let two = json!([firms[0], firms[2]]);
    plan["scenario"]["companies"] = two;
    plan["scenario"]["phases"] = json!([
        {"name":"kiln doubles","months":1,"monthly_growth":0,"sector_growth":{"materials":1},"carbon_price":0},
        {"name":"loom doubles","months":1,"monthly_growth":0,"sector_growth":{"apparel":1},"carbon_price":0}
    ]);
    plan["comparison"]["variant"]["cap"] = json!(0.5);
    plan["seeds"] = json!([13, 5]);
    plan["question"] = json!("How does a cap affect net returns when the firms double in turn?");
    plan["hypothesis"] = json!("The cap increases net returns.");
    plan
}

fn near(value: &Value, expected: f64) {
    let x = value.as_f64().unwrap();
    assert!((x - expected).abs() < 1e-12, "{x} vs {expected}");
}

#[test]
fn two_stocks_double_in_turn_then_the_last_reset_costs_money() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let mut plan = known(p);
    let free = start(p, &plan);
    plan["seeds"] = json!([5, 13]);
    plan["control"]["cost_bps"] = json!(100.);
    plan["comparison"]["variant"]["cost_bps"] = json!(100.);
    let paid = start(p, &plan);
    let result = cli(
        p,
        &["attribution", "--run", &free, "--against", &paid],
        true,
    );
    let row = &result["overall"]["seeds"][0];
    assert_eq!(row["seed"], 13);
    assert_eq!(result["overall"]["summary"]["count"], 2);
    near(&row["first"]["control"]["net_return"], 1.);
    near(&row["first"]["variant"]["net_return"], 1.25);
    near(&row["first"]["effect"]["contributions"]["kiln"], -0.3);
    near(&row["first"]["effect"]["contributions"]["loom"], 0.55);
    let capped = &row["second"]["variant"];
    for id in ["kiln", "loom"] {
        near(&capped["opening_weights"][id], 0.5);
        near(&capped["absolute_trades"][id], 1. / 3.);
    }
    near(&capped["turnover"], 1. / 3.);
    near(&capped["last_close_fee"], 0.00374375);
    near(&capped["fees"], 0.00624375);
    near(&capped["net_return"], 1.24250625);
    near(&row["change"]["contributions"]["loom"], -0.00125);
    near(&row["change"]["cost_return"], -0.00624375);
    near(&row["change"]["net_return"], -0.00749375);
    near(&result["overall"]["summary"]["mean"], -0.00749375);
    let phase = &result["phases"][1];
    assert_eq!(phase["start"], 1);
    assert_eq!(phase["end"], 2);
    let second = &phase["seeds"][0]["second"]["variant"];
    near(&second["opening_nav"], 1.4975);
    near(&second["cost_return"], -0.0025);
    near(&second["contributions"]["loom"], 0.5);
    near(&phase["summary"]["mean"], -0.0025);
}

#[test]
fn scenario_uses_the_second_market_and_compares_both_digests() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let mut plan = cli(p, &["example", "carbon"], true);
    plan["seeds"] = json!([7]);
    let a = start(p, &plan);
    let result = cli(p, &["attribution", "--run", &a], true);
    assert_eq!(result["regenerated"], true);
    assert_eq!(result["replayed"], true);
    // Fixed shares. Fifty per tonne removes 675,000 of terminal equity from a 42m basket.
    near(
        &result["overall"]["summary"]["mean"],
        -675_000. / 42_000_000.,
    );
    near(&result["phases"][0]["summary"]["mean"], 0.);
    plan["comparison"]["values"][2] = json!(51.);
    let b = start(p, &plan);
    let failure = cli(p, &["attribution", "--run", &a, "--against", &b], false);
    assert_eq!(failure["error"]["code"], "different_markets");
    assert_eq!(failure["error"]["field"], "7/variant_market.json");
}

#[test]
fn incompatible_units_seeds_and_equal_length_calendars_are_rejected() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let mut plan = known(p);
    plan["scenario"]["phases"][0]["months"] = json!(2);
    let first = start(p, &plan);
    let reject = |changed: &Value, field: &str| {
        let other = start(p, changed);
        let failure = cli(
            p,
            &["attribution", "--run", &first, "--against", &other],
            false,
        );
        assert_eq!(failure["error"]["code"], "incompatible_studies");
        assert_eq!(failure["error"]["field"], field);
    };
    let mut changed = plan.clone();
    changed["primary"] = json!("fees");
    reject(&changed, "primary");
    let mut changed = plan.clone();
    changed["seeds"] = json!([5, 11]);
    reject(&changed, "seeds");
    plan["scenario"]["phases"][0]["months"] = json!(1);
    plan["scenario"]["phases"][1]["months"] = json!(2);
    reject(&plan, "scenario.phases");
}

#[test]
fn changed_pair_fails_replay_even_after_rehashing() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let id = start(p, &known(p));
    let dir = p.join("runs").join(&id);
    let file = "5/pair.json";
    let read =
        |name: &str| serde_json::from_slice::<Value>(&fs::read(dir.join(name)).unwrap()).unwrap();
    let mut pair = read(file);
    pair["phases"][1]["start"] = json!(0);
    let bytes = serde_json::to_vec(&pair).unwrap();
    fs::write(dir.join(file), &bytes).unwrap();
    let mut manifest = read("manifest.json");
    manifest["sha256"][file] = json!(format!("{:x}", Sha256::digest(&bytes)));
    fs::write(dir.join("manifest.json"), manifest.to_string()).unwrap();
    cli(p, &["verify", "--run", &id], true);
    let failure = cli(p, &["attribution", "--run", &id], false);
    assert_eq!(failure["error"]["code"], "evidence_mismatch");
}

#[test]
fn an_unresolved_tie_in_a_secondary_return_is_not_reported_as_zero() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let mut plan = known(p);
    plan["primary"] = json!("mean_hhi");
    plan["scenario"]["phases"] = json!([
        {"name":"huge","months":1,"monthly_growth":1e15,"carbon_price":0}
    ]);
    let id = start(p, &plan);
    let failure = cli(p, &["attribution", "--run", &id], false);
    assert_eq!(failure["error"]["code"], "analysis_precision");
}

#[test]
fn different_noisy_fee_effects_follow_the_seed_when_order_is_reversed() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let mut plan = known(p);
    plan["scenario"]["phases"]
        .as_array_mut()
        .unwrap()
        .truncate(1);
    plan["scenario"]["noise"]["company"] = json!(0.1);
    let free = start(p, &plan);
    plan["seeds"] = json!([5, 13]);
    plan["control"]["cost_bps"] = json!(100.);
    plan["comparison"]["variant"]["cost_bps"] = json!(100.);
    let paid = start(p, &plan);
    let result = cli(
        p,
        &["attribution", "--run", &free, "--against", &paid],
        true,
    );
    let rows = result["overall"]["seeds"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    let mut expected_changes = Vec::new();
    for seed in [13, 5] {
        let row = rows.iter().find(|row| row["seed"] == seed).unwrap();
        let file = p
            .join("runs")
            .join(&free)
            .join(format!("{seed}/market.json"));
        let market: Value = serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
        let relative = |i: usize| {
            let price = |m: usize| market["frames"][m]["stocks"][i]["price"].as_f64().unwrap();
            price(1) / price(0)
        };
        // Restoring two equal holdings trades half the difference in their
        // ending values. The fixed-share control already has market weights.
        let gap = relative(0) - relative(1);
        let free_effect = -0.3 * gap;
        let change = -0.01 * gap.abs() / 4.;
        near(&row["first"]["effect"]["net_return"], free_effect);
        near(&row["second"]["effect"]["net_return"], free_effect + change);
        near(&row["change"]["net_return"], change);
        expected_changes.push(change);
    }
    assert!((expected_changes[0] - expected_changes[1]).abs() > 1e-12);
}
