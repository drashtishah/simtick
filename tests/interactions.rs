//! Combinations small enough to enumerate, including every interaction on this grid.
use simtick::{
    backtest::{Expr, SectorSelection, Strategy, Weighting, run},
    generator::{Market, generate},
    scenario::Scenario,
    units::{BasisPoints, PortfolioWeight},
};

fn scenario() -> Scenario {
    serde_json::from_str(include_str!("../scenarios/carbon.json")).unwrap()
}

fn check_pair(original: &Market, requoted: &Market, rule: &Strategy) {
    let path = run(original, rule).unwrap();
    assert_eq!(path, run(requoted, rule).unwrap(), "{rule:?}");

    for row in &path.records {
        let m = row.month;
        // Schedule the observations forward, independently of the engine's subtraction.
        let due = (0..=m)
            .find(|t| t + rule.signal_lag_months == m && m.is_multiple_of(rule.rebalance_months));
        let signal = if m == 0 { Some(0) } else { due };
        assert_eq!(row.signal_month, signal, "month {m}, {rule:?}");
        assert_eq!(row.rebalanced, signal.is_some());
        let buys = row.trades.values().filter(|x| **x > 0.).sum::<f64>();
        let fee = row.pre_nav.value() * rule.cost_bps.value() / 10_000. * buys;
        assert!(
            (row.cost.value() - fee).abs() < 1e-14,
            "month {m}, {rule:?}"
        );
        assert!((row.nav.value() - (row.pre_nav.value() - fee)).abs() < 1e-13);
        assert!((row.weights.values().map(|w| w.value()).sum::<f64>() - 1.).abs() < 1e-12);

        if let Some(t) = signal {
            let stocks = &original.frames[t as usize].stocks;
            let mut ranking = Vec::new();
            for s in stocks {
                let expected = match rule.weighting {
                    Weighting::Market => s.equity_value,
                    Weighting::Equal => 1.,
                    Weighting::Score(_) | Weighting::Sector(_) => s.earnings / s.revenue,
                };
                ranking.push((&s.id, expected));
                assert!(
                    (row.scores[&s.id] / expected - 1.).abs() < 1e-13,
                    "month {m}, {}, {rule:?}",
                    s.id
                );
            }
            let held = row.weights.values().filter(|w| w.value() > 0.).count();
            assert_eq!(held, rule.top_k.unwrap_or(stocks.len()));
            // No near ties straddle the cutoff in this fixture. Equal scores
            // break by ID. A wrong pair can satisfy both the cap and budget.
            ranking.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
            for (id, _) in &ranking[..held] {
                assert!(
                    row.weights[*id].value() > 0.,
                    "missing {id}, month {m}, {rule:?}"
                );
            }
            assert!(
                row.weights
                    .values()
                    .all(|&w| w <= rule.cap.unwrap_or(PortfolioWeight::new(1.)))
            );
        } else {
            assert_eq!(row.weights, row.pre_weights);
            assert!(row.trades.is_empty());
        }
    }
}

#[test]
fn lag_fees_and_selection_are_invariant_to_share_units() {
    let mut model = scenario();
    let original = generate(&model, 7).unwrap();
    model
        .companies
        .iter_mut()
        .find(|c| c.id == "kiln")
        .unwrap()
        .shares *= 2.;
    let requoted = generate(&model, 7).unwrap();
    let mut restored = requoted.clone();
    for frame in &mut restored.frames {
        let s = frame.stocks.iter_mut().find(|s| s.id == "kiln").unwrap();
        s.price *= 2.;
        s.shares /= 2.;
    }
    assert_eq!(restored, original);

    let margin = Expr::Div(Box::new([Expr::Earnings, Expr::Revenue]));
    let mut cases = 0;
    for weighting in [
        Weighting::Equal,
        Weighting::Market,
        Weighting::Score(margin.clone()),
        Weighting::Sector(SectorSelection {
            budgets: [
                ("materials".to_owned(), PortfolioWeight::new(0.6)),
                ("apparel".to_owned(), PortfolioWeight::new(0.4)),
            ]
            .into(),
            score: margin,
            top_per_sector: None,
        }),
    ] {
        for top_k in [None, Some(2)] {
            for cap in [None, Some(PortfolioWeight::new(0.5))] {
                if matches!(weighting, Weighting::Sector(_)) && (top_k.is_some() || cap.is_some()) {
                    continue;
                }
                for signal_lag_months in [0, 1, 3] {
                    for rebalance_months in [1, 2] {
                        for cost_bps in [0., 125.] {
                            let rule = Strategy {
                                weighting: weighting.clone(),
                                top_k,
                                cap,
                                signal_lag_months,
                                rebalance_months,
                                cost_bps: BasisPoints::new(cost_bps),
                            };
                            check_pair(&original, &requoted, &rule);
                            cases += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(cases, 156);
    // Negative control. A raw-price strategy *should* respond to the new quote.
    let price_rule = Strategy {
        weighting: Weighting::Score(Expr::Price),
        ..Default::default()
    };
    let kiln = |market| run(market, &price_rule).unwrap().records[0].weights["kiln"];
    assert!(kiln(&requoted) < kiln(&original));
}

#[test]
fn a_fixed_history_agrees_with_the_intel_mac_reference_within_rounding() {
    // Simtick 0.2.1, 297223c, Rust 1.93.0. Detect drift across builds and OSes.
    let market = generate(&scenario(), 7).unwrap();
    let july = &market.frames[7];
    assert!((july.market_shock - 0.0047764576362609055).abs() < 1e-14);
    let kiln = july.stocks.iter().find(|s| s.id == "kiln").unwrap();
    assert!((kiln.price - 21.825151043850248).abs() < 1e-11);
    let delayed = Strategy {
        signal_lag_months: 1,
        weighting: Weighting::Score(Expr::Div(Box::new([Expr::Earnings, Expr::Revenue]))),
        ..Default::default()
    };
    let rows = run(&market, &delayed).unwrap().records;
    assert_eq!(rows[7].signal_month, Some(6));
    assert!((rows[12].nav.value() - 0.9470299730815152).abs() < 1e-12);
}
