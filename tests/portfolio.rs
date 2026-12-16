use proptest::prelude::*;
use serde_json::json;
use simtick::{
    backtest::{Strategy, Weighting, run},
    generator::{Frame, Market, Stock},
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
        cost_bps: 100.,
        cap: Some(0.6),
        ..Strategy::default()
    };
    let rows = run(&market, &strategy).unwrap().records;
    assert_eq!(rows.len(), 3);
    assert!(rows[0].trades.is_empty());
    close(rows[0].cost, 0.);
    close(rows[0].nav, 1.);
    assert!(!rows[1].rebalanced);
    assert!(rows[1].targets.is_empty());
    close(rows[1].nav, 1.5);
    close(rows[1].weights["S0"], 2. / 3.);
    close(rows[1].turnover, 0.);
    let last = &rows[2];
    assert!(last.rebalanced);
    close(last.pre_nav, 2.);
    close(last.pre_weights["S0"], 0.75);
    close(last.trades["S0"], -0.25);
    close(last.trades["S1"], 0.25);
    close(last.turnover, 0.25);
    close(last.cost, 0.005);
    close(last.nav, 1.995);
    close(last.weights["S0"], 0.5);
}

#[test]
fn cap_can_force_a_second_cap() {
    let strategy = Strategy {
        cap: Some(0.4),
        ..Default::default()
    };
    let result = run(&history(&[&[80., 16., 3., 1.]]), &strategy).unwrap();
    let row = &result.records[0];
    assert_eq!(row.reasons["S1"], "capped");
    for (weight, expected) in row.weights.values().zip([0.4, 0.4, 0.15, 0.05]) {
        close(*weight, expected);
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
    close(rows[0].weights["S0"], 1.);
    assert_eq!(rows[0].reasons["S1"], "outside_top_k");
    assert_eq!(rows[0].reasons["S2"], "nonpositive");
    close(rows[1].turnover, 1.);
    close(rows[1].nav, 0.999);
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
    fn capped_weights_fully_invest(prices in prop::collection::vec(0.01f64..1000., 2..40), extra in 0.0f64..1.) {
        let cap = (1.0 / prices.len() as f64 + extra).min(1.0);
        let strategy = Strategy {cap:Some(cap), ..Default::default()};
        let records = run(&history(&[&prices]), &strategy).unwrap().records;
        let weights = &records[0].weights;
        prop_assert!(weights.values().all(|w| *w>=0. && *w<=cap));
        prop_assert!((weights.values().sum::<f64>() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn market_portfolio_tracks_value_without_trading(a in 0.01f64..100., b in 0.01f64..100., c in 0.01f64..100.) {
        let mut market = history(&[&[a,b], &[c,b]]);
        for frame in &mut market.frames {
            frame.stocks[0].shares=2.;
        }
        let records = run(&market,&Strategy::default()).unwrap().records;
        prop_assert!(records[1].turnover<1e-12);
        prop_assert!((records[1].nav*(2.*a+b)/(2.*c+b)-1.).abs()<1e-12);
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
