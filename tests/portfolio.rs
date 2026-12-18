use proptest::prelude::*;
use serde_json::json;
use simtick::{
    backtest::{Expr, Strategy, Weighting, run},
    generator::{Frame, Market, Stock},
    units::{BasisPoints, PortfolioWeight},
};

fn history(prices: &[&[f64]]) -> Market {
    Market {
        frames: prices
            .iter()
            .enumerate()
            .map(|(month, row)| Frame {
                month: month as u32,
                stocks: row
                    .iter()
                    .enumerate()
                    .map(|(i, &price)| Stock {
                        id: format!("S{i}"),
                        price,
                        shares: 1.0,
                        ..Stock::default()
                    })
                    .collect(),
                ..Frame::default()
            })
            .collect(),
    }
}

fn close(x: f64, y: f64) {
    assert!((x - y).abs() < 1e-12, "{x} differs from {y}");
}

#[test]
fn drift_then_rebalance_at_the_last_close() {
    let market = history(&[&[1., 1.], &[2., 1.], &[3., 1.]]);
    let strategy = Strategy {
        weighting: Weighting::Equal,
        rebalance_months: 2,
        cost_bps: BasisPoints::new(100.),
        cap: Some(PortfolioWeight::new(0.6)),
        ..Strategy::default()
    };
    let rows = run(&market, &strategy).unwrap().records;
    assert_eq!(rows.len(), 3);
    assert!(rows[0].trades.is_empty());
    close(rows[0].cost.value(), 0.);
    close(rows[0].nav.value(), 1.);
    assert!(!rows[1].rebalanced);
    assert!(rows[1].targets.is_empty());
    close(rows[1].nav.value(), 1.5);
    close(rows[1].weights["S0"].value(), 2. / 3.);
    close(rows[1].turnover.value(), 0.);
    let last = &rows[2];
    assert!(last.rebalanced);
    close(last.pre_nav.value(), 2.);
    close(last.pre_weights["S0"].value(), 0.75);
    close(last.trades["S0"], -0.25);
    close(last.trades["S1"], 0.25);
    close(last.turnover.value(), 0.25);
    close(last.cost.value(), 0.005);
    close(last.nav.value(), 1.995);
    close(last.weights["S0"].value(), 0.5);
}

// See docs/research/indexmetrics.md for the matching annualized figures.
#[test]
fn quarterly_reviews_keep_period_totals_separate_from_annual_rates() {
    use simtick::{
        analysis::{Metric, compare},
        scenario::Scenario,
    };

    // Use only the phase calendar. Prices below fix the path by hand.
    let mut calendar: Scenario =
        serde_json::from_str(include_str!("../scenarios/carbon.json")).unwrap();
    calendar.phases.truncate(2);
    calendar.phases[0].months = 2;
    calendar.phases[1].months = 4;
    let market = history(&[
        &[20., 20.],
        &[60., 20.],
        &[60., 20.],
        &[15., 45.],
        &[12., 36.],
        &[12., 36.],
        &[12., 36.],
    ]);
    let quarterly = Strategy {
        weighting: Weighting::Equal,
        rebalance_months: 3,
        cost_bps: BasisPoints::new(0.),
        ..Strategy::default()
    };
    let free = run(&market, &quarterly).unwrap();
    // Selling a quarter and buying a quarter costs 25 bps on each side.
    let charged = run(
        &market,
        &Strategy {
            cost_bps: BasisPoints::new(50.),
            ..quarterly
        },
    )
    .unwrap();
    let reviews: Vec<_> = charged.records[1..]
        .iter()
        .filter(|r| r.rebalanced)
        .collect();
    assert_eq!(reviews.iter().map(|r| r.month).collect::<Vec<_>>(), [3, 6]);
    // The stocks swap ranks at the review. Using last month's prices reverses the trade.
    close(reviews[0].trades["S0"], 0.25);
    close(reviews[0].turnover.value(), 0.25);
    close(reviews[1].turnover.value(), 0.0);

    let pair = compare(1, &calendar, Metric::NetReturn, &free, &charged).unwrap();
    let result = &pair.overall.variant;
    // The first review costs 0.001875 at NAV 1.5. Both stocks then lose 20%.
    close(result.turnover.value(), 0.25);
    close(result.fees.value(), 0.001875);
    close(result.net_return.value(), 0.1985);
    close(result.max_drawdown, 0.40075);
    close(pair.overall.primary_delta, -0.0015);
    // 50/50 enters four months and 75/25 enters two, one of each in phase one.
    close(result.mean_hhi, 13. / 24.);
    close(pair.phases[0].variant.mean_hhi, 9. / 16.);
}

#[test]
fn falling_prices_charge_the_fee_on_current_wealth() {
    let market = history(&[&[4., 4.], &[2., 4.], &[1., 4.]]);
    let strategy = Strategy {
        weighting: Weighting::Equal,
        rebalance_months: 2,
        cost_bps: BasisPoints::new(25.),
        ..Strategy::default()
    };
    let rows = run(&market, &strategy).unwrap().records;
    close(rows[1].nav.value(), 0.75);
    close(rows[1].weights["S0"].value(), 1. / 3.);
    let last = &rows[2];
    // Holdings of 0.125 and 0.5 imply 20% in S0 before the final trade.
    close(last.pre_nav.value(), 0.625);
    close(last.pre_weights["S0"].value(), 0.2);
    close(last.trades["S0"], 0.3);
    close(last.turnover.value(), 0.3);
    close(last.cost.value(), 0.00046875);
    close(last.nav.value(), 0.62453125);
    close(last.nav.value() / rows[1].nav.value() - 1., -803. / 4800.);
}

#[test]
fn reversing_market_rows_keeps_the_same_account_at_a_rounding_boundary() {
    // At this scale, summing holdings in input order can move NAV by one bit.
    let half_step = f64::EPSILON / 2.;
    let tiny = half_step * half_step;
    let mut market = history(&[&[1.; 4], &[4., 4. * half_step, 4. * tiny, 4. * tiny]]);
    let strategy = Strategy {
        weighting: Weighting::Equal,
        rebalance_months: 2,
        ..Default::default()
    };
    let original = run(&market, &strategy).unwrap();
    // The archived calculation sums in ascending ID order.
    assert_eq!(original.records[1].nav.value(), 1.0);
    for frame in &mut market.frames {
        frame.stocks.reverse();
    }
    assert_eq!(run(&market, &strategy).unwrap(), original);
}

#[test]
fn cap_can_force_a_second_cap() {
    let strategy = Strategy {
        cap: Some(PortfolioWeight::new(0.4)),
        ..Default::default()
    };
    let result = run(&history(&[&[80., 16., 3., 1.]]), &strategy).unwrap();
    let row = &result.records[0];
    assert_eq!(row.reasons["S1"], "capped");
    for (weight, expected) in row.weights.values().zip([0.4, 0.4, 0.15, 0.05]) {
        close(weight.value(), expected);
    }
}

#[test]
fn cap_feasibility_depends_on_the_selected_and_eligible_stocks() {
    let mut market = history(&[&[1.; 4]]);
    for (stock, earnings) in market.frames[0].stocks.iter_mut().zip([8., 2., 1., 0.]) {
        stock.earnings = earnings;
    }
    // Three slots at planning time, or four slots with only three positive scores.
    let third = 1.0_f64 / 3.0;
    for (top_k, field) in [(Some(3), "strategy.cap"), (None, "strategy.weighting")] {
        let mut rule = Strategy {
            weighting: Weighting::Score(Expr::Earnings),
            top_k,
            cap: Some(PortfolioWeight::new(third)),
            ..Strategy::default()
        };
        let book = run(&market, &rule).unwrap();
        let weights = &book.records[0].weights;
        for id in ["S0", "S1", "S2"] {
            close(weights[id].value(), third);
        }
        assert_eq!(weights["S3"].value(), 0.);

        rule.cap = Some(PortfolioWeight::new(third.next_down()));
        let error = run(&market, &rule).unwrap_err();
        assert_eq!(error.code, "invalid_strategy");
        assert_eq!(error.field, field);
    }
}

#[test]
fn custom_scores_exclude_losses_and_break_ties_by_id() {
    let strategy: Strategy = serde_json::from_value(json!({
        "weighting":{"score":{"div":["earnings", "market_cap"]}}, "top_k":1
    }))
    .unwrap();
    let mut market = history(&[&[3., 2., 1.], &[3., 2., 1.]]);
    for (row, earnings) in market.frames.iter_mut().zip([[3., 2., -1.], [-3., 2., 0.]]) {
        for (stock, amount) in row.stocks.iter_mut().zip(earnings) {
            stock.earnings = amount;
        }
        row.stocks.reverse();
    }
    let rows = run(&market, &strategy).unwrap().records;
    close(rows[0].weights["S0"].value(), 1.);
    assert_eq!(rows[0].reasons["S1"], "outside_top_k");
    assert_eq!(rows[0].reasons["S2"], "nonpositive");
    close(rows[1].turnover.value(), 1.);
    close(rows[1].nav.value(), 0.999);
    market.frames.pop();
    assert_eq!(run(&market, &strategy).unwrap().records[0], rows[0]);
}

#[test]
fn reject_unsafe_rules_and_malformed_history() {
    let market = history(&[&[1., 2.]]);
    for value in [
        json!({"cap":0.49}),
        json!({"cap":0.6,"top_k":1}),
        json!({"top_k":0}),
        json!({"rebalance_months":0}),
        json!({"cost_bps":10000}),
        json!({"weighting":{"score":"earnings"}}),
        json!({"weighting":{"score":{"div":["price",{"constant":0}]}}}),
    ] {
        let strategy: Strategy = serde_json::from_value(value).unwrap();
        assert!(run(&market, &strategy).is_err());
    }
    for value in [
        json!({"capp":1}),
        json!({"weighting":{"score":"future_return"}}),
    ] {
        assert!(serde_json::from_value::<Strategy>(value).is_err());
    }
    let mut bad = market;
    bad.frames[0].stocks[0].id = "S1".into();
    assert!(run(&bad, &Strategy::default()).is_err());
}

proptest! {
    #[test]
    fn capped_weights_fully_invest_and_keep_free_weights_proportional(prices in prop::collection::vec(0.01f64..1000., 2..40), extra in 0.0f64..1.) {
        let cap = (1.0 / prices.len() as f64 + extra).min(1.0);
        let strategy = Strategy {cap:Some(PortfolioWeight::new(cap)), ..Default::default()};
        let records = run(&history(&[&prices]), &strategy).unwrap().records;
        let weights = &records[0].weights;
        prop_assert!(weights.values().all(|w| w.value()>=0. && w.value()<=cap));
        prop_assert!((weights.values().map(|w| w.value()).sum::<f64>() - 1.0).abs() < 1e-12);

        // Each firm has one share. Below the cap, every dollar of market
        // value must receive the same portfolio weight, even after redistribution.
        let mut free_scale = None;
        for (i, price) in prices.iter().enumerate() {
            let weight = weights[&format!("S{i}")].value();
            if weight < cap {
                let scale = weight / price;
                let reference = *free_scale.get_or_insert(scale);
                prop_assert!((scale / reference - 1.0).abs() < 1e-12);
            }
        }
        if let Some(scale) = free_scale {
            for (i, price) in prices.iter().enumerate() {
                let expected = (scale * price).min(cap);
                let weight = weights[&format!("S{i}")].value();
                prop_assert!((weight - expected).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn market_portfolio_tracks_value_without_trading(a in 0.01f64..100., b in 0.01f64..100., c in 0.01f64..100.) {
        let mut market = history(&[&[a,b], &[c,b]]);
        for frame in &mut market.frames {
            frame.stocks[0].shares=2.;
        }
        let records = run(&market,&Strategy::default()).unwrap().records;
        prop_assert!(records[1].turnover.value()<1e-12);
        prop_assert!((records[1].nav.value()*(2.*a+b)/(2.*c+b)-1.).abs()<1e-12);
    }
}

#[test]
fn extreme_price_ranges_cannot_silently_remove_holdings() {
    let market = history(&[&[1e-200, 1e200], &[1e100, 1e-100]]);
    assert!(run(&market, &Strategy::default()).is_err());
    let equal = Strategy {
        weighting: Weighting::Equal,
        ..Default::default()
    };
    assert!(run(&market, &equal).is_err());
    let market = history(&[&[1e200, 1.0], &[1e-200, 1.]]);
    assert!(run(&market, &equal).is_err());
}

#[test]
fn a_signal_cannot_earn_an_earlier_return() {
    let mut market = history(&[&[1., 1.], &[2., 1.], &[2.2, 1.]]);
    for (i, frame) in market.frames.iter_mut().enumerate() {
        frame.stocks[0].earnings = if i == 0 { 1. } else { 3. };
        frame.stocks[1].earnings = 2.;
    }
    let mut s: Strategy =
        serde_json::from_value(json!({"weighting":{"score":"earnings"},"top_k":1,"cost_bps":0}))
            .unwrap();
    let now = run(&market, &s).unwrap();
    close(now.records[1].nav.value(), 1.);
    close(now.records[2].nav.value(), 1.1);
    s.signal_lag_months = 1;
    let late = run(&market, &s).unwrap();
    close(late.records[2].nav.value(), 1.);
    assert_eq!(late.records[2].signal_month, Some(1));
    close(late.records[2].weights["S0"].value(), 1.);
    market.frames[2].stocks[0].price = 22.;
    market.frames[2].stocks[0].earnings = -2.;
    assert_eq!(late, run(&market, &s).unwrap());
    s.signal_lag_months = 3;
    let holding = run(&market, &s).unwrap();
    assert!(!holding.records[1].rebalanced);
    assert_eq!(holding.records[2].signal_month, None);
}

#[test]
fn a_market_portfolio_preserves_units_across_the_full_history() {
    let s = serde_json::from_str(include_str!("../scenarios/carbon.json")).unwrap();
    let market = simtick::generator::generate(&s, 17).unwrap();
    let result = run(&market, &Strategy::default()).unwrap();
    let total = |f: &Frame| f.stocks.iter().map(|s| s.price * s.shares).sum::<f64>();
    for (record, frame) in result.records.iter().zip(&market.frames) {
        close(record.nav.value(), total(frame) / total(&market.frames[0]));
        close(record.turnover.value(), 0.);
    }
}

#[test]
fn identical_earnings_yields_do_not_trigger_switches() {
    let mut s: simtick::scenario::Scenario =
        serde_json::from_str(include_str!("../scenarios/carbon.json")).unwrap();
    s.companies.truncate(2);
    let rule: Strategy = serde_json::from_value(json!({
        "weighting":{"score":{"div":["earnings","market_cap"]}},"top_k":1
    }))
    .unwrap();
    for _ in 0..2 {
        let market = simtick::generator::generate(&s, 7).unwrap();
        for row in run(&market, &rule).unwrap().records {
            assert_eq!(row.weights["forge"].value(), 1.);
            assert_eq!(row.turnover.value(), 0.);
            assert_eq!(row.cost.value(), 0.);
        }
        s.companies.reverse();
    }
}

#[test]
fn ranking_groups_have_a_fixed_anchor_and_keep_original_scores() {
    let rule = Strategy {
        top_k: Some(1),
        ..Default::default()
    };
    let eps = f64::EPSILON;
    // Adjacent gaps are small, but the endpoints are too far apart for a tie.
    for scale in [1e-150, 1., 1e150] {
        let prices = [scale, (1. + 6. * eps) * scale, (1. + 12. * eps) * scale];
        let book = run(&history(&[&prices]), &rule).unwrap();
        assert_eq!(book.records[0].weights["S1"].value(), 1.);
        assert_eq!(book.records[0].scores["S2"], prices[2]);
    }
}

#[test]
fn tiny_but_normal_scores_survive_and_underflow_is_an_error() {
    for op in [
        json!({"mul":["price",{"constant":1e-300}]}),
        json!({"div":["price",{"constant":1e300}]}),
    ] {
        let rule: Strategy = serde_json::from_value(json!({"weighting":{"score":op}})).unwrap();
        let row = &run(&history(&[&[2., 1.]]), &rule).unwrap().records[0];
        close(row.weights["S0"].value(), 2. / 3.);
        for tiny in [1e-10, 1e-25] {
            assert!(run(&history(&[&[tiny, 1.]]), &rule).is_err());
        }
    }
}

#[test]
fn normal_holdings_can_underflow_when_converted_to_portfolio_weights() {
    let market = history(&[&[1., 1.], &[1e-155, 1e155]]);
    let strategy = Strategy {
        weighting: Weighting::Equal,
        rebalance_months: 2,
        ..Default::default()
    };
    // Both holdings are normal. Dividing by total value gives S0 about 1e-310.
    let error = run(&market, &strategy).unwrap_err();
    assert_eq!(error.code, "invalid_market");
    assert_eq!(error.field, "market.frames[1]");
    assert_eq!(error.message, "Holding underflow during normalization");
}

#[test]
fn decline_then_recovery_cannot_amplify_a_subnormal_holding() {
    let m = history(&[&[1e200, 1.], &[1.5e-123, 1.], &[1., 1.], &[1e200, 1.]]);
    let rule = Strategy {
        weighting: Weighting::Equal,
        rebalance_months: 4,
        cost_bps: BasisPoints::new(0.),
        ..Default::default()
    };
    assert_eq!(run(&m, &rule).unwrap_err().code, "invalid_market");
}

#[test]
fn identical_assets_do_not_create_a_winner() {
    let mut price = 1.;
    let rows: Vec<_> = (0..=120)
        .map(|_| {
            let row = vec![price; 100];
            price *= 1.025;
            row
        })
        .collect();
    let m = history(&rows.iter().map(Vec::as_slice).collect::<Vec<_>>());
    let mut rule = Strategy {
        weighting: Weighting::Equal,
        cost_bps: BasisPoints::new(0.),
        ..Default::default()
    };
    let end = |s: &Strategy| run(&m, s).unwrap().records[120].nav.value();
    let all = end(&rule);
    rule.top_k = Some(1);
    close(all, end(&rule));
}

#[test]
fn full_switch_respects_the_turnover_bound() {
    let mut m = history(&[&[1.; 18], &[1.; 18]]);
    for (i, s) in m.frames[1].stocks.iter_mut().enumerate() {
        s.price = if i < 9 { 0.02 } else { 1.0 };
    }
    for stock in &mut m.frames[0].stocks[..9] {
        stock.price = 2.0;
    }
    let rule = Strategy {
        top_k: Some(9),
        cost_bps: BasisPoints::new(10_000.0_f64.next_down()),
        ..Default::default()
    };
    for f in &mut m.frames {
        for (i, s) in f.stocks.iter_mut().enumerate() {
            s.id = format!("F{i:03}");
        }
    }
    let result = run(&m, &rule).unwrap();
    assert_eq!(result.records[1].turnover.value(), 1.);
    assert!(result.records[1].nav.value() > 0.);
}

#[test]
fn cutoff_ties_restore_raw_order_for_redistribution() {
    let prices = [1., 1. + 4. * f64::EPSILON, 1. + 7. * f64::EPSILON];
    let rule = Strategy {
        top_k: Some(2),
        cap: Some(PortfolioWeight::new(0.5)),
        ..Default::default()
    };
    let row = &run(&history(&[&prices]), &rule).unwrap().records[0];
    assert_eq!(row.reasons["S2"], "outside_top_k");
    assert_eq!(row.reasons["S1"], "capped");
    assert_eq!(row.reasons["S0"], "proportional");
    assert_eq!(row.weights["S0"].value(), 0.5);
    assert_eq!(row.weights["S1"].value(), 0.5);
}

#[test]
fn a_large_uniform_portfolio_stays_fully_invested() {
    let market = history(&[&vec![0.7; 10_000]]);
    let book = run(&market, &Strategy::default()).unwrap();
    assert!((book.records[0].weights["S0"].value() * 10_000. - 1.).abs() <= f64::EPSILON);
}

// Hand-set equity values in millions. See docs/reviews/2026-12-18-scenarios.md.
#[test]
fn same_market_loss_different_industries() {
    for (end, expected_bp) in [
        ([23.52, 5.88, 5.88, 5.88], 0.),
        ([23.328, 5.832, 6., 6.], 32.),
        ([24., 6., 5.58, 5.58], -80.),
    ] {
        let market = history(&[&[24., 6., 6., 6.], &end]);
        let net = |cap| {
            let strategy = Strategy {
                cap,
                cost_bps: BasisPoints::new(0.),
                ..Strategy::default()
            };
            run(&market, &strategy).unwrap().records[1].nav.value() - 1.
        };
        let control = net(None);
        let capped = net(Some(PortfolioWeight::new(0.4)));
        close(control, -0.02);
        close(capped - control, expected_bp / 10_000.);
    }
}

#[test]
fn a_lag_can_cost_only_the_last_rebalance() {
    // Both portfolios hold the original shares through the last price move.
    // Only the stale signal sells B to return A to its prior 75% weight.
    let market = history(&[&[1., 1.], &[1.5, 0.5], &[0.5, 1.5]]);
    for lag in [0, 1] {
        for fee in [0., 100.] {
            let rule = Strategy {
                rebalance_months: 2,
                signal_lag_months: lag,
                cost_bps: BasisPoints::new(fee),
                ..Strategy::default()
            };
            let path = run(&market, &rule).unwrap();
            let last = &path.records[2];
            assert_eq!(last.signal_month, Some(2 - lag));
            close(last.pre_nav.value(), 1.);
            close(last.pre_weights["S0"].value(), 0.25);
            close(last.turnover.value(), if lag == 1 { 0.5 } else { 0. });
            let expected_fee = if lag == 1 && fee == 100. { 0.005 } else { 0. };
            close(last.cost.value(), expected_fee);
            close(last.nav.value(), 1. - expected_fee);
        }
    }
}
