use simtick::{
    macro_paths::{
        Quarter, Regime, conditional_mean, factor_returns, reverse_stress, sales_market,
    },
    scenario::Scenario,
};
use std::collections::BTreeMap;

fn close(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-12, "{actual} != {expected}");
}

fn firms() -> Scenario {
    serde_json::from_str(include_str!("../scenarios/carbon.json")).unwrap()
}

#[test]
fn conditioning_changes_prices_and_rates_and_feedback_is_lagged() {
    let supply = conditional_mean(-0.04, Regime::Supply, true).unwrap();
    let demand = conditional_mean(-0.04, Regime::Demand, true).unwrap();
    for (path, regime, sign, later_gdp, later_factor) in [
        (supply, Regime::Supply, 1., -0.025, -0.04),
        (demand, Regime::Demand, -1., -0.015, 0.),
    ] {
        let control = conditional_mean(-0.04, regime, false).unwrap();
        assert_eq!(path[0], control[0]);
        close(path[0].gdp, -0.04);
        close(path[0].inflation, sign * 0.02);
        close(path[0].rate_gap, sign * 0.01);
        close(control[1].gdp, -0.02);
        close(path[1].gdp, later_gdp);
        close(path[1].inflation, sign * 0.01);
        close(path[1].rate_gap, sign * 0.005);
        close(factor_returns(path, 1.).unwrap()[1], later_factor);
    }
    close(factor_returns(supply, 1.).unwrap()[0], -0.07);
    close(factor_returns(demand, 1.).unwrap()[0], -0.01);
    assert_eq!(
        conditional_mean(0., Regime::Supply, true).unwrap(),
        [Quarter::default(); 2]
    );
}

fn prescribed() -> [Quarter; 2] {
    [
        Quarter {
            gdp: -0.04,
            inflation: 0.02,
            rate_gap: 0.04,
        },
        Quarter {
            gdp: -0.02,
            ..Quarter::default()
        },
    ]
}

#[test]
fn prescribed_path_compares_separate_six_month_returns() {
    let path = prescribed();
    assert_eq!(factor_returns(path, 0.).unwrap(), [0., 0.]);
    let [a, b] = factor_returns(path, 1.).unwrap();
    close(a, -0.1);
    close(b, -0.02);
    close((1. + a) * (1. + b) - 1., -0.118);
    close(factor_returns(path, 0.5).unwrap()[0], -0.05);
    let sectors = BTreeMap::from([("materials", 1.), ("apparel", 0.5)]);
    let companies = firms().companies;
    let market = sales_market(&companies, path, &sectors).unwrap();
    let frames = &market.frames;
    assert_eq!(frames.len(), 7);
    close(frames[1].stocks[0].revenue / 1e7, 0.96_f64.cbrt());
    close(frames[3].stocks[0].price, 23.04);
    close(
        frames[6].stocks[0].price / frames[0].stocks[0].price - 1.,
        -0.0592,
    );
    close(
        frames[6].stocks[2].price / frames[0].stocks[2].price - 1.,
        -0.0298,
    );

    let supply = conditional_mean(-0.04, Regime::Supply, false).unwrap();
    assert_eq!(sales_market(&companies, supply, &sectors).unwrap(), market);
    close(factor_returns(supply, 1.).unwrap()[0], -0.07);
    let changed = [path[0], Quarter::default()];
    assert_eq!(
        sales_market(&companies, changed, &sectors).unwrap().frames[..4],
        frames[..4]
    );
    close(factor_returns(changed, 1.).unwrap()[0], a);
}

#[test]
fn compare_all_routes_on_one_held_out_price_return() {
    let companies = firms().companies;
    let path = prescribed();
    let sales_return = |response| {
        let exposures = BTreeMap::from([("materials", response), ("apparel", 0.5)]);
        let m = sales_market(&companies, path, &exposures).unwrap();
        m.frames[6].stocks[0].price / m.frames[0].stocks[0].price - 1.
    };
    // The two training quarters in the note give a slope of 4/8.
    let [a, b] = factor_returns(path, 1.).unwrap();
    let predictions = [
        sales_return(1.),
        sales_return(0.5),
        (1. + a) * (1. + b) - 1.,
    ];
    let errors = |end: f64| predictions.map(|r| (r - (end / 24. - 1.)).abs() * 100.);
    for (actual, expected) in errors(22.8144).into_iter().zip([0.98, 1.96, 6.86]) {
        close(actual, expected);
    }
    let [baseline, fitted, factor] = errors(23.28);
    close(fitted, 0.02);
    assert!(fitted < baseline && fitted < factor);
}

#[test]
fn threshold_precedes_search_and_is_inclusive() {
    let threshold = 0.10;
    let grid = reverse_stress(threshold).unwrap();
    assert_eq!(grid.first_hit, Some(4));
    assert_eq!(grid.losses.len(), 11);
    close(grid.losses[3], 0.080925);
    close(grid.losses[4], 0.1072);
    close(grid.losses[10], 0.2575);
    assert_eq!(reverse_stress(0.1072).unwrap().first_hit, Some(4));
    assert_eq!(reverse_stress(0.107201).unwrap().first_hit, Some(5));
    assert_eq!(reverse_stress(0.30).unwrap().first_hit, None);
}

#[test]
fn reject_unusable_paths_exposures_and_thresholds() {
    let path = conditional_mean(-0.04, Regime::Demand, false).unwrap();
    let companies = firms().companies;
    for invalid in [f64::NAN, f64::INFINITY, -1., 0., 1.01] {
        assert!(reverse_stress(invalid).is_err());
    }
    for invalid in [f64::NAN, f64::INFINITY, -1.] {
        assert!(conditional_mean(invalid, Regime::Supply, true).is_err());
        assert!(
            factor_returns(
                [
                    Quarter {
                        inflation: invalid,
                        ..path[0]
                    },
                    path[1]
                ],
                0.
            )
            .is_err()
        );
    }
    assert!(factor_returns(path, f64::NAN).is_err());
    assert!(factor_returns(path, 200.).is_err());
    assert!(sales_market(&companies, path, &BTreeMap::new()).is_err());
    for exposure in [25., f64::NAN] {
        let sectors = BTreeMap::from([("materials", 1.), ("apparel", exposure)]);
        assert!(sales_market(&companies, path, &sectors).is_err());
    }
}
