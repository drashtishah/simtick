pub mod common;

use common::{cli, cli_in_project};
use serde_json::{Value, json};
use std::{fs, path::Path};

fn example(project: &Path) -> Value {
    cli(project, &["example", "international"], true)
}

fn with_plan(project: &Path, plan: &Value, command: &str, success: bool) -> Value {
    fs::write(project.join("plan.json"), plan.to_string()).unwrap();
    cli_in_project(project, &[command, "plan.json"], success)
}

fn inspect(project: &Path, id: &str, month: &str) -> Value {
    cli(
        project,
        &["inspect", "--run", id, "--seed", "7", "--month", month],
        true,
    )
}

fn stock<'a>(frame: &'a Value, id: &str) -> &'a Value {
    frame["stocks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == id)
        .unwrap()
}

fn close(actual: &Value, expected: f64) {
    assert!(
        (actual.as_f64().unwrap() - expected).abs() < 1e-12 * expected.abs().max(1.),
        "{actual} vs {expected}"
    );
}

#[test]
fn international_example_shares_and_reproduces_the_world() {
    let work = tempfile::tempdir().unwrap();
    let p = work.path();
    let plan = example(p);
    let run = with_plan(p, &plan, "run", true);
    assert_eq!(run["generation"]["mode"], "international");
    let id = run["run_id"].as_str().unwrap();
    let one = inspect(p, id, "1");
    let frame = &one["control"];
    let world = &frame["world"];
    assert_eq!(world, &one["variant"]["world"]);
    assert!(world["global_z"].is_number());

    // Kiln sells into two countries but its shares are denominated in USD.
    let growth = |code: &str| world["countries"][code]["log_growth"].as_f64().unwrap();
    let kiln = &stock(frame, "kiln")["local"];
    assert_eq!(kiln["currency"], "USD");
    close(
        &kiln["macro_log_growth"],
        0.7 * growth("USA") + 0.3 * growth("DEU"),
    );

    let eur = world["currencies"]["EUR"]["usd_per_unit"].as_f64().unwrap();
    for id in ["forge", "thread"] {
        let firm = stock(frame, id);
        assert_eq!(firm["local"]["currency"], "EUR");
        close(
            &firm["price"],
            eur * firm["local"]["price"].as_f64().unwrap(),
        );
    }
    let usd = &frame["contributions"]["forge"];
    let split = &usd["currency_breakdown"];
    let local_return = stock(frame, "forge")["local"]["price"].as_f64().unwrap() / (12. / 1.1) - 1.;
    let fx_return = eur / 1.1 - 1.;
    assert!((local_return * fx_return).abs() > 1e-9);
    close(&split["local_return"], local_return);
    close(&split["fx_return"], fx_return);
    close(&split["interaction"], local_return * fx_return);
    close(
        &usd["price_return"],
        local_return + fx_return + local_return * fx_return,
    );
    close(
        &frame["contributions"]["kiln"]["currency_breakdown"]["fx_return"],
        0.,
    );
    let verified = cli(p, &["verify", "--run", id, "--regenerate"], true);
    assert_eq!(verified["verified"], true);
    assert_eq!(verified["regenerated_markets"], 3);
    assert_eq!(cli(p, &["replay", "--run", id], true)["replayed"], true);
    let copy = cli(p, &["reproduce", id], true);
    assert_ne!(copy["run_id"], id);
    for field in ["same_plan", "same_markets", "same_results"] {
        assert_eq!(copy["reproduction"][field], true);
    }
}

#[test]
fn unhedged_euro_gain_enters_usd_prices_and_returns_once() {
    let work = tempfile::tempdir().unwrap();
    let p = work.path();
    let mut plan = example(p);
    plan["seeds"] = json!([7]);
    plan["control"]["cost_bps"] = json!(0);
    plan["comparison"]["variant"]["cost_bps"] = json!(0);
    let scenario = &mut plan["scenario"];
    scenario["noise"] = json!({"market":0, "sector":0, "company":0});
    scenario["phases"] = json!([{"name":"flat", "months":2, "monthly_growth":0, "carbon_price":0}]);
    let world = &mut scenario["generation"]["world"];
    for issuer in world["issuers"].as_array_mut().unwrap() {
        issuer["sales_beta"] = json!(0);
    }
    for fx in world["currencies"].as_array_mut().unwrap() {
        fx["monthly_log_sd"] = json!(0);
        fx["monthly_log_drift"] = json!(if fx["code"] == "EUR" {
            1.1_f64.ln()
        } else {
            0.
        });
    }
    let run = with_plan(p, &plan, "run", true);
    let id = run["run_id"].as_str().unwrap();

    // Opening USD capitalizations are 24, 6, 6 and 6 million. Forge
    // and Thread add 1.2 million in month one, then 1.32 million.
    for (month, factor, net) in [
        ("0", 1., 0.),
        ("1", 1.10, 1.2 / 42.),
        ("2", 1.21, 1.32 / 43.2),
    ] {
        let pair = inspect(p, id, month);
        let frame = &pair["control"];
        close(&frame["net_return"], net);
        close(
            &frame["world"]["currencies"]["EUR"]["usd_per_unit"],
            1.1 * factor,
        );
        close(&stock(frame, "kiln")["price"], 24.);
        close(&stock(frame, "loom")["price"], 30.);
        for (id, price, sales) in [("forge", 12., 5e6), ("thread", 10., 3e6)] {
            let firm = stock(frame, id);
            close(&firm["local"]["price"], price / 1.1);
            close(&firm["local"]["revenue"], sales / 1.1);
            close(&firm["price"], price * factor);
            close(&firm["revenue"], sales * factor);
        }
    }
}

#[test]
fn reject_inconsistent_world_inputs() {
    let work = tempfile::tempdir().unwrap();
    let p = work.path();
    let plan = example(p);
    let reject = |bad: &Value, case: &str| {
        let result = with_plan(p, bad, "validate", false);
        assert_eq!(
            result["error"]["code"], "invalid_generation",
            "{case}: {result}"
        );
    };
    for (path, value) in [
        ("/noise/market", json!(0.01)),
        ("/phases/0/monthly_growth", json!(0.01)),
        ("/generation/world/currencies/0/usd_per_unit", json!(0)),
        (
            "/generation/world/currencies/0/monthly_log_sd",
            json!(-0.01),
        ),
        (
            "/generation/world/countries/0/profile/annual_pct/0",
            json!(0),
        ),
        ("/generation/world/issuers/0/exposure/0/weight", json!(0.6)),
        ("/generation/world/issuers/0/exposure/0/code", json!("ZZZ")),
        ("/generation/world/issuers/0/home", json!("ZZZ")),
        ("/generation/world/countries/0/currency", json!("ZZZ")),
        ("/generation/world/countries/0/loading", json!(-1.01)),
        ("/generation/world/currencies/0/loading", json!(1.01)),
    ] {
        let mut bad = plan.clone();
        *bad["scenario"].pointer_mut(path).unwrap() = value;
        reject(&bad, path);
    }

    for key in ["issuers", "currencies", "countries"] {
        let mut bad = plan.clone();
        let entries = bad["scenario"]["generation"]["world"][key]
            .as_array_mut()
            .unwrap();
        entries.push(entries[0].clone());
        reject(&bad, key);
    }

    // Use the real aggregate profile and keep all references consistent.
    let mut aggregate = plan;
    let world = &mut aggregate["scenario"]["generation"]["world"];
    world["countries"][0]["profile"] = cli(p, &["economies", "WLD"], true)["profile"].clone();
    for issuer in world["issuers"].as_array_mut().unwrap() {
        if issuer["home"] == "USA" {
            issuer["home"] = json!("WLD");
        }
        for share in issuer["exposure"].as_array_mut().unwrap() {
            if share["code"] == "USA" {
                share["code"] = json!("WLD");
            }
        }
    }
    reject(&aggregate, "WLD is an aggregate");
}

use simtick::{generator::generate, scenario::Scenario};

fn isolated(beta: f64, drift: f64, months: u32, carbon: f64) -> Scenario {
    let work = tempfile::tempdir().unwrap();
    let mut s = example(work.path())["scenario"].take();
    s["noise"] = json!({"market":0,"sector":0,"company":0});
    s["phases"] =
        json!([{"name":"isolated","months":months,"monthly_growth":0,"carbon_price":carbon}]);
    let world = &mut s["generation"]["world"];
    for i in world["issuers"].as_array_mut().unwrap() {
        i["sales_beta"] = json!(if i["id"] == "forge" { beta } else { 0. });
    }
    for c in world["currencies"].as_array_mut().unwrap() {
        c["monthly_log_sd"] = json!(0.);
        c["monthly_log_drift"] = json!(if c["code"] == "EUR" { drift } else { 0. });
    }
    serde_json::from_value(s).unwrap()
}

#[test]
fn extreme_contraction_preserves_small_positive_sales() {
    let s = isolated(-3600., 0., 1, 0.);
    let market = generate(&s, 7).unwrap();
    let forge = &market.frames[1].stocks[1];
    assert_eq!(forge.id, "forge");
    assert!(
        (forge.revenue / 9.14649e-10 - 1.).abs() < 1e-6,
        "{}",
        forge.revenue
    );
}

#[test]
fn ten_year_fx_drift_preserves_carbon_break_even() {
    // 500,000 * exp(0.12) annual profit, 200 net charged tonnes.
    let s = isolated(0., 0.001, 120, 2818.742128948439);
    assert!(s.all_noise_zero());
    let market = generate(&s, 7).unwrap();
    let forge = &market.frames[120].stocks[1];
    assert_eq!(forge.earnings, 0.);
    assert!(forge.floor_applied);
    assert!((forge.price - 0.12 * 0.12_f64.exp()).abs() < 1e-15);
}

#[test]
fn shared_factor_covariance_matches_loading_products() {
    let work = tempfile::tempdir().unwrap();
    let mut s: Scenario = serde_json::from_value(example(work.path())["scenario"].take()).unwrap();
    s.phases.truncate(1);
    s.phases[0].months = 8192;
    let market = generate(&s, 7).unwrap();
    let sample: Vec<_> = market.frames[1..]
        .iter()
        .map(|f| {
            let w = f.world.as_ref().unwrap();
            [
                w.countries["USA"].shock,
                w.countries["DEU"].shock,
                w.countries["JPN"].shock,
                w.currencies["EUR"].log_change,
                w.currencies["JPY"].log_change,
            ]
        })
        .collect();
    let mean = |i: usize| sample.iter().map(|x| x[i]).sum::<f64>() / sample.len() as f64;
    let cross = |i: usize, j: usize| {
        let (a, b) = (mean(i), mean(j));
        sample.iter().map(|x| (x[i] - a) * (x[j] - b)).sum::<f64>()
    };
    for (i, j, expected) in [(0, 1, 0.30), (0, 2, -0.12), (3, 4, -0.12), (0, 3, 0.18)] {
        let corr = cross(i, j) / (cross(i, i) * cross(j, j)).sqrt();
        eprintln!("{i} x {j} rho={corr:.5}");
        assert!((corr - expected).abs() < 0.05);
    }
}

#[test]
fn perfect_factor_endpoints_and_independent_key_order() {
    let work = tempfile::tempdir().unwrap();
    let mut s = example(work.path())["scenario"].take();
    let w = &mut s["generation"]["world"];
    w["countries"][1]["loading"] = json!(1);
    w["currencies"][0]["loading"] = json!(-1);
    w["currencies"][1]["loading"] = json!(0);
    let a: Scenario = serde_json::from_value(s.clone()).unwrap();
    let market = generate(&a, 7).unwrap();
    let w = &mut s["generation"]["world"];
    for key in ["countries", "currencies", "issuers"] {
        w[key].as_array_mut().unwrap().reverse();
    }
    let b: Scenario = serde_json::from_value(s).unwrap();
    assert_eq!(market, generate(&b, 7).unwrap());
    let simtick::scenario::Generation::International { world } = &a.generation else {
        unreachable!()
    };
    let sd = world.countries[1]
        .profile
        .calibrate()
        .unwrap()
        .monthly_market_log_sd;
    for frame in &market.frames[1..] {
        let w = frame.world.as_ref().unwrap();
        assert_eq!(w.countries["DEU"].shock, sd * w.global_z);
        assert_eq!(w.currencies["EUR"].log_change, -0.02 * w.global_z);
    }
}

#[test]
fn sales_destination_fx_without_domestic_holdings_cannot_move_prices() {
    let mut s = isolated(0., 0., 2, 0.);
    let simtick::scenario::Generation::International { world } = &mut s.generation else {
        unreachable!()
    };
    world.issuers[2].home = "USA".into();
    world.currencies[1].monthly_log_sd = 0.3;
    assert!(s.all_noise_zero());
    let a = generate(&s, 7).unwrap();
    let b = generate(&s, 42).unwrap();
    assert_ne!(a.frames[1].world, b.frames[1].world);
    assert_eq!(a.frames[1].stocks, b.frames[1].stocks);
    let work = tempfile::tempdir().unwrap();
    let mut plan = example(work.path());
    plan["scenario"] = json!(s);
    let run = with_plan(work.path(), &plan, "run", true);
    assert_eq!(run["all_noise_zero"], true);
    assert!(run["precision"].as_str().unwrap().contains("Background"));
}

#[test]
fn suppress_currency_split_when_offsetting_moves_erase_the_usd_gain() {
    let work = tempfile::tempdir().unwrap();
    let p = work.path();
    let mut plan = example(p);
    plan["seeds"] = json!([7]);
    plan["scenario"] = json!(isolated(4000., -40., 1, 0.));
    let run = with_plan(p, &plan, "run", true);
    let pair = inspect(p, run["run_id"].as_str().unwrap(), "1");
    let usd = &pair["control"]["contributions"]["forge"];
    close(&usd["price_return"], 0.3018818508730632);
    assert!(usd.get("currency_breakdown").is_none());
    assert!(usd["currency_warning"].is_string());
}

#[test]
fn foreign_sales_change_demand_without_a_second_currency_conversion() {
    let work = tempfile::tempdir().unwrap();
    let mut s: Scenario = serde_json::from_value(example(work.path())["scenario"].take()).unwrap();
    let simtick::scenario::Generation::International { world } = &mut s.generation else {
        unreachable!()
    };
    world.issuers[2].home = "USA".into();
    world.currencies[1].monthly_log_sd = 0.;
    // Loom sells only to Japan. Half of Thread's demand is Japanese.
    // Neither issuer reports in JPY, so a JPY drift change must be neutral.
    let a = generate(&s, 7).unwrap();
    let simtick::scenario::Generation::International { world } = &mut s.generation else {
        unreachable!()
    };
    world.currencies[1].monthly_log_drift = 1.10_f64.ln();
    let b = generate(&s, 7).unwrap();
    for (before, after) in a.frames[1..].iter().zip(&b.frames[1..]) {
        assert_ne!(
            before.world.as_ref().unwrap().currencies["JPY"],
            after.world.as_ref().unwrap().currencies["JPY"]
        );
        assert_eq!(before.stocks, after.stocks);
    }
}

#[test]
fn every_complete_economy_can_share_one_sales_mix() {
    use simtick::scenario::{
        Generation, Profile, economies,
        international::{Country, Exposure},
    };
    let work = tempfile::tempdir().unwrap();
    let mut s: Scenario = serde_json::from_value(example(work.path())["scenario"].take()).unwrap();
    let Generation::International { world } = &mut s.generation else {
        unreachable!()
    };
    world.countries = economies()
        .into_iter()
        .filter(|r| r.available && r.region.is_some())
        .map(|r| Country {
            regional: None,
            profile: Profile::load(r.code).unwrap(),
            // A synthetic reporting convention for testing coverage.
            currency: match r.code {
                "DEU" => "EUR",
                "JPN" => "JPY",
                _ => "USD",
            }
            .into(),
            loading: 0.,
        })
        .collect();
    let count = world.countries.len();
    assert_eq!(count, 199);
    world.issuers[0].exposure = world
        .countries
        .iter()
        .map(|c| Exposure {
            code: c.profile.code.clone(),
            weight: 1. / count as f64,
        })
        .collect();
    let market = generate(&s, 7).unwrap();
    let f = &market.frames[1];
    let moves = &f.world.as_ref().unwrap().countries;
    assert_eq!(moves.len(), count);
    let mean = moves.values().map(|m| m.log_growth).sum::<f64>() / count as f64;
    assert!((f.stocks[0].local.as_ref().unwrap().macro_log_growth - mean).abs() < 1e-15);
    assert!(simtick::stress::History::new(&s, 7).is_err());
}
