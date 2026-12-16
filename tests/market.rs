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
