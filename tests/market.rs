use simtick::{generator::generate, scenario::Scenario};

fn example() -> Scenario {
    serde_json::from_str(include_str!("../scenarios/carbon.json")).unwrap()
}

#[test]
fn annual_charge_is_capitalized_once() {
    let mut s = example();
    s.noise.market = 0.0;
    s.noise.company = 0.0;
    s.noise.sector = 0.0;
    for phase in &mut s.phases {
        phase.monthly_growth = 0.0;
    }
    let frames = generate(&s, 1).unwrap().frames;
    assert_eq!(frames.len(), 13);
    assert_eq!(frames[6].stocks[0].price, 24.0);
    let charged = &frames[7].stocks;
    assert_eq!(charged[0].carbon_cost, 40_000.0);
    assert_eq!(charged[0].earnings, 1_960_000.0);
    assert_eq!(charged[0].equity_value, 23_520_000.0);
    assert_eq!(charged[0].price, 23.52);
    assert!((charged[1].carbon_cost - 10_000.0).abs() < 1e-9);
    assert_eq!(charged[1].price, 11.76);
    assert_eq!(charged, &frames[12].stocks);
}

#[test]
fn paired_worlds_keep_draws_aligned_when_membership_changes() {
    let mut s = example();
    let original = generate(&s, 42).unwrap();
    assert_eq!(original, generate(&s, 42).unwrap());
    assert_ne!(original, generate(&s, 41).unwrap());
    s.companies.reverse();
    let mut extra = s.companies[0].clone();
    extra.id = "extra".into();
    extra.sector = "extra".into();
    s.companies.insert(0, extra);
    for phase in &mut s.phases {
        phase.carbon_price = 0.0;
    }
    let other = generate(&s, 42).unwrap();
    for (a, b) in original.frames.iter().zip(&other.frames) {
        assert_eq!(a.market_shock, b.market_shock);
        assert_eq!(a.stocks[0].sector_shock, a.stocks[1].sector_shock);
        for (x, y) in a.stocks.iter().zip(b.stocks.iter().rev()) {
            assert_eq!(x.id, y.id);
            assert_eq!(x.revenue, y.revenue);
            assert_eq!(x.company_shock, y.company_shock);
            assert_eq!(x.sector_shock, y.sector_shock);
            assert!(x.price <= y.price);
        }
    }
}

#[test]
fn seeded_draws_have_expected_scale_and_shared_variation() {
    let mut s = example();
    s.phases.truncate(1);
    s.phases[0].months = 10_000;
    s.phases[0].monthly_growth = 0.0;
    let result = generate(&s, 101).unwrap();
    // Log revenue growth has covariance market variance across sectors,
    // plus sector variance within sectors. All three factors have mean zero.
    let mut sums = [0.0; 4];
    for f in &result.frames[1..] {
        let growth =
            |i: usize| f.market_shock + f.stocks[i].sector_shock + f.stocks[i].company_shock;
        let x = growth(0);
        let prior = &result.frames[f.month as usize - 1];
        let realized = (f.stocks[0].revenue / prior.stocks[0].revenue).ln();
        assert!((realized - x).abs() < 1e-12);
        sums[0] += x;
        sums[1] += x * x;
        sums[2] += x * growth(1);
        sums[3] += x * growth(2);
    }
    let [mean, second, same, different] = sums.map(|x| x / 10_000.0);
    assert!(mean.abs() < 0.001);
    assert!((second - 0.000725).abs() < 0.00005);
    assert!((same - 0.000325).abs() < 0.00004);
    assert!((different - 0.000225).abs() < 0.00004);
}

#[test]
fn losses_are_visible_even_when_valuation_hits_floor() {
    let mut s = example();
    s.phases[0].carbon_price = 10_000.0;
    let result = generate(&s, 4).unwrap();
    let firm = &result.frames[1].stocks[0];
    assert!(firm.earnings < 0.0 && firm.floor_applied);
    assert_eq!(firm.price, 0.24);
}

#[test]
fn rejects_ambiguous_identities_and_bad_inputs() {
    let mut s = example();
    s.companies[1].id = s.companies[0].id.clone();
    assert_eq!(generate(&s, 0).unwrap_err().field, "companies[1].id");
    let mut s = example();
    s.phases[0].months = u32::MAX;
    assert!(generate(&s, 0).is_err());
    s.phases[0].months = 1;
    s.noise.market = f64::NAN;
    assert!(generate(&s, 0).is_err());
    s.noise.market = 0.0;
    s.companies[0].id = "a".repeat(97);
    assert_eq!(generate(&s, 0).unwrap_err().field, "companies[0].id");
    s.companies[0].id = "a".into();
    s.phases[0].monthly_growth = f64::MAX;
    assert!(generate(&s, 0).is_err());
}

#[test]
fn opening_and_phase_growth_are_visible_in_realized_sales() {
    let mut s = example();
    s.noise.market = 0.0;
    s.noise.sector = 0.0;
    s.noise.company = 0.0;
    let history = generate(&s, 7).unwrap();
    let opening = &history.frames[0];
    assert_eq!(opening.phase, "opening");
    assert_eq!(opening.month, 0);
    let mut revenue = s.companies[0].revenue;
    let mut month = 0;
    for phase in &s.phases {
        for _ in 0..phase.months {
            month += 1;
            let frame = &history.frames[month];
            revenue += revenue * phase.monthly_growth;
            assert_eq!(frame.phase, phase.name);
            assert_eq!(frame.month as usize, month);
            assert!((frame.stocks[0].revenue / revenue - 1.0).abs() < 1e-12);
        }
    }
}

#[test]
fn unexpected_charge_has_a_fixed_dollar_effect_above_the_floor() {
    let mut s = example();
    s.companies[2].pass_through = 1.0;
    for seed in [0, 7, 19, 42] {
        let charged = generate(&s, seed).unwrap();
        let mut baseline = s.clone();
        for p in &mut baseline.phases {
            p.carbon_price = 0.0;
        }
        let free = generate(&baseline, seed).unwrap();
        assert_eq!(charged.frames[..7], free.frames[..7]);
        for (a, b) in charged.frames.iter().zip(free.frames.iter()).skip(7) {
            for ((x, y), company) in a.stocks.iter().zip(&b.stocks).zip(&s.companies) {
                assert!(!x.floor_applied && !y.floor_applied);
                let gap = company.tonnes * 50. * (1. - company.pass_through) * company.pe
                    / company.shares;
                assert!((y.price - x.price - gap).abs() < 1e-12);
            }
        }
    }
}

#[test]
fn break_even_cannot_create_a_positive_holding() {
    use simtick::backtest::{Strategy, run};
    let mut s = example();
    s.companies.retain(|c| c.id == "forge" || c.id == "thread");
    s.noise.market = 0.;
    s.noise.sector = 0.;
    s.noise.company = 0.;
    s.phases.truncate(2);
    for phase in &mut s.phases {
        phase.monthly_growth = 0.;
        phase.months = 1;
        phase.carbon_price = 0.;
    }
    let rule: Strategy = serde_json::from_str(
        r#"{"weighting":{"score":{"div":["earnings","revenue"]}},"cap":0.5,"cost_bps":0}"#,
    )
    .unwrap();
    // A high pass-through fraction magnifies its decimal input error.
    s.companies[0].tonnes = 800_000.;
    s.companies[0].pass_through = 0.9875;
    s.phases[0].carbon_price = 50.;
    let m = generate(&s, 7).unwrap();
    assert_eq!(m.frames[1].stocks[0].earnings, 0.);
    assert!(run(&m, &rule).is_err());
    s.companies[0].tonnes = 1000.;
    s.companies[0].pass_through = 0.8;
    for (rate, profit) in [(2500., 0.), (2499.99, 2.), (2500.01, -2.)] {
        s.phases[0].carbon_price = rate;
        let market = generate(&s, 7).unwrap();
        let forge = &market.frames[1].stocks[0];
        if profit == 0. {
            assert_eq!(forge.earnings, 0.);
        }
        assert!((forge.earnings - profit).abs() < 1e-8);
        let result = run(&market, &rule);
        if profit > 0. {
            assert_eq!(result.unwrap().records[1].weights["forge"].value(), 0.5);
        } else {
            assert!(result.unwrap_err().message.contains("Only 1 eligible"));
        }
    }
}

#[test]
fn equality_at_the_floor_does_not_raise_a_warning() {
    let mut s = example();
    s.noise.market = 0.;
    s.noise.sector = 0.;
    s.noise.company = 0.;
    s.companies[0].revenue = 1200.;
    s.companies[0].tonnes = 1.;
    s.phases[0].monthly_growth = 0.;
    for (rate, expected) in [(297., false), (296.99, false), (297.01, true)] {
        s.phases[0].carbon_price = rate;
        let market = generate(&s, 7).unwrap();
        let kiln = &market.frames[1].stocks[0];
        assert_eq!(kiln.floor_applied, expected);
        assert!(kiln.equity_value >= 28.8);
    }
}

#[test]
fn the_same_price_can_hide_a_sales_loss_or_a_carbon_bill() {
    let mut s = example();
    s.noise.market = 0.;
    s.noise.sector = 0.;
    s.noise.company = 0.;
    s.phases.truncate(1);
    s.phases[0].months = 1;
    // (monthly sales growth, dollars/tonne, annual sales, absorbed bill,
    //  Kiln price, Thread price). Thread emits no carbon.
    for (growth, rate, sales, cost, kiln_price, thread_price) in [
        (0., 0., 10_000_000., 0., 24., 10.),
        (-0.02, 0., 9_800_000., 0., 23.52, 9.8),
        (0., 50., 10_000_000., 40_000., 23.52, 10.),
        (-0.02, 50., 9_800_000., 40_000., 23.04, 9.8),
    ] {
        s.phases[0].monthly_growth = growth;
        s.phases[0].carbon_price = rate;
        let history = generate(&s, 7).unwrap();
        let stocks = &history.frames[1].stocks;
        let kiln = stocks.iter().find(|s| s.id == "kiln").unwrap();
        let thread = stocks.iter().find(|s| s.id == "thread").unwrap();
        assert_eq!((kiln.revenue, kiln.carbon_cost), (sales, cost));
        assert!(!kiln.floor_applied && !thread.floor_applied);
        assert!((kiln.price - kiln_price).abs() < 1e-12);
        assert!((thread.price - thread_price).abs() < 1e-12);
    }
}

#[test]
fn reciprocal_growth_cannot_buy_a_break_even_company() {
    use simtick::backtest::{Strategy, run};
    let mut s = example();
    s.companies
        .retain(|c| matches!(c.id.as_str(), "kiln" | "thread"));
    s.noise.market = 0.;
    s.noise.sector = 0.;
    s.noise.company = 0.;
    let strategy: Strategy =
        serde_json::from_str(r#"{"weighting":{"score":"earnings"},"cap":0.5,"cost_bps":0}"#)
            .unwrap();
    // 1.024 = 128/125, followed by 125/128 for just as long.
    s.phases[0].monthly_growth = 0.024;
    s.phases[1].monthly_growth = -0.0234375;
    s.phases[1].carbon_price = 0.;
    s.phases[2].months = 2;
    s.phases[2].monthly_growth = 0.;
    for n in [90, 900] {
        s.phases[0].months = n;
        s.phases[1].months = n;
        // Kiln absorbs the bill on 800 tonnes. One cent changes profit by $8.
        for (tax, expected) in [
            (2500., 0.),
            (2499.99, 8.),
            (2500.01, -8.),
            (2500. - 1e-10, 8e-8),
        ] {
            s.phases[2].carbon_price = tax;
            let market = generate(&s, 7).unwrap();
            let first_tax = 2 * n as usize + 1;
            let kiln = &market.frames[first_tax].stocks[0];
            assert_eq!(kiln.price, 0.24);
            if expected == 0. {
                assert_eq!(kiln.earnings, 0.);
            }
            assert!((kiln.earnings - expected).abs() < 3e-9);
            let account = run(&market, &strategy);
            if expected > 0. {
                assert_eq!(
                    account.unwrap().records[first_tax].weights["kiln"].value(),
                    0.5
                );
            } else {
                assert!(account.unwrap_err().message.contains("Only 1 eligible"));
            }
        }
    }
}

#[test]
fn small_sales_gains_survive_a_phase_boundary() {
    let mut s = example();
    s.noise.market = 0.;
    s.noise.sector = 0.;
    s.noise.company = 0.;
    s.phases.truncate(2);
    for phase in &mut s.phases {
        phase.months = 8;
        phase.monthly_growth = 2.0_f64.powi(-54);
        phase.carbon_price = 0.;
    }
    let market = generate(&s, 7).unwrap();
    // 16 steps at 2^-54 add about 8.88e-9 dollars per $10m. A rounded
    // growth factor of one would erase every step.
    assert_eq!(market.frames[16].stocks[0].revenue, 10_000_000.000_000_01);
}

#[test]
fn uncertain_parsed_rates_do_not_turn_into_positive_scores() {
    let mut s = example();
    s.companies.truncate(1);
    s.noise.market = 0.;
    s.noise.sector = 0.;
    s.noise.company = 0.;
    // Decimal factors 32/25 and 25/32 are reciprocal, but binary 0.28
    // stores a slightly higher rate. Repeating it amplifies that difference.
    for (phase, (months, growth, tax)) in
        s.phases
            .iter_mut()
            .zip([(90, 0.28, 0.), (90, -0.21875, 0.), (1, 0., 2500.)])
    {
        phase.months = months;
        phase.monthly_growth = growth;
        phase.carbon_price = tax;
    }
    let error = generate(&s, 7).unwrap_err();
    assert_eq!(error.code, "growth_precision");
    assert_eq!(error.field, "month[181].kiln");
    for phase in &mut s.phases {
        let growth = std::mem::take(&mut phase.monthly_growth);
        phase.sector_growth.insert("materials".into(), growth);
    }
    assert_eq!(generate(&s, 7).unwrap_err().code, "growth_precision");
    s.phases[2].carbon_price = 2499.99;
    let m = generate(&s, 7).unwrap();
    assert!((m.frames[181].stocks[0].earnings - 8.).abs() < 1e-7);
}

#[test]
fn growth_precision_covers_the_wider_step_below_negative_half() {
    let mut s = example();
    s.companies.truncate(1);
    s.companies[0].revenue *= 2.0_f64.powi(30);
    s.noise.market = 0.;
    s.noise.sector = 0.;
    s.noise.company = 0.;
    s.phases.truncate(2);
    s.phases[0].months = 30;
    s.phases[0].monthly_growth = -0.5;
    s.phases[1].months = 1;
    s.phases[1].monthly_growth = 0.;
    s.phases[1].carbon_price = 2499.999999999994;
    // -0.50000000000000005 also rounds to -0.5, yet the decimal path
    // ends with a loss. The binary path has a $4.66e-9 annual profit.
    assert_eq!(generate(&s, 7).unwrap_err().code, "growth_precision");
}

#[test]
fn noise_that_rounds_to_a_unit_multiplier_preserves_sales_and_eligibility() {
    let mut s = example();
    s.noise.market = 0.;
    s.noise.sector = 0.;
    s.noise.company = 0.;
    for (phase, (months, growth, tax)) in
        s.phases
            .iter_mut()
            .zip([(90, 0.024, 0.), (90, -0.0234375, 0.), (1, 0., 2500.)])
    {
        phase.months = months;
        phase.monthly_growth = growth;
        phase.carbon_price = tax;
    }
    let flat = generate(&s, 7).unwrap();
    s.noise.market = 1e-30;
    let tiny = generate(&s, 7).unwrap();
    assert_ne!(tiny.frames[1].market_shock, 0.);
    for (a, b) in flat.frames.iter().zip(&tiny.frames) {
        assert_eq!(b.market_shock.exp(), 1.);
        assert_eq!(a.stocks, b.stocks);
    }
    assert_eq!(tiny.frames[181].stocks[0].earnings, 0.);
}

#[test]
fn sector_growth_replaces_the_trend_and_preserves_draws_and_levels() {
    let mut input = serde_json::json!(example());
    input["phases"] = serde_json::json!([
        {"name":"dip","months":2,"monthly_growth":-0.02,"sector_growth":{"materials":0.0},"carbon_price":0},
        {"name":"recovery","months":1,"monthly_growth":0.1,"carbon_price":0}
    ]);
    let mut changed: Scenario = serde_json::from_value(input.clone()).unwrap();
    input["phases"][0]
        .as_object_mut()
        .unwrap()
        .remove("sector_growth");
    let base = generate(&serde_json::from_value(input).unwrap(), 7).unwrap();
    let treatment = generate(&changed, 7).unwrap();
    for (a, b) in base.frames.iter().zip(&treatment.frames) {
        assert_eq!(a.market_shock, b.market_shock);
        assert_eq!(a.stocks[2..], b.stocks[2..]);
        for (x, y) in a.stocks.iter().zip(&b.stocks) {
            assert_eq!(x.company_shock, y.company_shock);
            assert_eq!(x.sector_shock, y.sector_shock);
        }
    }
    changed.noise = serde_json::from_str(r#"{"market":0,"sector":0,"company":0}"#).unwrap();
    let path = generate(&changed, 7).unwrap();
    assert_eq!(path.frames[1].stocks[3].revenue, 2_940_000.);
    assert_eq!(path.frames[2].stocks[0].revenue, 10_000_000.);
    assert_eq!(path.frames[3].stocks[0].revenue, 11_000_000.);
    assert_eq!(path.frames[3].stocks[1].revenue, 5_500_000.);
}

#[test]
fn duplicate_sector_growth_is_ambiguous() {
    let input = r#"{"name":"dip","months":1,"monthly_growth":0,"carbon_price":0,"sector_growth":{"a":0,"a":0.1}}"#;
    assert!(serde_json::from_str::<simtick::scenario::Phase>(input).is_err());
}

#[test]
fn switching_noise_preserves_the_month_and_source_of_every_draw() {
    let mut input = serde_json::json!(example());
    let ordinary = generate(&example(), 7).unwrap();
    input["phases"][0]["noise"] = serde_json::json!({"market":0,"sector":0,"company":0});
    input["phases"][1]["noise"] = serde_json::json!({"market":0.03,"sector":0.04,"company":0});
    let changed = generate(&serde_json::from_value(input).unwrap(), 7).unwrap();
    for (a, b) in ordinary.frames.iter().zip(&changed.frames) {
        let (m, s, c) = match a.month {
            0..=6 => (0., 0., 0.),
            7..=8 => (2., 4., 0.),
            _ => (1., 1., 1.),
        };
        assert_eq!(b.market_shock, a.market_shock * m);
        assert_eq!(b.stocks[0].sector_shock, b.stocks[1].sector_shock);
        for (x, y) in a.stocks.iter().zip(&b.stocks) {
            assert_eq!(y.sector_shock, x.sector_shock * s);
            assert_eq!(y.company_shock, x.company_shock * c);
        }
    }
}
