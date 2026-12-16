use simtick::{
    analysis::{Metric, compare, summarize},
    backtest::{Strategy, run},
    experiment::{Comparison, PhaseField, Plan},
    generator::generate,
};

fn plan() -> Plan {
    Plan {
        schema_version: 1,
        question: "What changes under a cap?".into(),
        hypothesis: "Concentration falls.".into(),
        primary: Metric::MeanHhi,
        seeds: vec![4, 42],
        scenario: serde_json::from_str(include_str!("../scenarios/carbon.json")).unwrap(),
        control: Strategy::default(),
        comparison: Comparison::Rule {
            field: "cap".into(),
            variant: Strategy {
                cap: Some(0.4),
                ..Default::default()
            },
        },
    }
}

#[test]
fn only_one_declared_rule_can_differ() {
    let mut p = plan();
    assert!(p.validate().unwrap().alternative.is_none());
    for altered in [
        Strategy::default(),
        Strategy {
            cap: Some(0.4),
            cost_bps: 5.,
            ..Default::default()
        },
        Strategy {
            top_k: Some(2),
            ..Default::default()
        },
    ] {
        p.comparison = Comparison::Rule {
            field: "cap".into(),
            variant: altered,
        };
        assert_eq!(p.validate().err().unwrap().code, "uncontrolled_comparison");
    }
    let mut p = plan();
    p.seeds = vec![1, 1];
    assert!(p.validate().is_err());
}

#[test]
fn carbon_charge_alone_changes() {
    let mut p = plan();
    p.comparison = Comparison::Scenario {
        field: PhaseField::CarbonPrice,
        values: vec![0.; 3],
    };
    let d = p.validate().unwrap();
    assert_eq!(d.strategy, p.control);
    let a = generate(&p.scenario, 42).unwrap();
    let b = generate(&d.alternative.unwrap(), 42).unwrap();
    assert_eq!(a.frames[..7], b.frames[..7]);
    assert!(a.frames[7].stocks[0].earnings < b.frames[7].stocks[0].earnings);
    assert_eq!(
        a.frames[12].stocks[0].revenue,
        b.frames[12].stocks[0].revenue
    );
    p.comparison = Comparison::Scenario {
        field: PhaseField::CarbonPrice,
        values: vec![0., 50., 50.],
    };
    assert!(p.validate().is_err());
}

#[test]
fn static_prices_and_phase_boundaries() {
    let mut p = plan();
    for phase in &mut p.scenario.phases {
        phase.monthly_growth = 0.0;
        phase.carbon_price = 0.0;
    }
    p.scenario.noise.market = 0.;
    p.scenario.noise.sector = 0.;
    p.scenario.noise.company = 0.;
    let market = generate(&p.scenario, 4).unwrap();
    let a = run(&market, &p.control).unwrap();
    let b = run(&market, &p.validate().unwrap().strategy).unwrap();
    let pair = compare(4, &p.scenario, p.primary, &a, &b).unwrap();
    // Control [4/7,1/7,1/7,1/7], treatment [2/5,1/5,1/5,1/5].
    assert!((pair.overall.control.mean_hhi - 19. / 49.).abs() < 1e-12);
    assert!((pair.overall.primary_delta - (7. / 25. - 19. / 49.)).abs() < 1e-12);
    assert_eq!(pair.phases[1].start, 6);
    assert_eq!(pair.phases[1].end, 8);
    for phase in pair.phases {
        assert!(phase.control.net_return.abs() < 1e-12);
        assert!(phase.variant.turnover < 1e-12);
    }
}

#[test]
fn one_period_reversal_and_drawdown() {
    let mut p = plan();
    p.scenario.phases.truncate(1);
    p.scenario.phases[0].months = 1;
    let mut market = generate(&p.scenario, 42).unwrap();
    let first = market.frames[0].stocks.clone();
    let mut deltas = vec![];
    for r in [-0.2, 0.2, 0.] {
        market.frames[1].stocks = first.clone();
        market.frames[1].stocks[0].price *= 1.0 + r;
        let mut control = p.control.clone();
        control.cost_bps = 0.;
        let mut variant = control.clone();
        variant.cap = Some(0.4);
        let a = run(&market, &control).unwrap();
        let b = run(&market, &variant).unwrap();
        let pair = compare(42, &p.scenario, Metric::NetReturn, &a, &b).unwrap();
        assert!((pair.overall.primary_delta - (0.4 - 4. / 7.) * r).abs() < 1e-12);
        assert!((pair.overall.variant.max_drawdown - (-0.4 * r).max(0.)).abs() < 1e-12);
        deltas.push(pair.overall.primary_delta);
    }
    let d = summarize(&deltas).unwrap();
    assert_eq!((d.positive, d.negative, d.within_tolerance), (1, 1, 1));
    assert!(d.mean.abs() < 1e-12);
}

#[test]
fn reject_misaligned_records_and_locate_bad_treatments() {
    let mut p = plan();
    let market = generate(&p.scenario, 4).unwrap();
    let a = run(&market, &p.control).unwrap();
    let mut b = a.clone();
    b.records[1].month = 2;
    assert!(compare(4, &p.scenario, p.primary, &a, &b).is_err());
    b.records[1].month = 1;
    b.records[1].nav = f64::NAN;
    assert!(compare(4, &p.scenario, p.primary, &a, &b).is_err());
    p.comparison = Comparison::Scenario {
        field: PhaseField::CarbonPrice,
        values: vec![0., -1., 50.],
    };
    assert_eq!(p.validate().err().unwrap().field, "comparison.values[1]");
}

#[test]
fn paired_precision_preserves_small_differences() {
    for offset in [0.0, 1e12] {
        let d = summarize(&[offset - 1., offset + 1., offset + 3.]).unwrap();
        assert_eq!(d.mean, offset + 1.);
        assert!((d.sample_sd.unwrap() - 2.).abs() < 1e-12);
        assert!((d.monte_carlo_se.unwrap() - 2. / 3_f64.sqrt()).abs() < 1e-12);
    }
    assert_eq!(summarize(&[1e16, 3.0, -1e16]).unwrap().mean, 1.);
    assert_eq!(summarize(&[1e16, -1e16, 3.0]).unwrap().mean, 1.);
    let one = summarize(&[0.]).unwrap();
    assert!(one.monte_carlo_se.is_none() && one.sample_sd.is_none());
    assert_eq!(summarize(&[2., 2., 2.]).unwrap().monte_carlo_se, Some(0.));
    let d = summarize(&[-1e-13, 1e-13]).unwrap();
    assert_eq!(d.within_tolerance, 2);
    assert!(d.monte_carlo_se.unwrap() > 0.);
    assert!(summarize(&[]).is_err());
    assert!(summarize(&[0., f64::NAN]).is_err());
}
