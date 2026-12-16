use serde_json::json;
use simtick::{
    analysis::{Metric, compare, summarize},
    backtest::{Strategy, run},
    experiment::{Comparison, PhaseField, Plan, StrategyField},
    generator::generate,
    units::{BasisPoints, Nav, PortfolioWeight},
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
            field: StrategyField::Cap,
            variant: Strategy {
                cap: Some(PortfolioWeight::new(0.4)),
                ..Default::default()
            },
        },
    }
}

#[test]
fn rule_schema_covers_every_resolved_setting() {
    let schema = json!(schemars::schema_for!(Plan));
    let strategy = &schema["$defs"]["Strategy"]["properties"];
    assert_eq!(strategy["cap"]["type"], json!(["number", "null"]));
    assert_eq!(strategy["cost_bps"]["type"], "number");
    let names = schema["$defs"]["StrategyField"]["enum"].as_array().unwrap();
    let defaults = json!(Strategy::default());
    let settings = defaults.as_object().unwrap();
    assert_eq!(names.len(), settings.len());
    for key in settings.keys() {
        assert!(names.contains(&json!(key)), "missing {key}");
    }
}

#[test]
fn every_rule_field_round_trips_and_identifies_its_change() {
    for (key, value) in [
        ("weighting", json!("equal")),
        ("top_k", json!(2)),
        ("cap", json!(0.4)),
        ("rebalance_months", json!(3)),
        ("signal_lag_months", json!(1)),
        ("cost_bps", json!(25.0)),
    ] {
        let mut input = json!(plan());
        input["comparison"]["field"] = json!(key);
        input["comparison"]["variant"] = input["control"].clone();
        input["comparison"]["variant"][key] = value.clone();
        let parsed: Plan = serde_json::from_value(input.clone()).unwrap();
        assert_eq!(json!(parsed), input);
        assert_eq!(
            parsed.validate().unwrap().change,
            json!({"kind":"rule","field":key,"control":input["control"][key],"variant":value})
        );
    }
}

#[test]
fn unknown_or_non_string_rule_field_fails_during_parsing() {
    let mut input = json!(plan());
    input["comparison"]["field"] = json!("caps");
    let error = serde_json::from_value::<Plan>(input.clone()).unwrap_err();
    assert!(error.to_string().contains("caps"));
    input["comparison"]["field"] = json!({"cap": null});
    assert!(serde_json::from_value::<Plan>(input).is_err());
}

#[test]
fn only_one_declared_rule_can_differ() {
    let mut p = plan();
    assert!(p.validate().unwrap().alternative.is_none());
    for altered in [
        Strategy::default(),
        Strategy {
            cap: Some(PortfolioWeight::new(0.4)),
            cost_bps: BasisPoints::new(5.),
            ..Default::default()
        },
        Strategy {
            top_k: Some(2),
            ..Default::default()
        },
    ] {
        p.comparison = Comparison::Rule {
            field: StrategyField::Cap,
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
        assert!(phase.control.net_return.value().abs() < 1e-12);
        assert!(phase.variant.turnover.value() < 1e-12);
    }
}

#[test]
fn paired_growth_reconciles_phases_during_a_continuing_fall() {
    let mut p = plan();
    p.primary = Metric::NetReturn;
    p.control.cost_bps = BasisPoints::new(25.);
    p.control.signal_lag_months = 1;
    p.control.rebalance_months = 2;
    // Extend the selloff into the final phase, with a milder fall in the variant.
    p.scenario.phases[2].monthly_growth = -0.10;
    p.comparison = Comparison::Scenario {
        field: PhaseField::MonthlyGrowth,
        values: vec![0.025, -0.08, -0.06],
    };
    let design = p.validate().unwrap();
    let seed = p.seeds[0];
    let a = generate(&p.scenario, seed).unwrap();
    let b = generate(&design.alternative.unwrap(), seed).unwrap();
    assert_eq!(a.frames[..=8], b.frames[..=8]);
    for (x, y) in a.frames[9..].iter().zip(&b.frames[9..]) {
        assert_eq!(x.market_shock, y.market_shock);
        for (s, t) in x.stocks.iter().zip(&y.stocks) {
            assert_eq!(s.sector_shock, t.sector_shock);
            assert_eq!(s.company_shock, t.company_shock);
            assert!(t.revenue > s.revenue);
        }
    }

    let control = run(&a, &p.control).unwrap();
    let variant = run(&b, &design.strategy).unwrap();
    let pair = compare(seed, &p.scenario, p.primary, &control, &variant).unwrap();
    assert!(pair.overall.primary_delta > 0.);
    for (path, overall, phases) in [
        (
            &control,
            &pair.overall.control,
            pair.phases.iter().map(|p| &p.control).collect::<Vec<_>>(),
        ),
        (
            &variant,
            &pair.overall.variant,
            pair.phases.iter().map(|p| &p.variant).collect::<Vec<_>>(),
        ),
    ] {
        assert_eq!(path.records[8].signal_month, Some(7));
        assert_eq!(path.records[9].signal_month, None);
        assert!(path.records[7].nav > path.records[8].nav);
        assert!(path.records[8].nav > path.records[9].nav);
        assert!(overall.fees.value() > 0. && overall.turnover.value() > 0.);
        let compounded = phases
            .iter()
            .map(|m| 1. + m.net_return.value())
            .product::<f64>();
        assert!((compounded - 1. - overall.net_return.value()).abs() < 1e-12);
        assert!(
            (phases.iter().map(|m| m.fees.value()).sum::<f64>() - overall.fees.value()).abs()
                < 1e-12
        );
        assert!(
            (phases.iter().map(|m| m.turnover.value()).sum::<f64>() - overall.turnover.value())
                .abs()
                < 1e-12
        );

        // Enumerate every earlier close and later trough within each interval.
        assert_eq!(phases.len(), 3);
        for (m, range) in phases
            .into_iter()
            .chain([overall])
            .zip([0..=6, 6..=8, 8..=12, 0..=12])
        {
            let rows = &path.records[range];
            // The opening close already includes any fee charged by the previous phase.
            let fees: f64 = rows[1..].iter().map(|r| r.cost.value()).sum();
            let turnover: f64 = rows[1..].iter().map(|r| r.turnover.value()).sum();
            assert!((m.fees.value() - fees).abs() < 1e-12);
            assert!((m.turnover.value() - turnover).abs() < 1e-12);
            let mut worst = 0.0_f64;
            for (i, high) in rows.iter().enumerate() {
                for low in &rows[i + 1..] {
                    worst = worst.max((high.nav.value() - low.nav.value()) / high.nav.value());
                }
            }
            assert!((m.max_drawdown - worst).abs() < 1e-12);
        }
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
        control.cost_bps = BasisPoints::new(0.);
        let mut variant = control.clone();
        variant.cap = Some(PortfolioWeight::new(0.4));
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
    b.records[1].nav = Nav::new(f64::NAN);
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

#[test]
fn averaging_must_preserve_cancellation_and_representable_extremes() {
    let almost_zero = summarize(&[1e16, -9999999999999998., -2.25]).unwrap();
    assert_eq!(almost_zero.mean, -1. / 12.);
    assert_eq!(summarize(&[1e-323; 3]).unwrap().mean, 1e-323);
    let huge = summarize(&[1e308, -1e308]).unwrap();
    assert_eq!(huge.mean, 0.);
    assert!((huge.monte_carlo_se.unwrap() / 1e308 - 1.).abs() < 1e-14);
}

#[test]
fn an_unresolved_carbon_effect_cannot_be_reported_as_a_win() {
    for (months, growth, charge) in [(360, 0.1, 50.), (300, 0.03, 0.)] {
        let mut s = plan().scenario;
        s.phases[2].months = months;
        s.phases[2].monthly_growth = growth;
        s.phases[2].carbon_price = charge;
        let mut baseline = s.clone();
        for phase in &mut baseline.phases {
            phase.carbon_price = 0.;
        }
        let history =
            |scenario| run(&generate(scenario, 5).unwrap(), &Strategy::default()).unwrap();
        let a = history(&baseline);
        let b = history(&s);
        let result = compare(5, &s, Metric::NetReturn, &a, &b);
        assert_eq!(result.unwrap_err().code, "analysis_precision");
    }
}

#[test]
fn a_phase_cannot_report_total_loss_with_a_positive_close() {
    let mut s = plan().scenario;
    s.companies.truncate(1);
    s.noise.market = 0.;
    s.noise.sector = 0.;
    s.noise.company = 0.;
    s.phases.truncate(2);
    for (phase, g) in s.phases.iter_mut().zip([1., -0.5]) {
        phase.monthly_growth = g;
        phase.carbon_price = 0.;
        phase.months = 60;
    }
    let history = run(&generate(&s, 7).unwrap(), &Strategy::default()).unwrap();
    assert_eq!(history.records[120].nav.value(), 1.);
    assert_eq!(
        compare(7, &s, Metric::MeanHhi, &history, &history)
            .unwrap_err()
            .code,
        "analysis_precision"
    );
}

#[test]
fn long_shared_history_can_precede_a_resolved_treatment() {
    let mut s = plan().scenario;
    s.noise.market = 0.;
    s.noise.sector = 0.;
    s.noise.company = 0.;
    s.phases[0].months = 240;
    s.phases[0].monthly_growth = 0.006;
    let mut baseline = s.clone();
    for phase in &mut baseline.phases {
        phase.carbon_price = 0.;
    }
    let history = |scenario| run(&generate(scenario, 7).unwrap(), &Strategy::default()).unwrap();
    let pair = compare(7, &s, Metric::NetReturn, &history(&baseline), &history(&s)).unwrap();
    assert_eq!(pair.phases[0].primary_delta, 0.);
    assert!((pair.overall.primary_delta + 675_000. / 42_000_000.).abs() < 1e-12);
    assert_eq!(summarize(&[0.1; 3]).unwrap().mean, 0.1);
    assert_eq!(summarize(&[1e200, -1e200, 3e-200]).unwrap().mean, 1e-200);
}

#[test]
fn scenario_field_must_also_be_a_string() {
    let mut input = json!(plan());
    input["comparison"] =
        json!({"kind":"scenario","field":{"carbon_price":null},"values":[0.,0.,0.]});
    assert!(serde_json::from_value::<Plan>(input).is_err());
}
