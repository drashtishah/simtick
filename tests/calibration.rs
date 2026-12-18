//! Repeated samples under a known null. See verification/calibration.md.
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use simtick::{
    analysis::{Metric, compare, summarize},
    backtest::{Strategy, run},
    generator::{Market, generate},
    scenario::{Company, Noise, Phase, Scenario},
    units::{BasisPoints, PortfolioWeight},
};

const BATCHES: usize = 512;
const PAIRS: usize = 64;
const LOW: f64 = 0.02;
const HIGH: f64 = 0.10;

#[derive(Debug, Clone, Copy)]
enum Volatility {
    Steady,
    Clustered,
}

fn monthly_variance() -> f64 {
    // E(simple return²) for a fair draw of the quarterly state.
    ((LOW * LOW).exp_m1() + (HIGH * HIGH).exp_m1()) / 2.0
}

fn expected_se(case: Volatility) -> f64 {
    // Each firm's gross return has conditional mean 1 even in a high-volatility
    // quarter. Conditional independence then gives zero cross-firm covariance.
    let quarter_second_moment = match case {
        Volatility::Steady => (1.0 + monthly_variance()).powi(3),
        Volatility::Clustered => ((3.0 * LOW * LOW).exp() + (3.0 * HIGH * HIGH).exp()) / 2.0,
    };
    let firm_variance = quarter_second_moment.powi(4) - 1.0;
    (2.0 * 0.25_f64.powi(2) * firm_variance / PAIRS as f64).sqrt()
}

fn quarter() -> Scenario {
    let company = |id: &str, revenue| Company {
        id: id.into(),
        sector: "common".into(),
        revenue,
        margin: 0.1,
        pe: 10.0,
        shares: 1_000_000.0,
        tonnes: 0.0,
        pass_through: 0.0,
    };
    Scenario {
        companies: vec![company("large", 3_000_000.0), company("small", 1_000_000.0)],
        noise: Noise {
            market: 0.0,
            sector: 0.0,
            company: 0.0,
        },
        phases: vec![Phase {
            name: "neutral".into(),
            months: 3,
            carbon_price: 0.0,
            monthly_growth: 0.0,
            sector_growth: Default::default(),
        }],
    }
}

// Simtick has fixed shock scales per scenario. Join four generated quarters
// before running either strategy. Carry sales forward and discard repeated opens.
fn history(case: Volatility, index: u64) -> Market {
    let mut states = ChaCha8Rng::seed_from_u64(3_500_000 + index);
    let mut block = quarter();
    let mut year = Market::default();
    for q in 0..4 {
        let sigma = match case {
            Volatility::Steady => monthly_variance().ln_1p().sqrt(),
            Volatility::Clustered => {
                if states.gen_bool(0.5) {
                    HIGH
                } else {
                    LOW
                }
            }
        };
        block.noise.company = sigma;
        block.phases[0].monthly_growth = (-0.5 * sigma * sigma).exp_m1();
        let market = generate(&block, 3_000_000 + 4 * index + q).unwrap();
        for (c, stock) in block.companies.iter_mut().zip(&market.frames[3].stocks) {
            c.revenue = stock.revenue;
        }
        for mut frame in market.frames.into_iter().skip(usize::from(q > 0)) {
            frame.month = year.frames.len() as u32;
            assert!(frame.stocks.iter().all(|s| !s.floor_applied));
            year.frames.push(frame);
        }
    }
    year
}

struct Trial {
    control: f64,
    variant: f64,
    delta: f64,
    squared_product: f64,
}

fn trial(case: Volatility, index: u64) -> Trial {
    let market = history(case, index);
    let control = Strategy {
        rebalance_months: 13,
        cost_bps: BasisPoints::new(0.0),
        ..Strategy::default()
    };
    let variant = Strategy {
        cap: Some(PortfolioWeight::new(0.5)),
        ..control.clone()
    };
    let mut calendar = quarter();
    calendar.phases[0].months = 12;
    let a = run(&market, &control).unwrap();
    let b = run(&market, &variant).unwrap();
    let pair = compare(index + 3_500_000, &calendar, Metric::NetReturn, &a, &b)
        .unwrap()
        .overall;

    // Independent buy-and-hold calculation from the opening and closing prices.
    let price = |t: usize, i: usize| market.frames[t].stocks[i].price;
    let gross = |i| price(12, i) / price(0, i);
    let expected = (gross(1) - gross(0)) / 4.0;
    assert!((pair.primary_delta - expected).abs() < 1e-12);

    // Verify that volatility actually clusters in observed prices.
    let r = |t: usize| price(t, 0) / price(t - 1, 0) - 1.0;
    let squared_product = (0..4)
        .map(|q| (r(3 * q + 1) * r(3 * q + 2)).powi(2))
        .sum::<f64>()
        / 4.0;
    Trial {
        control: pair.control.net_return.value(),
        variant: pair.variant.net_return.value(),
        delta: pair.primary_delta,
        squared_product,
    }
}

#[test]
fn paired_se_matches_direct_price_differences() {
    for case in [Volatility::Steady, Volatility::Clustered] {
        let a = trial(case, 40_000).delta;
        let b = trial(case, 40_001).delta;
        let se = summarize(&[a, b]).unwrap().monte_carlo_se.unwrap();
        assert!(se > 0.0 && (se - (a - b).abs() / 2.0).abs() < 1e-14);
    }
}

#[test]
#[ignore = "512 independent batches per model, run in release mode"]
fn paired_uncertainty_across_batches() {
    for case in [Volatility::Steady, Volatility::Clustered] {
        let mut means = Vec::new();
        let mut se2 = 0.0;
        let mut unpaired_se2 = 0.0;
        let mut covered = 0;
        let mut products = 0.0;
        let mut control_sum = 0.0;
        for batch in 0..BATCHES {
            let trials: Vec<_> = (0..PAIRS)
                .map(|j| trial(case, (batch * PAIRS + j) as u64))
                .collect();
            let column = |get: fn(&Trial) -> f64| {
                summarize(&trials.iter().map(get).collect::<Vec<_>>()).unwrap()
            };
            let d = column(|t| t.delta);
            let a = column(|t| t.control);
            let b = column(|t| t.variant);
            let se = d.monte_carlo_se.unwrap();
            means.push(d.mean);
            se2 += se * se;
            covered += usize::from(d.mean.abs() <= 2.0 * se);
            // Negative control deliberately discards the paired covariance.
            unpaired_se2 += a.monte_carlo_se.unwrap().powi(2) + b.monte_carlo_se.unwrap().powi(2);
            products += trials.iter().map(|t| t.squared_product).sum::<f64>();
            control_sum += a.mean;
        }

        // Estimate the actual sampling spread independently of summarize().
        let n = BATCHES as f64;
        let mean = means.iter().sum::<f64>() / n;
        let empirical = (means.iter().map(|m| (m - mean).powi(2)).sum::<f64>() / (n - 1.0)).sqrt();
        let reported = (se2 / n).sqrt();
        let wrong = (unpaired_se2 / n).sqrt();
        let target = expected_se(case);
        let clustering = products / (BATCHES * PAIRS) as f64 / monthly_variance().powi(2);
        let control = control_sum / n;
        println!(
            "{case:?} {BATCHES} x {PAIRS} (return fractions) control mean={control:.6}, \
             paired mean={mean:.6}, empirical SD={empirical:.6}, RMS SE={reported:.6}, \
             analytic SE={target:.6}, unpaired RMS SE={wrong:.6}, \
             ±2 SE includes zero in {covered}/{BATCHES}, squared product ratio={clustering:.3}"
        );
        let calibrated = |se: f64| (0.8..=1.2).contains(&(se / empirical));
        assert!(calibrated(reported));
        assert!(!calibrated(wrong));
        assert!((reported / target - 1.0).abs() < 0.05);
        assert!(mean.abs() < 5.0 * target / n.sqrt());
        // For weights (3/4, 1/4) the control variance is 5x the paired variance.
        assert!(control.abs() < 5.0 * target * (5.0 / n).sqrt());
        assert!((0.89..=1.0).contains(&(covered as f64 / n)));
        match case {
            Volatility::Steady => assert!((0.8..1.2).contains(&clustering)),
            Volatility::Clustered => assert!((1.4..2.4).contains(&clustering)),
        }
    }
}
