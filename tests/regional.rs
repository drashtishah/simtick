pub mod common;
use common::{cli, cli_in_project};
use serde_json::{Value, json};
use simtick::{generator::generate, scenario::Scenario};
use std::{fs, path::Path};

fn plan(dir: &Path) -> Value {
    cli(dir, &["example", "regional"], true)
}
fn run(dir: &Path, p: &Value) -> String {
    fs::write(dir.join("p.json"), p.to_string()).unwrap();
    cli_in_project(dir, &["run", "p.json"], true)["run_id"]
        .as_str()
        .unwrap()
        .into()
}
fn inspect(dir: &Path, id: &str, month: u32) -> Value {
    cli(
        dir,
        &[
            "inspect",
            "--run",
            id,
            "--seed",
            "7",
            "--month",
            &month.to_string(),
        ],
        true,
    )
}
fn number(v: &Value) -> f64 {
    v.as_f64().unwrap()
}
fn close(x: f64, y: f64) {
    assert!((x - y).abs() <= 1e-12 * y.abs().max(1.), "{x} vs {y}");
}

#[test]
fn rebase_preserves_local_prices_and_relative_nav() {
    let work = tempfile::tempdir().unwrap();
    let p = work.path();
    let mut plan = plan(p);
    plan["seeds"] = json!([7]);
    let eur = run(p, &plan);
    plan["scenario"]["generation"]["world"]["base_currency"] = json!("USD");
    let usd = run(p, &plan);
    for month in 0..=12 {
        let eu = inspect(p, &eur, month);
        let us = inspect(p, &usd, month);
        for arm in ["control", "variant"] {
            let (a, b) = (&eu[arm], &us[arm]);
            let q = number(&a["world"]["currencies"]["EUR"]["usd_per_unit"]);
            assert_eq!(a["world"]["base_currency"], "EUR");
            assert_eq!(a["world"]["currencies"], b["world"]["currencies"]);
            assert_eq!(a["world"]["regional_z"], b["world"]["regional_z"]);
            close(
                number(&a["record"]["nav"]),
                number(&b["record"]["nav"]) * 1.10 / q,
            );
            for (x, y) in a["stocks"]
                .as_array()
                .unwrap()
                .iter()
                .zip(b["stocks"].as_array().unwrap())
            {
                assert_eq!(x["local"]["currency"], y["local"]["currency"]);
                assert_eq!(
                    x["local"]["macro_log_growth"],
                    y["local"]["macro_log_growth"]
                );
                // An uncharged home-account close skips a cancelling FX round trip.
                for field in ["price", "revenue"] {
                    close(number(&x["local"][field]), number(&y["local"][field]));
                }
                assert_eq!(x["floor_applied"], y["floor_applied"]);
                for field in [
                    "price",
                    "revenue",
                    "carbon_cost",
                    "earnings",
                    "equity_value",
                ] {
                    close(number(&x[field]), number(&y[field]) / q);
                }
            }
            if month > 0 {
                let c = &a["contributions"];
                close(number(&c["forge"]["currency_breakdown"]["fx_return"]), 0.);
                let thread = &c["thread"];
                let terms = &thread["currency_breakdown"];
                close(
                    number(&thread["price_return"]),
                    number(&terms["local_return"])
                        + number(&terms["fx_return"])
                        + number(&terms["interaction"]),
                );
            }
        }
    }
    assert_eq!(
        cli(p, &["verify", "--run", &eur, "--regenerate"], true)["verified"],
        true
    );
    assert_eq!(cli(p, &["replay", "--run", &eur], true)["replayed"], true);
}

#[test]
fn moving_account_currency_inverts_a_dollar_gain() {
    let work = tempfile::tempdir().unwrap();
    let p = work.path();
    let mut plan = plan(p);
    let s = &mut plan["scenario"];
    s["noise"] = json!({"market":0,"sector":0,"company":0});
    s["phases"] = json!([{"name":"flat","months":1,"monthly_growth":0,"carbon_price":0}]);
    let world = &mut s["generation"]["world"];
    for i in world["issuers"].as_array_mut().unwrap() {
        i["sales_beta"] = json!(0);
    }
    for c in world["currencies"].as_array_mut().unwrap() {
        c["monthly_log_sd"] = json!(0);
    }
    world["currencies"][0]["monthly_log_drift"] = json!(1.1_f64.ln());
    let pair = inspect(p, &run(p, &plan), 1);
    let c = &pair["control"]["contributions"];
    close(number(&c["kiln"]["price_return"]), -1. / 11.);
    close(number(&c["forge"]["price_return"]), 0.);
    close(
        number(&c["thread"]["currency_breakdown"]["fx_return"]),
        -1. / 11.,
    );
}

#[test]
fn regional_covariance_is_added_only_within_a_group() {
    let work = tempfile::tempdir().unwrap();
    let mut s: Scenario = serde_json::from_value(plan(work.path())["scenario"].take()).unwrap();
    s.phases.truncate(1);
    s.phases[0].months = 8192;
    for (de_fr, eur_gbp) in [(0.61, 0.45), (0.25, -0.27)] {
        let market = generate(&s, 7).unwrap();
        let rows: Vec<_> = market.frames[1..]
            .iter()
            .map(|f| {
                let w = f.world.as_ref().unwrap();
                [
                    w.countries["DEU"].shock,
                    w.countries["FRA"].shock,
                    w.currencies["EUR"].log_change,
                    w.currencies["GBP"].log_change,
                    w.countries["USA"].shock,
                ]
            })
            .collect();
        let center = |j: usize| rows.iter().map(|r| r[j]).sum::<f64>() / rows.len() as f64;
        let cov = |j: usize, k: usize| {
            let (a, b) = (center(j), center(k));
            rows.iter().map(|r| (r[j] - a) * (r[k] - b)).sum::<f64>()
        };
        for (j, k, expected) in [(0, 1, de_fr), (2, 3, eur_gbp), (0, 2, 0.51), (4, 0, 0.30)] {
            let r = cov(j, k) / (cov(j, j) * cov(k, k)).sqrt();
            eprintln!("{j} {k} {r:.6}");
            assert!((r - expected).abs() < 0.05);
        }
        let simtick::scenario::Generation::International { world } = &mut s.generation else {
            unreachable!()
        };
        // Separate France from Germany. Reverse the pound's regional exposure.
        world.countries[3].regional.as_mut().unwrap().group = "Other".into();
        world.currencies[2].regional.as_mut().unwrap().loading = -0.6;
    }
}

#[test]
fn reject_invalid_group_base_or_variance_and_preserve_null_draws() {
    let work = tempfile::tempdir().unwrap();
    let mut s = plan(work.path())["scenario"].take();
    let scenario = |v: &Value| serde_json::from_value::<Scenario>(v.clone()).unwrap();
    for (path, v) in [
        ("/base_currency", json!("INR")),
        ("/countries/1/regional/group", json!("")),
        ("/countries/1/regional/loading", json!(0.9)),
        ("/currencies/0/regional/loading", json!(-1.0)),
    ] {
        let mut bad = s.clone();
        *bad["generation"]["world"].pointer_mut(path).unwrap() = v;
        assert!(scenario(&bad).validate().is_err(), "{path}");
    }
    s["generation"]["world"]["countries"][1]["regional"]["loading"] = json!(0.);
    let a = generate(&scenario(&s), 7).unwrap();
    s["generation"]["world"]["countries"][1]["regional"] = Value::Null;
    assert_eq!(a, generate(&scenario(&s), 7).unwrap());
    let w = &mut s["generation"]["world"];
    w["base_currency"] = json!("INR");
    w["currencies"].as_array_mut().unwrap().push(json!({"code":"INR","usd_per_unit":0.012,"monthly_log_drift":0,"monthly_log_sd":0.01,"loading":0}));
    let m = generate(&scenario(&s), 7).unwrap();
    close(m.frames[0].stocks[0].price, 2000.);
}

#[test]
fn base_quote_cancels_for_home_stocks_until_a_dollar_charge_applies() {
    let work = tempfile::tempdir().unwrap();
    let mut s = plan(work.path())["scenario"].take();
    s["noise"] = json!({"market":0,"sector":0,"company":0});
    for p in s["phases"].as_array_mut().unwrap() {
        p["carbon_price"] = json!(0);
    }
    let w = &mut s["generation"]["world"];
    for country in w["countries"].as_array_mut().unwrap() {
        country["currency"] = json!("EUR");
    }
    w["currencies"].as_array_mut().unwrap().truncate(1);
    for i in w["issuers"].as_array_mut().unwrap() {
        i["sales_beta"] = json!(0);
    }
    let mut s: Scenario = serde_json::from_value(s).unwrap();
    assert!(s.all_noise_zero());
    let a = generate(&s, 7).unwrap();
    let b = generate(&s, 42).unwrap();
    for (x, y) in a.frames.iter().zip(&b.frames) {
        assert_eq!(x.stocks, y.stocks);
    }
    s.phases[0].carbon_price = 100.;
    assert!(!s.all_noise_zero());
    assert_ne!(
        generate(&s, 7).unwrap().frames[1].stocks,
        generate(&s, 42).unwrap().frames[1].stocks
    );
}

#[test]
fn unit_loading_norm_has_no_private_shock() {
    let work = tempfile::tempdir().unwrap();
    let mut s = plan(work.path())["scenario"].take();
    for i in [0, 2] {
        let c = &mut s["generation"]["world"]["currencies"][i];
        c["loading"] = json!(0.96);
        c["regional"]["loading"] = json!(0.28);
    }
    let m = generate(&serde_json::from_value(s).unwrap(), 7).unwrap();
    for f in &m.frames[1..] {
        let q = &f.world.as_ref().unwrap().currencies;
        assert_eq!(q["EUR"].log_change, q["GBP"].log_change);
    }
}

#[test]
fn carbon_variant_can_introduce_fx_exposure_without_control_noise() {
    let work = tempfile::tempdir().unwrap();
    let p = work.path();
    let mut c = cli(p, &["example", "carbon"], true);
    c["scenario"] = plan(p)["scenario"].take();
    c["scenario"]["phases"] =
        json!([{"name":"level","months":1,"monthly_growth":0,"carbon_price":0}]);
    c["comparison"]["values"] = json!([100.]);
    c["scenario"]["noise"] = json!({"market":0,"sector":0,"company":0});
    let w = &mut c["scenario"]["generation"]["world"];
    for country in w["countries"].as_array_mut().unwrap() {
        country["currency"] = json!("EUR");
    }
    w["currencies"].as_array_mut().unwrap().truncate(1);
    for i in w["issuers"].as_array_mut().unwrap() {
        i["sales_beta"] = json!(0);
    }
    fs::write(p.join("carbon.json"), c.to_string()).unwrap();
    let summary = cli_in_project(p, &["run", "carbon.json"], true);
    assert!(number(&summary["variant_minus_control"]["sample_sd"]) > 0.);
    assert_eq!(summary["all_noise_zero"], false);
}
