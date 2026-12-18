use simtick::{
    backtest::{self, Strategy},
    execution::{Action, Basket, Liquidity, Member, Method, Plan, Terminal, run},
    generator::{Frame, Market, Stock},
    units::{BasisPoints, PortfolioWeight},
};

fn path(rows: &[&[f64]]) -> Market {
    Market {
        frames: rows
            .iter()
            .enumerate()
            .map(|(i, row)| Frame {
                month: i as u32,
                stocks: row
                    .iter()
                    .enumerate()
                    .map(|(j, &price)| Stock {
                        id: format!("S{j}"),
                        price,
                        shares: 1.,
                        revenue: 1.,
                        ..Stock::default()
                    })
                    .collect(),
                ..Frame::default()
            })
            .collect(),
    }
}

fn close(x: f64, y: f64) {
    assert!((x - y).abs() < 1e-12, "{x} vs {y}");
}

fn basket(announced: u32, data: &[(&str, &str, f64)]) -> Basket {
    Basket {
        announced,
        members: data
            .iter()
            .map(|&(id, g, float)| {
                (
                    id.into(),
                    Member {
                        group: g.into(),
                        float,
                    },
                )
            })
            .collect(),
    }
}

#[test]
fn trading_benchmark_earns_only_the_next_move() {
    let m = path(&[&[1., 1.], &[3., 1.], &[1., 1.]]);
    let held = run(&m, &Plan::default()).unwrap();
    let original = backtest::run(&m, &Strategy::default()).unwrap();
    for (a, b) in held.iter().zip(&original.records) {
        close(a.nav.value(), b.nav.value());
        assert!(a.orders.is_empty());
    }
    close(held[2].nav.value(), 1.);
    let mut p = Plan {
        method: Method::Equal,
        reviews: [1].into(),
        ..Plan::default()
    };
    let traded = run(&m, &p).unwrap();
    close(traded[1].pre_nav.value(), 2.);
    close(traded[1].orders["S0"], -0.5);
    close(traded[1].orders["S1"], 0.5);
    close(traded[2].nav.value(), 4. / 3.);
    p.reviews = [2].into();
    close(run(&m, &p).unwrap()[2].nav.value(), 1.);
}

#[test]
fn volume_spread_impact_and_slippage_are_separate() {
    let m = path(&[&[1., 1.], &[3., 1.]]);
    let mut p = Plan {
        method: Method::Equal,
        reviews: [1].into(),
        ..Plan::default()
    };
    close(run(&m, &p).unwrap()[1].nav.value(), 2.);
    p.spread = Some(BasisPoints::new(20.));
    close(run(&m, &p).unwrap()[1].nav.value(), 1.999);
    p.spread = None;
    p.slippage = Some(BasisPoints::new(5.));
    close(run(&m, &p).unwrap()[1].nav.value(), 1.9995);
    p.slippage = None;
    p.liquidity = Some(Liquidity {
        volume: [("S0".into(), 2.), ("S1".into(), 2.)].into(),
        limit: Some(0.25),
        impact: BasisPoints::new(20.),
    });
    close(run(&m, &p).unwrap()[1].nav.value(), 1.999);
    p.spread = Some(BasisPoints::new(20.));
    p.slippage = Some(BasisPoints::new(5.));
    let rows = run(&m, &p).unwrap();
    close(rows[1].spread.value(), 0.001);
    close(rows[1].slippage.value(), 0.0005);
    close(rows[1].impact.value(), 0.001);
    close(rows[1].nav.value(), 1.9975);
    p.liquidity.as_mut().unwrap().limit = Some(0.25_f64.next_down());
    assert_eq!(run(&m, &p).unwrap_err().field, "liquidity");
    p.terminal = Terminal::Hold;
    close(run(&m, &p).unwrap()[1].nav.value(), 2.);
}

#[test]
fn exact_participation_uses_marked_amounts() {
    let m = path(&[&[1., 1.], &[1., 4.]]);
    let mut p = Plan {
        method: Method::Equal,
        reviews: [1].into(),
        liquidity: Some(Liquidity {
            volume: [("S0".into(), 3.), ("S1".into(), 3.)].into(),
            limit: Some(0.25),
            impact: BasisPoints::new(0.),
        }),
        ..Plan::default()
    };
    let rows = run(&m, &p).unwrap();
    // The 0.5 and 2.0 holdings each target 1.25, exactly 0.75 away.
    assert_eq!(rows[1].orders["S0"], 0.75);
    assert_eq!(rows[1].orders["S1"], -0.75);
    p.liquidity.as_mut().unwrap().limit = Some(0.25_f64.next_down());
    assert_eq!(run(&m, &p).unwrap_err().field, "liquidity");
}

#[test]
fn recurring_fractions_preserve_an_exact_quarter_trade() {
    // Starting at half each, the closing values differ by 1/2 NAV.
    // A self-financing rebalance transfers half that difference.
    let mut p = Plan {
        method: Method::Equal,
        reviews: [1].into(),
        liquidity: Some(Liquidity {
            volume: [("S0".into(), 1.), ("S1".into(), 1.)].into(),
            limit: Some(0.25),
            impact: BasisPoints::new(0.),
        }),
        ..Plan::default()
    };
    for (opening, first) in [(3., 2.), (3., 4.), (7., 8.), (11., 20.), (13., 1.)] {
        let m = path(&[&[opening, opening], &[first, first + opening]]);
        p.liquidity.as_mut().unwrap().limit = Some(0.25);
        let rows = run(&m, &p).unwrap();
        assert_eq!(rows[1].orders["S0"], 0.25);
        assert_eq!(rows[1].orders["S1"], -0.25);
        p.liquidity.as_mut().unwrap().limit = Some(0.25_f64.next_down());
        assert_eq!(run(&m, &p).unwrap_err().field, "liquidity");

        // The next quote above the boundary is a real violation.
        let higher = path(&[&[opening, opening], &[first, (first + opening).next_up()]]);
        p.liquidity.as_mut().unwrap().limit = Some(0.25);
        assert_eq!(run(&higher, &p).unwrap_err().field, "liquidity");
    }
}

#[test]
fn final_sale_replaces_final_reset_and_opening_cost_compounds() {
    let m = path(&[&[1., 1.], &[3., 1.]]);
    let mut p = Plan {
        method: Method::Equal,
        reviews: [1].into(),
        spread: Some(BasisPoints::new(20.)),
        terminal: Terminal::Liquidate,
        ..Plan::default()
    };
    let sale = run(&m, &p).unwrap();
    close(sale[1].nav.value(), 1.998);
    close(sale[1].orders["S0"], -1.5);
    assert!(sale[1].weights.values().all(|w| w.value() == 0.));
    p.buy_opening = true;
    let paid = run(&m, &p).unwrap();
    close(paid[0].nav.value(), 0.999);
    close(paid[1].nav.value(), 1.996002);
    p.slippage = Some(BasisPoints::new(9999.));
    assert_eq!(run(&m, &p).unwrap_err().field, "costs");
}

#[test]
fn latest_public_report_by_stock_precedes_the_fill() {
    let mut m = path(&[&[1., 1.], &[1., 1.], &[1., 1.], &[1., 1.]]);
    m.frames[1].stocks[0].revenue = 9.;
    m.frames[1].stocks[1].revenue = 3.;
    let mut p = Plan {
        reviews: [1, 2, 3].into(),
        method: Method::Revenue(
            [
                ((0, "S0".into()), 0),
                ((0, "S1".into()), 0),
                ((1, "S0".into()), 2),
                ((1, "S1".into()), 1),
            ]
            .into(),
        ),
        ..Plan::default()
    };
    let instant = run(&m, &p).unwrap();
    close(instant[1].weights["S0"].value(), 0.25);
    close(instant[2].weights["S0"].value(), 0.75);
    p.lag = 1;
    let lagged = run(&m, &p).unwrap();
    assert_eq!(lagged[2].signal, Some(1));
    close(lagged[2].weights["S0"].value(), 0.25);
    close(lagged[3].weights["S0"].value(), 0.75);
    m.frames[1].stocks[0].revenue = 27.;
    m.frames[3].stocks[0].price = 8.;
    let perturbed = run(&m, &p).unwrap();
    assert_eq!(perturbed[..3], lagged[..3]);
    close(perturbed[3].weights["S0"].value(), 0.9);
    p.lag = 2;
    assert_eq!(run(&m, &p).unwrap()[1].signal, None);
    p.method = Method::Revenue([((1, "S0".into()), 0)].into());
    assert_eq!(run(&m, &p).unwrap_err().field, "revenue");
}

#[test]
fn float_group_and_single_name_caps() {
    let m = path(&[&[60., 10., 10., 10., 10.], &[60., 10., 10., 10., 10.]]);
    let mut p = Plan {
        group_cap: Some(PortfolioWeight::new(0.24)),
        ..Plan::default()
    };
    let capped = run(&m, &p).unwrap();
    close(capped[0].weights["S0"].value(), 0.24);
    close(capped[0].weights["S4"].value(), 0.19);
    p.baskets.insert(
        0,
        basket(
            0,
            &[
                ("S0", "A", 0.5),
                ("S1", "A", 1.),
                ("S2", "B", 1.),
                ("S3", "C", 1.),
            ],
        ),
    );
    assert!(run(&m, &p).is_err());
    p.group_cap = None;
    close(run(&m, &p).unwrap()[0].weights["S0"].value(), 2. / 3.);
    p.method = Method::Equal;
    close(run(&m, &p).unwrap()[0].weights["S0"].value(), 0.25);
    p.method = Method::Float;
    close(run(&m, &p).unwrap()[0].weights["S0"].value(), 0.5);
    p.group_cap = Some(PortfolioWeight::new(0.4));
    let w = &run(&m, &p).unwrap()[0].weights;
    for (id, expected) in [
        ("S0", 0.3),
        ("S1", 0.1),
        ("S2", 0.3),
        ("S3", 0.3),
        ("S4", 0.),
    ] {
        close(w[id].value(), expected);
    }
}

#[test]
fn known_and_effective_are_distinct() {
    let m = path(&[&[1., 1.], &[1., 1.], &[1., 1.], &[1., 2.]]);
    let mut p = Plan {
        baskets: [
            (0, basket(0, &[("S0", "a", 1.)])),
            (2, basket(1, &[("S1", "b", 1.)])),
        ]
        .into(),
        reviews: [1, 2, 3].into(),
        ..Plan::default()
    };
    let early = run(&m, &p).unwrap();
    close(early[1].weights["S1"].value(), 0.);
    close(early[2].weights["S1"].value(), 1.);
    close(early[3].nav.value(), 2.);
    p.lag = 1;
    close(run(&m, &p).unwrap()[3].nav.value(), 2.);
    p.baskets.get_mut(&2).unwrap().announced = 2;
    let late = run(&m, &p).unwrap();
    close(late[2].weights["S1"].value(), 0.);
    close(late[3].nav.value(), 1.);
    close(late[3].weights["S1"].value(), 1.);
}

#[test]
fn ex_prices_use_only_the_actions_of_existing_holdings() {
    let mut m = path(&[&[10.], &[5.], &[4.], &[8.]]);
    for frame in &mut m.frames[1..] {
        frame.stocks[0].shares = 2.;
    }
    let mut p = Plan::default();
    close(run(&m, &p).unwrap()[3].nav.value(), 0.8);
    p.actions.insert(
        (1, "S0".into()),
        Action {
            split: 2.,
            dividend: 0.,
        },
    );
    let split = run(&m, &p).unwrap();
    close(split[1].nav.value(), 1.);
    close(split[3].nav.value(), 1.6);
    p.actions.insert(
        (2, "S0".into()),
        Action {
            split: 1.,
            dividend: 1.,
        },
    );
    let dividend = run(&m, &p).unwrap();
    close(dividend[2].nav.value(), 1.);
    close(dividend[3].nav.value(), 2.);
    p.actions.get_mut(&(1, "S0".into())).unwrap().split = f64::NAN;
    assert_eq!(run(&m, &p).unwrap_err().field, "actions");
}

#[test]
fn unchanged_thirds_need_no_liquidity() {
    let m = path(&[&[2., 2., 2.], &[2., 2., 2.]]);
    let p = Plan {
        method: Method::Equal,
        reviews: [1].into(),
        liquidity: Some(Liquidity {
            volume: (0..3).map(|i| (format!("S{i}"), 1.)).collect(),
            limit: Some(0.),
            impact: BasisPoints::new(0.),
        }),
        ..Plan::default()
    };
    assert!(run(&m, &p).unwrap()[1].orders.is_empty());
}

#[test]
fn partial_basket_fills_share_a_budget_and_pay_only_for_trades() {
    use simtick::execution::run_with_partial_fills;
    let m = path(&[&[1., 1.], &[3., 1.], &[1., 1.]]);
    let mut p = Plan {
        method: Method::Equal,
        reviews: [1].into(),
        spread: Some(BasisPoints::new(20.)),
        ..Plan::default()
    };
    let mut l = Liquidity {
        volume: [("S0".into(), 1.), ("S1".into(), 2.)].into(),
        limit: Some(0.25),
        impact: BasisPoints::new(0.),
    };
    assert!(run_with_partial_fills(&m, &p, &Default::default()).is_err());
    let rows = run_with_partial_fills(&m, &p, &[(1, l.clone())].into()).unwrap();
    let r = &rows[1];
    close(r.orders["S0"], -0.25);
    close(r.orders["S1"], 0.25);
    close(r.unfilled["S0"], -0.25);
    close(r.unfilled["S1"], 0.25);
    close(r.weights["S0"].value(), 0.625);
    close(r.spread.value(), 0.0005);
    close(r.nav.value(), 1.9995);
    close(rows[2].nav.value(), 7. / 6. * (1. - 0.00025));
    assert!(rows[2].orders.is_empty() && rows[2].unfilled.is_empty());
    l.impact = BasisPoints::new(20.);
    p.liquidity = Some(l.clone());
    assert!(run(&m, &p).is_err());
    let limited = run_with_partial_fills(&m, &p, &Default::default()).unwrap();
    close(
        limited[1].impact.value(),
        0.25 * 0.002 * (0.5 + 0.125_f64.sqrt()),
    );
    l.limit = Some(0.);
    let hold = run_with_partial_fills(&m, &p, &[(1, l.clone())].into()).unwrap();
    assert!(hold[1].orders.is_empty());
    close(hold[1].unfilled["S0"], -0.5);
    close(hold[2].nav.value(), 1.);
    l.limit = Some(0.50);
    p.liquidity = Some(l);
    assert_eq!(
        run(&m, &p).unwrap(),
        run_with_partial_fills(&m, &p, &Default::default()).unwrap()
    );
}

#[test]
fn incomplete_exits_remain_in_the_account_and_mandatory_trades_fail() {
    use simtick::execution::run_with_partial_fills;
    let m = path(&[&[1., 1.], &[1., 1.], &[2., 1.]]);
    let mut p = Plan {
        method: Method::Equal,
        reviews: [1].into(),
        baskets: [
            (0, basket(0, &[("S0", "a", 1.)])),
            (1, basket(1, &[("S1", "b", 1.)])),
        ]
        .into(),
        liquidity: Some(Liquidity {
            volume: [("S0".into(), 1.), ("S1".into(), 1.)].into(),
            limit: Some(0.25),
            impact: BasisPoints::new(0.),
        }),
        ..Plan::default()
    };
    let rows = run_with_partial_fills(&m, &p, &Default::default()).unwrap();
    close(rows[1].weights["S0"].value(), 0.75);
    close(rows[2].nav.value(), 1.75);
    p.buy_opening = true;
    assert!(run_with_partial_fills(&m, &p, &Default::default()).is_err());
    p.buy_opening = false;
    p.terminal = Terminal::Liquidate;
    assert!(run_with_partial_fills(&m, &p, &Default::default()).is_err());
}

#[test]
fn split_and_dividend_use_the_shares_outstanding_on_each_date() {
    // NVIDIA, June 2024. Fictional unadjusted prices isolate the mechanics.
    let mut m = path(&[&[1000.], &[100.], &[99.99]]);
    for f in &mut m.frames[1..] {
        f.stocks[0].shares = 10.;
    }
    let p = Plan {
        actions: [
            (
                (1, "S0".into()),
                Action {
                    split: 10.,
                    dividend: 0.,
                },
            ),
            (
                (2, "S0".into()),
                Action {
                    split: 1.,
                    dividend: 0.01,
                },
            ),
        ]
        .into(),
        ..Plan::default()
    };
    let rows = run(&m, &p).unwrap();
    close(rows[1].nav.value(), 1.);
    close(rows[2].nav.value(), 1.);
    // Double adjusting the price would invent a tenfold gain.
    m.frames[0].stocks[0].price = 100.;
    close(run(&m, &p).unwrap()[2].nav.value(), 10.);
}

#[test]
fn exact_terminal_volume_after_partial_rebalance() {
    use simtick::execution::run_with_partial_fills;
    let m = path(&[&[1., 1.], &[4., 1.], &[4., 1.]]);
    let p = Plan {
        method: Method::Equal,
        reviews: [1].into(),
        terminal: Terminal::Liquidate,
        ..Plan::default()
    };
    let window = |a, b, limit| Liquidity {
        volume: [("S0".into(), a), ("S1".into(), b)].into(),
        limit: Some(limit),
        impact: BasisPoints::new(0.),
    };
    let trial = |limit| {
        run_with_partial_fills(
            &m,
            &p,
            &[(1, window(2., 2., 0.25)), (2, window(6., 4., limit))].into(),
        )
    };
    let rows = trial(0.25).unwrap();
    assert_eq!(rows[2].orders["S0"], -1.50);
    assert_eq!(rows[2].orders["S1"], -1.);
    assert!(trial(0.25_f64.next_down()).is_err());
}

#[test]
fn second_window_reprices_and_reverses_the_trade() {
    use simtick::execution::run_with_partial_fills;
    let m = path(&[&[1., 1.], &[3., 1.], &[1., 1.], &[3., 1.]]);
    let p = Plan {
        method: Method::Equal,
        reviews: [1, 2].into(),
        spread: Some(BasisPoints::new(20.)),
        ..Plan::default()
    };
    let window = |v| Liquidity {
        volume: [("S0".into(), v), ("S1".into(), 2.)].into(),
        limit: Some(0.25),
        impact: BasisPoints::new(0.),
    };
    let rows = run_with_partial_fills(&m, &p, &[(1, window(1.)), (2, window(0.5))].into()).unwrap();
    close(rows[1].orders["S0"], -0.25);
    close(rows[2].orders["S0"], 0.125);
    close(rows[2].unfilled["S0"], 0.041625);
    close(rows[2].nav.value(), 1.166125);
    close(rows[2].weights["S0"].value(), 8665. / 18662.);
    close(rows[3].nav.value(), 2.249017843746651);
    let extremes = path(&[&[1., 1.], &[1e30, 1.], &[1., 1.]]);
    assert!(
        run_with_partial_fills(
            &extremes,
            &p,
            &[(1, window(1e-300)), (2, window(1.))].into()
        )
        .is_err()
    );
}

#[test]
fn partial_balances_survive_holds_without_round_tripping_through_weights() {
    use simtick::execution::run_with_partial_fills;
    let m = path(&[&[1., 1.], &[11., 8.], &[11., 8.], &[11., 8.]]);
    let p = Plan {
        method: Method::Equal,
        reviews: [1].into(),
        terminal: Terminal::Liquidate,
        ..Plan::default()
    };
    let window = |a, b| Liquidity {
        volume: [("S0".into(), a), ("S1".into(), b)].into(),
        limit: Some(0.25),
        impact: BasisPoints::new(0.),
    };
    let rows = run_with_partial_fills(&m, &p, &[(1, window(1., 1.)), (3, window(21., 17.))].into())
        .unwrap();
    assert_eq!(rows[3].orders["S0"], -5.25);
    assert_eq!(rows[3].orders["S1"], -4.25);
}

#[test]
fn dated_spreads_apply_to_executed_gross_not_intended_gross() {
    use simtick::execution::run_with_partial_fills;
    // SEC Figure 6, equal-weighted NYSE-listed full spreads, July 8, 2015.
    let m = path(&[&[1., 1.], &[3., 1.]]);
    let mut p = Plan {
        method: Method::Equal,
        reviews: [1].into(),
        liquidity: Some(Liquidity {
            volume: [("S0".into(), 1.), ("S1".into(), 1.)].into(),
            limit: Some(0.25),
            impact: BasisPoints::new(0.),
        }),
        ..Plan::default()
    };
    for (spread, expected) in [(18.3, 0.0004575), (26.9, 0.0006725)] {
        p.spread = Some(BasisPoints::new(spread));
        let r = run_with_partial_fills(&m, &p, &Default::default()).unwrap();
        close(r[1].spread.value(), expected);
        close(r[1].nav.value(), 2. - expected);
    }
}
