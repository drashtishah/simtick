pub mod common;

use common::cli;
use serde_json::{Value, json};
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

const CALIBRATED: &[&str] = &["example", "cap", "--mode", "calibrated", "--economy", "USA"];
const GENERATE: &[&str] = &["generate", "-", "--seed", "7", "--full"];

fn with_input(project: &Path, args: &[&str], data: &Value, success: bool) -> Value {
    let mut child = Command::new(env!("CARGO_BIN_EXE_simtick"))
        .arg("--project")
        .arg(project)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    write!(child.stdin.take().unwrap(), "{data}").unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.success(), success, "{args:?} {out:?}");
    serde_json::from_slice(if success { &out.stdout } else { &out.stderr }).unwrap()
}

fn close(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-13, "{actual} vs {expected}");
}

#[test]
fn fictional_preserves_the_original_cap_plan() {
    let work = tempfile::tempdir().unwrap();
    let p = work.path();
    let original = cli(p, &["example", "cap"], true);
    assert!(original["scenario"].get("generation").is_none());
    let explicit = cli(p, &["example", "cap", "--mode", "fictional"], true);
    assert_eq!(explicit, original);
}

#[test]
fn calibrated_plan_matches_usa_and_reproduces() {
    let work = tempfile::tempdir().unwrap();
    let p = work.path();
    let plan = cli(p, CALIBRATED, true);
    let scenario = &plan["scenario"];
    let generation = &scenario["generation"];
    assert_eq!(generation["mode"], "calibrated");
    let profile = &generation["profile"];
    assert_eq!(profile["code"], "USA");
    assert_eq!(profile["vintage"], "2026-12-16");
    assert_eq!(profile["first_year"], 2015);
    assert_eq!(profile["annual_pct"].as_array().unwrap().len(), 10);
    assert_eq!(profile["annual_pct"][5], -2.081376);

    // WDI USA 2015–24. Take the 120th root of the product of annual
    // factors, and the sample SD of their logs divided by sqrt(12).
    for phase in scenario["phases"].as_array().unwrap() {
        close(
            phase["monthly_growth"].as_f64().unwrap(),
            0.0020533669501116,
        );
    }
    let sigma = scenario["noise"]["market"].as_f64().unwrap();
    close(sigma, 0.0056332487407064);

    let run = with_input(p, &["run", "-"], &plan, true);
    assert_eq!(run["generation"]["mode"], "calibrated");
    let id = run["run_id"].as_str().unwrap();
    let verified = cli(p, &["verify", "--run", id, "--regenerate"], true);
    assert_eq!(verified["regenerated_markets"], 3);
    assert_eq!(cli(p, &["replay", "--run", id], true)["replayed"], true);
    let copy = cli(p, &["reproduce", id], true);
    assert_ne!(copy["run_id"], id);
    for field in ["same_plan", "same_markets", "same_results"] {
        assert_eq!(copy["reproduction"][field], true);
    }
}

#[test]
fn stress_applies_one_loss_over_the_target_phase() {
    let work = tempfile::tempdir().unwrap();
    let p = work.path();
    let control = cli(p, CALIBRATED, true);
    let args = [
        "example",
        "cap",
        "--mode",
        "stress",
        "--economy",
        "USA",
        "--loss-pct",
        "25",
        "--phase",
        "2",
    ];
    let stress = cli(p, &args, true);
    let generation = &stress["scenario"]["generation"];
    assert_eq!(generation["mode"], "stress");
    assert_eq!(generation["phase"], 2);
    assert_eq!(generation["loss_pct"].as_f64(), Some(25.0));
    let baseline = &control["scenario"];
    assert_eq!(generation["profile"], baseline["generation"]["profile"]);

    let base = with_input(p, GENERATE, baseline, true);
    let hit = with_input(p, GENERATE, &stress["scenario"], true);
    for month in 0..=12 {
        let a = &base["frames"][month];
        let b = &hit["frames"][month];
        assert_eq!(a["market_shock"], b["market_shock"]);
        let expected = match month {
            0..=6 => 1.0,
            7 => 0.75_f64.sqrt(),
            _ => 0.75,
        };
        for i in 0..4 {
            let left = &a["stocks"][i];
            let right = &b["stocks"][i];
            for key in ["id", "sector_shock", "company_shock"] {
                assert_eq!(left[key], right[key]);
            }
            let ratio = right["revenue"].as_f64().unwrap() / left["revenue"].as_f64().unwrap();
            close(ratio, expected);
        }
    }
}

#[test]
fn reject_conflicting_or_unusable_mode_options() {
    let work = tempfile::tempdir().unwrap();
    for options in [
        "--mode calibrated",
        "--mode calibrated --economy PRK",
        "--mode calibrated --economy ZZZ",
        "--mode fictional --economy USA",
        "--mode fictional --mode calibrated --economy USA",
        "--mode calibrated --economy USA --loss-pct 25",
        "--mode stress --economy USA --loss-pct 0 --phase 2",
        "--mode stress --economy USA --loss-pct 100 --phase 2",
        "--mode stress --economy USA --loss-pct 25 --phase 0",
        "--mode stress --economy USA --loss-pct 25 --phase 4",
    ] {
        let mut args = vec!["example", "cap"];
        args.extend(options.split_whitespace());
        assert!(cli(work.path(), &args, false)["error"]["code"].is_string());
    }
}

#[test]
fn reject_tampered_calibration_and_sector_overrides() {
    let work = tempfile::tempdir().unwrap();
    let p = work.path();
    let plan = cli(p, CALIBRATED, true);
    for (path, value) in [
        ("/generation/profile/annual_pct/0", json!(3.5)),
        ("/phases/0/monthly_growth", json!(0.02)),
        ("/noise/market", json!(0.1)),
    ] {
        let mut scenario = plan["scenario"].clone();
        *scenario.pointer_mut(path).unwrap() = value;
        let rejected = with_input(p, GENERATE, &scenario, false);
        assert_eq!(rejected["error"]["code"], "invalid_generation");
    }
    let mut overridden = plan;
    overridden["scenario"]["phases"][1]["sector_growth"] = json!({"materials": 0.01});
    let rejected = with_input(p, &["validate", "-"], &overridden, false);
    assert_eq!(rejected["error"]["code"], "invalid_generation");
}

#[test]
fn direct_generation_matches_the_example_and_preserves_fictional_trends() {
    let work = tempfile::tempdir().unwrap();
    let p = work.path();
    for options in [
        "--mode calibrated --economy WLD",
        "--mode stress --economy BRA",
        "--mode stress",
    ] {
        let mut example = vec!["example", "cap"];
        example.extend(options.split_whitespace());
        let scenario = &cli(p, &example, true)["scenario"];
        let mut flags = vec!["generate", "--seed", "7", "--full"];
        flags.extend(options.split_whitespace());
        let direct = cli(p, &flags, true);
        assert_eq!(direct, with_input(p, GENERATE, scenario, true));
        if options == "--mode stress" {
            let control = cli(p, &["generate", "--seed", "7", "--full"], true);
            for t in [1, 6, 8, 12] {
                let a = direct["frames"][t]["stocks"][0]["revenue"]
                    .as_f64()
                    .unwrap();
                let b = control["frames"][t]["stocks"][0]["revenue"]
                    .as_f64()
                    .unwrap();
                close(a / b, if t < 7 { 1. } else { 0.75 });
            }
        }
    }
}

#[test]
fn reject_unresolvable_losses_and_trend_replacement() {
    let work = tempfile::tempdir().unwrap();
    let p = work.path();
    for loss in ["99.99999999999999", "0.0000000000000016"] {
        let mut scenario = cli(p, &["example", "cap"], true)["scenario"].clone();
        scenario["phases"][0]["months"] = json!(1);
        let args = [
            "generate",
            "-",
            "--seed",
            "7",
            "--mode",
            "stress",
            "--phase",
            "1",
            "--economy",
            "EAS",
            "--loss-pct",
            loss,
        ];
        assert_eq!(
            with_input(p, &args, &scenario, false)["error"]["code"],
            "invalid_generation"
        );
    }
    let mut plan = cli(p, CALIBRATED, true);
    let rate = plan["scenario"]["phases"][0]["monthly_growth"]
        .as_f64()
        .unwrap();
    plan["comparison"] =
        json!({"kind":"scenario","field":"monthly_growth","values":[rate.next_up(),rate,rate]});
    assert_eq!(
        with_input(p, &["validate", "-"], &plan, false)["error"]["field"],
        "comparison.field"
    );
}

#[test]
fn every_complete_series_generates_a_matched_synthetic_market() {
    use simtick::{
        generator::generate,
        scenario::{Generation, Profile, Scenario, economies},
    };
    let base: Scenario = serde_json::from_str(include_str!("../scenarios/carbon.json")).unwrap();
    let mut counts = (0, 0, 0);
    for row in economies() {
        if !row.available {
            assert!(!row.missing_years.is_empty());
            assert!(Profile::load(row.code).is_err());
            counts.2 += 1;
            continue;
        }
        if row.region.is_some() {
            counts.0 += 1;
        } else {
            counts.1 += 1;
        }
        let profile = Box::new(Profile::load(row.code).unwrap());
        assert_eq!(profile.code, row.code);
        let regular = base
            .with_generation(Generation::Calibrated {
                profile: profile.clone(),
            })
            .unwrap();
        let stressed = base.with_stress(Some(profile), 2, 25.).unwrap();
        let a = generate(&regular, 7).unwrap();
        let b = generate(&stressed, 7).unwrap();
        assert_eq!(a.frames[..7], b.frames[..7]);
        close(
            b.frames[8].stocks[0].revenue / a.frames[8].stocks[0].revenue,
            0.75,
        );
        assert_eq!(a.frames[12].market_shock, b.frames[12].market_shock);
    }
    assert_eq!(counts, (199, 48, 19));
}

#[test]
fn an_indian_two_month_loss_is_relative_to_matched_sales() {
    use simtick::{
        generator::generate,
        scenario::{Generation, Profile, Scenario},
    };
    let mut market: Scenario =
        serde_json::from_str(include_str!("../scenarios/carbon.json")).unwrap();
    market.phases.truncate(1);
    market.phases[0].months = 2;
    let india = Box::new(Profile::load("IND").unwrap());
    let control = market
        .with_generation(Generation::Calibrated {
            profile: india.clone(),
        })
        .unwrap();
    let loss = market.with_stress(Some(india), 1, 25.).unwrap();
    let revenue = |s| generate(s, 7).unwrap().frames[2].stocks[0].revenue;
    assert!((revenue(&control) - 10_121_367.04).abs() < 0.005);
    assert!((revenue(&loss) - 7_591_025.28).abs() < 0.005);
    close(revenue(&loss) / revenue(&control), 0.75);
}

#[test]
fn stress_cannot_replace_its_own_fictional_control() {
    use simtick::scenario::{Generation, Scenario};
    let mut base: Scenario =
        serde_json::from_str(include_str!("../scenarios/carbon.json")).unwrap();
    base.phases[0].monthly_growth = 0.;
    let swapped = Generation::Stress {
        profile: None,
        phase: 1,
        loss_pct: 25.,
        baseline_growth: 1.,
    };
    assert!(base.with_generation(swapped).is_err());
}

#[test]
fn a_one_ulp_loss_cannot_be_promised() {
    use simtick::scenario::{Generation, Scenario};
    let mut base: Scenario =
        serde_json::from_str(include_str!("../scenarios/carbon.json")).unwrap();
    base.phases[0].months = 1;
    base.phases[0].monthly_growth = 0.7999999999999999;
    base.generation = Generation::Stress {
        profile: None,
        phase: 1,
        baseline_growth: 0.8,
        loss_pct: 1.1102230246251565e-14,
    };
    assert!(base.validate().is_err());
}

#[test]
fn a_builtin_file_and_stdin_match_the_default_but_custom_names_survive() {
    let work = tempfile::tempdir().unwrap();
    let p = work.path();
    let options = [
        "--seed",
        "7",
        "--mode",
        "calibrated",
        "--economy",
        "USA",
        "--full",
    ];
    let args = |prefix: &[&'static str]| {
        let mut result = prefix.to_vec();
        result.extend(options);
        result
    };
    let expected = cli(p, &args(&["generate"]), true);
    assert_eq!(
        cli(p, &args(&["generate", "scenarios/carbon.json"]), true),
        expected
    );
    let mut scenario: Value =
        serde_json::from_str(include_str!("../scenarios/carbon.json")).unwrap();
    assert_eq!(
        with_input(p, &args(&["generate", "-"]), &scenario, true),
        expected
    );
    scenario["phases"][1]["name"] = json!("policy starts");
    let custom = with_input(p, &args(&["generate", "-"]), &scenario, true);
    assert_eq!(custom["frames"][7]["phase"], "policy starts");
}
