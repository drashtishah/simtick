//! The account must trade actual positions, not a sleeve-level return series.
use simtick::{
    backtest::{Expr, SectorSelection, Strategy, Weighting, run},
    generator::{Frame, Market, Stock},
    units::{BasisPoints, PortfolioWeight},
};
use std::collections::BTreeMap;

fn strategy(top_per_sector: Option<usize>) -> Strategy {
    Strategy {
        weighting: Weighting::Sector(SectorSelection {
            budgets: BTreeMap::from([
                ("metals".into(), PortfolioWeight::new(0.6)),
                ("health".into(), PortfolioWeight::new(0.4)),
            ]),
            score: Expr::Earnings,
            top_per_sector,
        }),
        cost_bps: BasisPoints::new(0.),
        ..Strategy::default()
    }
}

fn market() -> Market {
    let frames = (0..=3)
        .map(|month| Frame {
            month,
            stocks: [
                ("zinc", "metals", 10.),
                (
                    "ore",
                    "metals",
                    if month == 0 {
                        10. - f64::EPSILON * 8.
                    } else {
                        0.
                    },
                ),
                ("care", "health", 1.),
                ("well", "health", -1.),
            ]
            .map(|(id, sector, earnings)| Stock {
                id: id.into(),
                sector: sector.into(),
                price: 1.,
                shares: 1.,
                earnings,
                ..Stock::default()
            })
            .to_vec(),
            ..Frame::default()
        })
        .collect();
    Market { frames }
}

#[test]
fn sector_ties_use_signal_ids_and_switch_only_at_the_lagged_fill() {
    let mut rule = strategy(Some(1));
    rule.signal_lag_months = 1;
    rule.cost_bps = BasisPoints::new(10.);
    let mut history = market();
    let rows = run(&history, &rule).unwrap().records;
    assert_eq!(rows[0].weights["ore"].value(), 0.6);
    assert_eq!(rows[0].weights["care"].value(), 0.4);
    assert_eq!(rows[0].reasons["zinc"], "outside_top_k");
    assert_eq!(rows[0].reasons["well"], "nonpositive");
    assert_eq!(rows[1].weights, rows[0].weights);
    assert_eq!(rows[2].signal_month, Some(1));
    assert_eq!(rows[2].trades["ore"], -0.6);
    assert_eq!(rows[2].trades["zinc"], 0.6);
    assert_eq!(rows[2].turnover.value(), 0.6);
    assert!((rows[2].nav.value() - 0.9994).abs() < 1e-14);
    for frame in &mut history.frames {
        frame.stocks.reverse();
    }
    assert_eq!(rows, run(&history, &rule).unwrap().records);
}

#[test]
fn empty_budget_fails_only_when_observed() {
    let mut rule = strategy(None);
    rule.rebalance_months = 2;
    let mut history = market();
    history.frames[1].stocks[2].earnings = 0.;
    let rows = run(&history, &rule).unwrap().records;
    assert!((rows[0].weights["ore"].value() - 0.3).abs() < 1e-14);
    assert_eq!(rows[0].weights["care"].value(), 0.4);
    assert!(!rows[1].rebalanced);
    rule.signal_lag_months = 1;
    let error = run(&history, &rule).unwrap_err();
    assert_eq!(error.code, "invalid_strategy");
    assert!(error.message.contains("health at signal month 1"));
}

#[test]
fn stable_sectors_and_nonzero_allocations_are_required() {
    let mut history = market();
    history.frames[1].stocks[0].sector = "health".into();
    assert_eq!(
        run(&history, &strategy(None)).unwrap_err().code,
        "invalid_market"
    );
    assert!(run(&history, &Strategy::default()).is_ok());
    let mut tiny = market();
    tiny.frames[0].stocks[0].earnings = 1.;
    tiny.frames[0].stocks[1].earnings = f64::MIN_POSITIVE;
    let error = run(&tiny, &strategy(None)).unwrap_err();
    assert!(error.message.contains("Lost positive weight"));
}

#[test]
fn flat_accounts_reconcile_across_fractional_weights() {
    let mut rule = strategy(None);
    let mut path = market();
    for frame in &mut path.frames {
        for (i, s) in frame.stocks.iter_mut().enumerate() {
            s.earnings = [3., 13., 2., 7.][i];
        }
    }
    for n in 1..1000 {
        let Weighting::Sector(group) = &mut rule.weighting else {
            unreachable!()
        };
        let fraction = f64::from(n) / 1000.;
        group
            .budgets
            .insert("metals".into(), PortfolioWeight::new(fraction));
        group
            .budgets
            .insert("health".into(), PortfolioWeight::new(1. - fraction));
        let rows = run(&path, &rule)
            .unwrap_or_else(|e| panic!("fraction {fraction}: {e:?}"))
            .records;
        for row in rows {
            assert_eq!(row.nav.value(), 1.);
            assert_eq!(row.turnover.value(), 0.);
        }
    }
}
