#[path = "../examples/persistence.rs"]
#[allow(dead_code)]
mod study;

use simtick::generator::generate;
use study::{COUNT, FIRST, gain_bp, persistent, scenario};

#[test]
fn matched_company_variance_and_adverse_cap() {
    let mut s = scenario();
    assert_eq!(s.months(), 12);
    assert_eq!(s.noise.company, 0.02);
    s.noise.company = 0.;
    s.noise.market = 0.;
    s.noise.sector = 0.;
    let quiet = generate(&s, 7).unwrap();
    let mut variance = [0.; 13];
    for t in 1..=12 {
        // Load one independent standard normal at a time with +1 SD.
        let mut pulse = quiet.clone();
        pulse.frames[t].stocks[0].company_shock = 0.02;
        let matched = persistent(&s, &pulse).unwrap();
        for (m, frame) in matched.frames.iter().enumerate() {
            let ratio = frame.stocks[0].revenue / quiet.frames[m].stocks[0].revenue;
            variance[m] += ratio.ln().powi(2);
            assert_eq!(frame.stocks[1..], quiet.frames[m].stocks[1..]);
        }
        if t == 1 {
            let kiln = &matched.frames[3].stocks[0];
            assert_eq!(kiln.id, "kiln");
            assert!((kiln.price - 26.75637290135253).abs() < 1e-12);
            // Independent fractional holdings, including the last fee.
            assert!((gain_bp(&s, 7, &matched).unwrap() + 81.08898767028523).abs() < 1e-8);
            pulse.frames[2].stocks[0].company_shock = -0.10;
            assert_eq!(matched, persistent(&s, &pulse).unwrap());
        }
    }
    for (m, var) in variance.into_iter().enumerate() {
        assert!((var - m as f64 * 0.0004).abs() < 1e-14);
    }
}

#[test]
fn no_company_noise_preserves_shared_price_paths_and_gains() {
    assert_eq!((FIRST, COUNT), (9_007_199_254_740_992, 3_600));
    let mut s = scenario();
    s.noise.company = 0.;
    let ordinary = generate(&s, FIRST).unwrap();
    assert_ne!(ordinary, generate(&s, FIRST + 1).unwrap());
    let matched = persistent(&s, &ordinary).unwrap();
    for (base, alt) in ordinary.frames.iter().zip(&matched.frames) {
        assert_eq!(base.market_shock, alt.market_shock);
        for (x, y) in base.stocks.iter().zip(&alt.stocks) {
            assert_eq!(x.sector_shock, y.sector_shock);
            assert!((x.price / y.price - 1.).abs() < 1e-12);
        }
    }
    let change = gain_bp(&s, FIRST, &matched).unwrap() - gain_bp(&s, FIRST, &ordinary).unwrap();
    assert!(change.abs() < 1e-8);
}

#[test]
fn quarterly_totals_replace_only_firm_innovations() {
    let s = scenario();
    let ordinary = generate(&s, 42).unwrap();
    let matched = persistent(&s, &ordinary).unwrap();
    for m in 1..=12 {
        for (j, stock) in matched.frames[m].stocks.iter().enumerate() {
            // Replace each quarter's realised firm sum by its marginally
            // equivalent normal with the same sign as the opening draw.
            let mut log_ratio = 0.;
            for block in ordinary.frames[1..=m].chunks(3) {
                log_ratio += (block.len() as f64).sqrt() * block[0].stocks[j].company_shock;
                log_ratio -= block.iter().map(|f| f.stocks[j].company_shock).sum::<f64>();
            }
            let expected = ordinary.frames[m].stocks[j].revenue * log_ratio.exp();
            assert!((stock.revenue / expected - 1.).abs() < 1e-12);
        }
    }
}
