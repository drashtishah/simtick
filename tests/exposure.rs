pub mod common;
use common::{cli, cli_in_project};
use serde_json::json;
use simtick::{exposure::Study, generator::generate, scenario::Scenario};
use std::fs;

fn study() -> Study {
    let work = tempfile::tempdir().unwrap();
    serde_json::from_value(cli(work.path(), &["exposure", "--example"], true)).unwrap()
}

fn close(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-11, "{actual} != {expected}");
}

#[test]
fn log_elasticity_matches_compounded_growth() {
    let s = study();
    let r = s.evaluate().unwrap();
    close(r.log_elasticity, 2.);
    close(r.stability.leave_one_out_min, 2.);
    close(r.stability.leave_one_out_max, 2.);
    assert!(!r.stability.sign_flip);
    close(r.tests[0].prediction_pct.fitted, 21.);
    close(r.tests[1].prediction_pct.fitted, -19.);
    close(r.mae_pp.fitted, 1.5);
    close(r.mae_pp.unit, 8.5);
    close(r.mae_pp.previous, 23.375);
    close(r.train_mean_pct, 3.0625);
    close(r.mae_pp.train_mean, 18.5);
    close(r.worst_error_pp.fitted, 2.);
    close(r.worst_error_pp.previous, 37.);
}

#[test]
fn flat_unit_and_signed_exposures() {
    let mut s = study();
    for beta in [0., 1., -1.] {
        for row in &mut s.observations {
            row.activity_yoy_pct = match beta {
                0. => 0.,
                1. => row.driver_yoy_pct,
                _ => -100. * row.driver_yoy_pct / (100. + row.driver_yoy_pct),
            };
        }
        let r = s.evaluate().unwrap();
        close(r.log_elasticity, beta);
        close(r.mae_pp.fitted, 0.);
    }
    for row in &mut s.observations[..4] {
        row.driver_yoy_pct = 10.;
        row.activity_yoy_pct = 0.;
    }
    s.observations[0].activity_yoy_pct = 10.;
    s.observations[1].activity_yoy_pct = -8.;
    assert!(s.evaluate().unwrap().stability.sign_flip);
}

#[test]
fn only_previous_uses_earlier_test_outcomes() {
    let s = study();
    let mut changed = s.clone();
    changed.observations[4].activity_yoy_pct = -80.;
    let before = s.evaluate().unwrap();
    let after = changed.evaluate().unwrap();
    assert_eq!(before.log_elasticity, after.log_elasticity);
    assert_eq!(before.train_mean_pct, after.train_mean_pct);
    for (old, new) in before.tests.iter().zip(&after.tests) {
        assert_eq!(old.prediction_pct.fitted, new.prediction_pct.fitted);
    }
    close(after.tests[0].prediction_pct.previous, 10.25);
    close(after.tests[1].prediction_pct.previous, -80.);
}

#[test]
fn invalid_panel_or_unrepresentable_fit_fails_closed() {
    let s = study();
    for bad in [
        "2024-Q0", "2024-Q3", "2024-Q4", "2025-Q1", "2025-Q3", "0000-Q1", "💶-Q1", "2025Q1",
    ] {
        let mut changed = s.clone();
        changed.observations[5].quarter = bad.into();
        assert!(changed.evaluate().is_err(), "{bad}");
    }
    for split in ["2024-Q3", "2025-Q2", "2023-Q2"] {
        let mut changed = s.clone();
        changed.train_through = split.into();
        assert!(changed.evaluate().is_err());
    }
    for bad in [-100., -900., f64::NAN, f64::INFINITY] {
        for i in [0, 5] {
            let mut changed = s.clone();
            changed.observations[i].activity_yoy_pct = bad;
            assert!(changed.evaluate().is_err());
            let mut changed = s.clone();
            changed.observations[i].driver_yoy_pct = bad;
            assert!(changed.evaluate().is_err());
        }
    }
    let mut changed = s.clone();
    for row in &mut changed.observations[..4] {
        row.driver_yoy_pct = 0.;
    }
    assert!(changed.evaluate().is_err());
    changed.observations[0].driver_yoy_pct = 1.;
    assert!(changed.evaluate().is_err()); // deleting the only informative quarter
    for row in &mut changed.observations[..4] {
        row.driver_yoy_pct = 0.001;
        row.activity_yoy_pct = 15.;
    }
    for value in [10., -10.] {
        changed.observations[4].driver_yoy_pct = value;
        assert!(changed.evaluate().is_err()); // overflow or round to a complete loss
    }
    let mut changed = s.clone();
    changed.activity = "   ".into();
    assert!(changed.evaluate().is_err());
    changed = s.clone();
    changed.observations = s.observations.iter().cycle().take(401).cloned().collect();
    assert!(changed.evaluate().is_err());
}

#[test]
fn exposure_command_does_not_create_a_run() {
    let work = tempfile::tempdir().unwrap();
    let path = work.path();
    let schema = cli(path, &["exposure", "--schema"], true);
    assert_eq!(schema["additionalProperties"], false);
    let mut example = cli(path, &["exposure", "--example"], true);
    let file = path.join("study.json");
    fs::write(&file, example.to_string()).unwrap();
    let result = cli_in_project(path, &["exposure", "study.json"], true);
    close(result["mae_pp"]["fitted"].as_f64().unwrap(), 1.5);
    example["observations"][1]["typo"] = json!(0);
    fs::write(&file, example.to_string()).unwrap();
    cli_in_project(path, &["exposure", "study.json"], false);
    assert_eq!(fs::read_dir(path).unwrap().count(), 1);
}

#[test]
fn doubling_a_fictional_issuer_exposure_squares_the_growth_factor() {
    let work = tempfile::tempdir().unwrap();
    let mut s = cli(work.path(), &["example", "international"], true)["scenario"].take();
    s["noise"] = json!({"market":0,"sector":0,"company":0});
    s["phases"] = json!([{"name":"isolated","months":1,"monthly_growth":0,"carbon_price":0}]);
    let mut ratio = |beta: f64| {
        for issuer in s["generation"]["world"]["issuers"].as_array_mut().unwrap() {
            issuer["sales_beta"] = json!(beta);
        }
        let scenario: Scenario = serde_json::from_value(s.clone()).unwrap();
        let m = generate(&scenario, 7).unwrap();
        let revenue = |i: usize| {
            m.frames[i]
                .stocks
                .iter()
                .find(|s| s.id == "kiln")
                .unwrap()
                .revenue
        };
        revenue(1) / revenue(0)
    };
    let one = ratio(1.);
    assert!((one - 1.).abs() > 1e-6);
    close(ratio(0.), 1.);
    close(ratio(2.), one * one);
}

#[test]
fn positional_input_and_duplicate_labels_are_rejected() {
    let work = tempfile::tempdir().unwrap();
    let p = work.path();
    let mut example = cli(p, &["exposure", "--example"], true);
    let array = json!(["F", "GDP", "Traffic", "2024-Q4", example["observations"]]);
    let duplicate =
        example
            .to_string()
            .replacen(r#""driver":"#, r#""driver":"other","driver":"#, 1);
    example["observations"][0] = json!(["2024-Q1", 10, 21]);
    for input in [array.to_string(), duplicate, example.to_string()] {
        fs::write(p.join("study.json"), input).unwrap();
        let e = cli_in_project(p, &["exposure", "study.json"], false);
        assert!(e.to_string().contains("invalid_json"));
    }
}

#[test]
fn precision_at_unit_beta_and_near_total_loss() {
    let mut s = study();
    for row in &mut s.observations[..4] {
        row.driver_yoy_pct = 10.;
        row.activity_yoy_pct = 10.;
    }
    s.observations[4].driver_yoy_pct = 14.;
    let r = s.evaluate().unwrap();
    assert_eq!(r.mae_pp.fitted, r.mae_pp.unit);
    for row in &mut s.observations[..4] {
        row.driver_yoy_pct = 300.;
        row.activity_yoy_pct = -50.;
    }
    // The next binary64 above -100 leaves 2^-46 percentage points.
    s.observations[4].driver_yoy_pct = -99.99999999999999;
    let r = s.evaluate().unwrap();
    close(r.log_elasticity, -0.5);
    let expected = (10. * 2_f64.powi(23) - 1.) * 100.;
    close(r.tests[0].prediction_pct.fitted / expected, 1.);
}
