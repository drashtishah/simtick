use serde_json::Value;
use simtick::{
    analysis::{Metric, compare},
    backtest::{Expr, Strategy, Weighting, run},
    generator::{Frame, Market, Stock},
    scenario::Scenario,
    units::BasisPoints,
};
use std::{fs, process::Command};

// A halves while B stays flat. Each company has one share.
fn market() -> Market {
    let stock = |id: &str, price| Stock {
        id: id.into(),
        price,
        shares: 1.,
        ..Default::default()
    };
    let frame = |month, price| Frame {
        month,
        stocks: vec![stock("A", price), stock("B", 4.)],
        ..Default::default()
    };
    Market {
        frames: vec![frame(0, 8.), frame(1, 4.)],
    }
}

#[test]
fn each_primary_reports_its_own_variant_minus_control() {
    let mut calendar: Scenario =
        serde_json::from_str(include_str!("../scenarios/carbon.json")).unwrap();
    calendar.phases.truncate(1);
    calendar.phases[0].months = 1;
    let market = market();
    let baseline = Strategy {
        cost_bps: BasisPoints::new(100.),
        ..Default::default()
    };
    let control = run(&market, &baseline).unwrap();
    let equal = Strategy {
        weighting: Weighting::Equal,
        ..baseline
    };
    let variant = run(&market, &equal).unwrap();
    // Market weights drift from (2/3, 1/3) to equal at NAV 2/3, with no trade.
    // Equal weights drift to (1/3, 2/3) at NAV 3/4, then trade 1/6 at 1%.
    let fee = 0.75 / 6. * 0.01;
    let gain = 0.75 - fee - 2. / 3.;
    for (primary, expected) in [
        (Metric::NetReturn, gain),
        (Metric::MaxDrawdown, -gain),
        (Metric::MeanHhi, 0.5 - 5. / 9.),
        (Metric::Turnover, 1. / 6.),
        (Metric::Fees, fee),
    ] {
        let pair = compare(1, &calendar, primary, &control, &variant).unwrap();
        for period in [&pair.overall, &pair.phases[0]] {
            assert!(
                (period.primary_delta - expected).abs() < 1e-12,
                "{primary:?}: {period:?}"
            );
        }
    }
}

#[test]
fn score_operators_and_eligibility() {
    let mut opening = market();
    opening.frames.truncate(1);
    let operands = || Box::new([Expr::Price, Expr::Constant(6.)]);
    for (expr, a, b) in [
        (Expr::Add(operands()), 14., 10.),
        (Expr::Sub(operands()), 2., -2.),
        (Expr::Mul(operands()), 48., 24.),
        (Expr::Div(operands()), 4. / 3., 2. / 3.),
        (Expr::Min(operands()), 6., 4.),
        (Expr::Max(operands()), 8., 6.),
    ] {
        let rule = Strategy {
            weighting: Weighting::Score(expr),
            ..Default::default()
        };
        let row = &run(&opening, &rule).unwrap().records[0];
        assert_eq!(
            (row.scores["A"], row.scores["B"]),
            (a, b),
            "{:?}",
            rule.weighting
        );
        assert_eq!(row.weights["B"].value() > 0., b > 0.);
    }
}

#[test]
fn first_scheduled_fill_can_use_the_opening_signal() {
    let rule = Strategy {
        signal_lag_months: 1,
        ..Default::default()
    };
    let rows = run(&market(), &rule).unwrap().records;
    assert_eq!(rows[1].signal_month, Some(0));
    assert!(rows[1].rebalanced);
    assert_eq!(rows[1].weights, rows[0].weights);
    assert!((rows[1].trades["A"] - 1. / 6.).abs() < 1e-12);
}

#[test]
fn each_fee_effect_matches_its_saved_run() {
    let project = tempfile::tempdir().unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_simtick"))
        .arg("--project")
        .arg(project.path())
        .arg("cost-sensitivity")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_ne!(report["first"]["effect"], report["second"]["effect"]);
    for side in ["first", "second"] {
        let id = report[side]["run_id"].as_str().unwrap();
        let file = project.path().join("runs").join(id).join("summary.json");
        let saved: Value = serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
        assert_eq!(
            report[side]["effect"], saved["variant_minus_control"],
            "{side}"
        );
    }
}
