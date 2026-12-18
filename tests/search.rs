pub mod common;

use common::cli_in_project as cli;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::Path};
use tempfile::tempdir;

fn read(path: impl AsRef<Path>) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn declare(project: &Path, design: &Value) {
    fs::write(project.join("design.json"), design.to_string()).unwrap();
}

#[test]
fn search_freezes_exactly_the_winning_plan_and_replays_every_candidate() {
    let tmp = tempdir().unwrap();
    let p = tmp.path();
    let mut design = cli(p, &["search", "--example"], true);
    // One holding period uses opening values 24, 6, 6, 6 million. After capping,
    // split the remainder equally among the three smaller firms.
    let phases = &mut design["plan"]["scenario"]["phases"];
    phases.as_array_mut().unwrap().truncate(1);
    phases[0]["months"] = json!(1);
    for (direction, winner) in [("lower", 1), ("higher", 0)] {
        design["prefer"] = json!(direction);
        declare(p, &design);
        let search_response = cli(p, &["search", "design.json"], true);
        let id = search_response["search_id"].as_str().unwrap();
        let dir = p.join("searches").join(id);
        assert_eq!(cli(p, &["history"], true)["searches"][0]["search_id"], id);
        assert_eq!(
            cli(p, &["status"], true)["latest_search"]["result_saved"],
            true
        );
        assert_eq!(search_response["project"], dir.to_str().unwrap());
        assert_eq!(read(dir.join("design.json")), design);
        let result = read(dir.join("result.json"));
        assert_eq!(result, search_response["result"]);
        assert_eq!(result["selected_index"], winner);
        let runs = dir.join("runs");
        assert_eq!(fs::read_dir(&runs).unwrap().count(), 3);
        let read_plan =
            |row: &Value| read(runs.join(row["run_id"].as_str().unwrap()).join("plan.json"));
        for (i, cap) in [0.4, 0.3].into_iter().enumerate() {
            let row = &result["discovery"][i];
            let mut expected = design["plan"].clone();
            expected["comparison"]["variant"]["cap"] = json!(cap);
            assert_eq!(read_plan(row), expected);
            let expected_hhi_difference = cap * cap + (1. - cap) * (1. - cap) / 3. - 19. / 49.;
            assert!(
                (row["variant_minus_control"]["mean"].as_f64().unwrap() - expected_hhi_difference)
                    .abs()
                    < 1e-14
            );
        }
        let frozen_selection = read(dir.join("selection.json"));
        // Historical search files use compact, recursively sorted JSON, even
        // for embedded plans and distributions with their own declaration order.
        for (file, record) in [
            ("selection.json", &frozen_selection),
            ("result.json", &result),
        ] {
            assert_eq!(
                fs::read(dir.join(file)).unwrap(),
                serde_json::to_vec(record).unwrap()
            );
        }
        let holdout_plan = read_plan(&result["holdout"]);
        assert_eq!(frozen_selection["holdout_plan"], holdout_plan);
        let mut expected_holdout_plan = read_plan(&result["discovery"][winner]);
        let mut used_seeds: BTreeSet<u64> =
            serde_json::from_value(expected_holdout_plan["seeds"].clone()).unwrap();
        let holdout_seeds = holdout_plan["seeds"].as_array().unwrap();
        assert_eq!(
            holdout_seeds.len(),
            design["holdout_count"].as_u64().unwrap() as usize
        );
        for seed in holdout_seeds {
            let seed = seed.as_u64().unwrap();
            assert!(seed < 1 << 53 && used_seeds.insert(seed));
        }
        expected_holdout_plan["seeds"] = holdout_plan["seeds"].clone();
        assert_eq!(holdout_plan, expected_holdout_plan);
        let verified = cli(p, &["search", "--verify", id], true);
        assert_eq!(verified["verified"], true);
        assert_eq!(verified["selected_index"], winner);
        assert_eq!(verified["replayed_runs"], 3);

        // One holding month always uses the opening weights. A negative zero
        // has the same numeric value as the saved dispersion, but different bytes.
        let mut edited = result;
        let sd = &mut edited["holdout"]["variant_minus_control"]["sample_sd"];
        assert_eq!(sd.to_string(), "0.0");
        *sd = json!(-0.0);
        fs::write(dir.join("result.json"), edited.to_string()).unwrap();
        let error = &cli(p, &["search", "--verify", id], false)["error"];
        assert_eq!(error["field"], "holdout.plan or summary");
    }
}

#[test]
fn invalid_searches_never_start_discovery() {
    let tmp = tempdir().unwrap();
    let p = tmp.path();
    let design = cli(p, &["search", "--example"], true);
    let schema = cli(p, &["schema", "--search"], true);
    assert_eq!(schema["properties"]["holdout_count"]["maximum"], 10000);
    declare(p, &design);
    let check = cli(p, &["search", "design.json", "--validate"], true);
    assert_eq!(check["resolved"], design);
    assert_eq!(check["candidates"], 2);
    for (pointer, value, field) in [
        ("/holdout_count", json!(0), "holdout_count"),
        ("/holdout_count", json!(10001), "holdout_count"),
        ("/additional_variants", json!([]), "additional_variants"),
        (
            "/additional_variants/0",
            design["plan"]["comparison"]["variant"].clone(),
            "additional_variants[0]",
        ),
        (
            "/additional_variants/0/cost_bps",
            json!(20),
            "additional_variants[0]",
        ),
        (
            "/plan",
            cli(p, &["example", "carbon"], true),
            "plan.comparison",
        ),
        ("/plan/seeds", json!([7, 7]), "plan.seeds"),
        (
            "/plan/scenario/noise",
            json!({"market":0,"sector":0,"company":0}),
            "plan.scenario.noise",
        ),
    ] {
        let mut bad = design.clone();
        *bad.pointer_mut(pointer).unwrap() = value;
        declare(p, &bad);
        let failure = cli(p, &["search", "design.json"], false);
        assert_eq!(failure["error"]["field"], field, "{failure}");
    }
    assert!(!p.join("searches").exists());
}

fn search_with_one_holdout(project: &Path) -> (Value, Value) {
    let mut design = cli(project, &["search", "--example"], true);
    design["holdout_count"] = json!(1);
    declare(project, &design);
    let response = cli(project, &["search", "design.json"], true);
    (design, response)
}

fn verification_target(search_response: &Value) -> (&Path, [&str; 3]) {
    let dir = Path::new(search_response["project"].as_str().unwrap());
    let verify = [
        "search",
        "--verify",
        search_response["search_id"].as_str().unwrap(),
    ];
    (dir, verify)
}

#[test]
fn rehashing_selection_cannot_change_the_winner_or_hide_a_damaged_loser() {
    let tmp = tempdir().unwrap();
    let p = tmp.path();
    let (design, search_response) = search_with_one_holdout(p);
    let id = search_response["search_id"].as_str().unwrap();
    let verify = ["search", "--verify", id];
    let dir = p.join("searches").join(id);
    let frozen_selection = read(dir.join("selection.json"));
    let result = &search_response["result"];
    assert_eq!(result["selected_index"], 1);
    // Supply real, replayable replacement runs. The hashes and summaries agree,
    // so only reconstructing the selection from the design can catch the swap.
    for (winner, seed) in [
        (0, frozen_selection["holdout_plan"]["seeds"][0].clone()),
        (1, design["plan"]["seeds"][0].clone()),
        (1, json!((1u64 << 53) + 1)),
    ] {
        let mut forged = frozen_selection.clone();
        forged["selected_index"] = json!(winner);
        if winner == 0 {
            forged["holdout_plan"]["comparison"] = design["plan"]["comparison"].clone();
        }
        forged["holdout_plan"]["seeds"] = json!([seed]);
        fs::write(dir.join("swap.json"), forged["holdout_plan"].to_string()).unwrap();
        let replacement = cli(&dir, &["run", "swap.json"], true);
        let bytes = serde_json::to_vec(&forged).unwrap();
        let mut report = result.clone();
        for (key, value) in report["holdout"].as_object_mut().unwrap() {
            *value = match key.as_str() {
                "manifest_sha256" => {
                    let manifest = dir
                        .join("runs")
                        .join(replacement["run_id"].as_str().unwrap())
                        .join("manifest.json");
                    json!(format!("{:x}", Sha256::digest(fs::read(manifest).unwrap())))
                }
                "variant_mean" => {
                    let pair = dir
                        .join("runs")
                        .join(replacement["run_id"].as_str().unwrap())
                        .join(seed.to_string())
                        .join("pair.json");
                    read(pair)["overall"]["variant"]["mean_hhi"].clone()
                }
                _ => replacement[key].clone(),
            };
        }
        report["selected_index"] = json!(winner);
        report["selection_sha256"] = json!(format!("{:x}", Sha256::digest(&bytes)));
        fs::write(dir.join("selection.json"), bytes).unwrap();
        fs::write(dir.join("result.json"), report.to_string()).unwrap();
        assert_eq!(cli(p, &verify, false)["error"]["field"], "selection.json");
    }

    fs::write(dir.join("selection.json"), frozen_selection.to_string()).unwrap();
    fs::write(dir.join("result.json"), result.to_string()).unwrap();
    let loser = result["discovery"][0]["run_id"].as_str().unwrap();
    fs::write(dir.join("runs").join(loser).join("summary.json"), "{}").unwrap();
    assert_eq!(
        cli(p, &verify, false)["error"]["field"],
        "candidate[0].summary.json"
    );
}

#[test]
fn failed_candidate_preserves_prior_evidence_without_a_selection() {
    let tmp = tempdir().unwrap();
    let p = tmp.path();
    let mut design = cli(p, &["search", "--example"], true);
    design["plan"] = cli(p, &["example", "custom"], true);
    let mut bad = design["plan"]["control"].clone();
    bad["weighting"] = json!({"score":{"div":["earnings","carbon_cost"]}});
    design["additional_variants"] = json!([bad]);
    declare(p, &design);
    assert_eq!(
        cli(p, &["search", "design.json", "--validate"], true)["valid"],
        true
    );
    let failed = cli(p, &["search", "design.json"], false);
    assert!(
        failed["error"]["field"]
            .as_str()
            .unwrap()
            .contains("candidate[1]")
    );
    let entry = fs::read_dir(p.join("searches"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    let dir = entry.path();
    assert_eq!(
        cli(p, &["history"], true)["searches"][0]["result_saved"],
        false
    );
    assert_eq!(read(dir.join("design.json")), design);
    assert!(!dir.join("selection.json").exists());
    assert!(!dir.join("result.json").exists());
    let history = cli(&dir, &["history"], true);
    let attempts = history["attempts"].as_array().unwrap();
    assert_eq!(attempts.len(), 2);
    assert_eq!(attempts[0]["status"], "failed");
    assert_eq!(attempts[1]["status"], "completed");
    let id = attempts[1]["run_id"].as_str().unwrap();
    assert_eq!(cli(&dir, &["replay", "--run", id], true)["replayed"], true);
    cli(
        p,
        &["search", "--verify", entry.file_name().to_str().unwrap()],
        false,
    );
}

#[test]
fn a_large_shared_control_cannot_hide_the_winning_return() {
    let tmp = tempdir().unwrap();
    let p = tmp.path();
    let mut design = cli(p, &["search", "--example"], true);
    design["prefer"] = json!("higher");
    let plan = &mut design["plan"];
    plan["question"] = json!("Which single stock rule earns more?");
    plan["hypothesis"] = json!("The inverse price rule earns more.");
    plan["seeds"] = json!([46]);
    plan["primary"] = json!("net_return");
    plan["scenario"]["phases"] =
        json!([{"name":"stress","months":1,"monthly_growth":0,"carbon_price":0}]);
    plan["scenario"]["noise"] = json!({"market":0,"sector":0,"company":30});
    let rule = |weighting: Value| json!({"weighting":weighting,"rebalance_months":2,"cost_bps":0,"top_k":1});
    plan["control"] = rule(json!("market"));
    plan["comparison"] = json!({"kind":"rule","field":"weighting","variant":rule(json!("equal"))});
    design["additional_variants"] =
        json!([rule(json!({"score":{"div":[{"constant":1},"price"]}}))]);
    design["holdout_count"] = json!(1);
    declare(p, &design);
    let search_response = cli(p, &["search", "design.json"], true);
    let discovery_rows = &search_response["result"]["discovery"];
    assert_eq!(
        discovery_rows[0]["variant_minus_control"]["mean"],
        discovery_rows[1]["variant_minus_control"]["mean"]
    );
    assert_eq!(discovery_rows[0]["variant_mean"], -0.99);
    assert!(
        (discovery_rows[1]["variant_mean"].as_f64().unwrap() - 6.494169743983969).abs() < 1e-12
    );
    assert_eq!(search_response["result"]["selected_index"], 1);
    cli(
        p,
        &[
            "search",
            "--verify",
            search_response["search_id"].as_str().unwrap(),
        ],
        true,
    );
}

#[test]
fn rehashing_cannot_disguise_a_different_selection_record() {
    let tmp = tempdir().unwrap();
    let p = tmp.path();
    let (_, search_response) = search_with_one_holdout(p);
    let (dir, verify) = verification_target(&search_response);
    let frozen_selection = read(dir.join("selection.json"));
    assert_eq!(frozen_selection["holdout_plan"]["primary"], "mean_hhi");
    assert_eq!(
        frozen_selection["holdout_plan"]["comparison"]["variant"]["cap"],
        0.3
    );
    cli(p, &verify, true);

    // Each edit keeps the runs intact and gives the report a matching hash.
    // A conflicting goal or a strategy with missing named fields still matters
    // to a reader even if Rust can recover the same trade instructions.
    let mut conflicting = frozen_selection.clone();
    conflicting["primary"] = json!("net_return");
    let mut positional = frozen_selection.clone();
    positional["holdout_plan"]["comparison"]["variant"] = json!(["market", null, 0.3, 1, 0, 10.0]);
    let mut abbreviated = frozen_selection.clone();
    abbreviated["holdout_plan"]["comparison"]["variant"] = json!({"cap":0.3});
    for selection in [conflicting, positional, abbreviated] {
        let bytes = serde_json::to_vec(&selection).unwrap();
        let mut result = search_response["result"].clone();
        result["selection_sha256"] = json!(format!("{:x}", Sha256::digest(&bytes)));
        fs::write(dir.join("selection.json"), bytes).unwrap();
        fs::write(dir.join("result.json"), result.to_string()).unwrap();
        let error = &cli(p, &verify, false)["error"];
        assert_eq!(error["code"], "evidence_mismatch");
        assert_eq!(error["field"], "selection.json");
    }
}

#[test]
fn a_matching_digest_cannot_hide_an_invalid_manifest() {
    let tmp = tempdir().unwrap();
    let p = tmp.path();
    let (_, search_response) = search_with_one_holdout(p);
    let (dir, verify) = verification_target(&search_response);
    let id = search_response["result"]["holdout"]["run_id"]
        .as_str()
        .unwrap();
    let file = dir.join("runs").join(id).join("manifest.json");
    let original = fs::read_to_string(&file).unwrap();
    let manifest = read(&file);
    let build = &manifest["build"];
    let positional_build = json!([build["source_sha256"], build["revision"], build["target"]]);
    let mut changed = manifest.clone();
    changed["build"] = positional_build;
    let positional = json!([
        id,
        manifest["engine"],
        manifest["generator"],
        build,
        manifest["sha256"]
    ]);
    // Keep the correct plan hash last. An ordinary map would drop the first one.
    let duplicate = original.replacen(
        r#""plan.json":"#,
        &format!(r#""plan.json":"{}","plan.json":"#, "0".repeat(64)),
        1,
    );
    let single = ["verify", "--run", id];
    cli(dir, &single, true);
    let edit_build = |key: &str, value: &str| {
        let mut edited = manifest.clone();
        edited["build"][key] = json!(value);
        edited.to_string()
    };
    for edited in [
        duplicate.replacen("plan.json", r"plan\u002ejson", 1),
        duplicate,
        positional.to_string(),
        changed.to_string(),
        edit_build("source_sha256", "bad"),
        edit_build("source_sha256", &"g".repeat(64)),
        edit_build("target", " "),
    ] {
        let mut report = search_response["result"].clone();
        report["holdout"]["manifest_sha256"] =
            json!(format!("{:x}", Sha256::digest(edited.as_bytes())));
        fs::write(&file, edited).unwrap();
        fs::write(dir.join("result.json"), report.to_string()).unwrap();
        let error = &cli(p, &verify, false)["error"];
        assert_eq!(error["field"], "holdout.manifest.json");
        assert_eq!(cli(dir, &single, false)["error"]["field"], "manifest.json");
    }
    fs::write(file, original).unwrap();
    fs::write(
        dir.join("result.json"),
        search_response["result"].to_string(),
    )
    .unwrap();
    cli(p, &verify, true);
}

#[test]
fn reject_ambiguous_selections_and_damaged_manifest_metadata() {
    let tmp = tempdir().unwrap();
    let p = tmp.path();
    let design = cli(p, &["search", "--example"], true);
    declare(p, &design);
    let search_response = cli(p, &["search", "design.json"], true);
    let (dir, args) = verification_target(&search_response);
    for file in ["selection.json", "result.json"] {
        let path = dir.join(file);
        let original = fs::read_to_string(&path).unwrap();
        let mut missing = read(&path);
        missing["discovery"][0]
            .as_object_mut()
            .unwrap()
            .remove("precision");
        let mut extra = read(&path);
        extra["discovery"][0]["variant_minus_control"]["extra"] = json!(0);
        for edited in [
            original.replacen('{', "{\"selected_index\":999,", 1),
            format!("{original}\n"),
            missing.to_string(),
            extra.to_string(),
        ] {
            fs::write(&path, edited).unwrap();
            assert_eq!(cli(p, &args, false)["error"]["field"], file);
        }
        fs::write(&path, &original).unwrap();
    }
    let id = search_response["result"]["discovery"][0]["run_id"]
        .as_str()
        .unwrap();
    let file = dir.join("runs").join(id).join("manifest.json");
    let mut manifest = read(&file);
    // The digest is well formed, but no longer matches the selection's manifest hash.
    manifest["build"]["source_sha256"] = json!("0".repeat(64));
    fs::write(file, manifest.to_string()).unwrap();
    assert_eq!(cli(p, &args, false)["error"]["code"], "evidence_mismatch");
}

#[test]
fn fee_sign_on_zero_cannot_create_another_candidate() {
    let tmp = tempdir().unwrap();
    let p = tmp.path();
    let mut design = cli(p, &["search", "--example"], true);
    design["plan"]["comparison"] =
        json!({"kind":"rule","field":"cost_bps","variant":{"cost_bps":0.}});
    design["additional_variants"] = json!([{"cost_bps":-0.0}]);
    declare(p, &design);
    assert_eq!(
        cli(p, &["search", "design.json", "--validate"], false)["error"]["message"],
        "Duplicate candidate"
    );
}

#[test]
fn a_fee_search_cannot_choose_a_winner_below_numeric_resolution() {
    let tmp = tempdir().unwrap();
    let p = tmp.path();
    let mut design = cli(p, &["search", "--example"], true);
    let plan = &mut design["plan"];
    plan["seeds"] = json!([7]);
    plan["primary"] = json!("fees");
    plan["scenario"]["phases"] =
        json!([{"name":"rally","months":1,"monthly_growth":1e20,"carbon_price":0}]);
    plan["control"] = json!({"weighting":"equal","cost_bps":0.});
    plan["comparison"] = json!({"kind":"rule","field":"cost_bps","variant":{"weighting":"equal","cost_bps":102.0_f64.next_up()}});
    design["holdout_count"] = json!(1);
    design["prefer"] = json!("lower");
    design["additional_variants"] = json!([{"weighting":"equal","cost_bps":102.}]);
    declare(p, &design);
    let error = cli(p, &["search", "design.json"], false);
    assert_eq!(error["error"]["code"], "analysis_precision");
    assert!(
        error["error"]["field"]
            .as_str()
            .unwrap()
            .ends_with(".discovery")
    );
    // The same extreme scale still permits well-separated fees.
    design["additional_variants"][0]["cost_bps"] = json!(101.);
    declare(p, &design);
    let resolved = cli(p, &["search", "design.json"], true);
    assert_eq!(resolved["result"]["selected_index"], 1);
}
