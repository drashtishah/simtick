//! Fixed experiment from docs/research/persistence.md. No search or saved runs.
use simtick::{
    Result,
    analysis::{self, Metric},
    backtest::{self, Strategy},
    generator::{Market, generate},
    scenario::{Noise, Scenario},
    units::PortfolioWeight,
};

pub const FIRST: u64 = 1 << 53;
pub const COUNT: u64 = 3_600;

pub fn scenario() -> Scenario {
    serde_json::from_str(include_str!("../scenarios/carbon.json")).unwrap()
}

/// Carry the first company draw of each quarter forward. After k closes
/// its cumulative loading is sqrt(k), preserving each date's marginal law.
pub fn persistent(s: &Scenario, ordinary: &Market) -> Result<Market> {
    let mut path = ordinary.clone();
    let (quarters, tail) = path.frames[1..].as_chunks_mut::<3>();
    assert!(
        tail.is_empty(),
        "This fixed experiment requires complete quarters"
    );
    for quarter in quarters {
        let (first, later) = quarter.split_first_mut().unwrap();
        for (i, frame) in later.iter_mut().enumerate() {
            let k = (i + 2) as f64;
            for (stock, start) in frame.stocks.iter_mut().zip(&first.stocks) {
                stock.company_shock = (k.sqrt() - (k - 1.).sqrt()) * start.company_shock;
            }
        }
    }

    // Use one deterministic growth entry per firm and month to pass the
    // realized path back through the engine's sales, carbon and floor rules.
    let mut replay = s.clone();
    replay.noise = Noise {
        market: 0.,
        sector: 0.,
        company: 0.,
    };
    for firm in &mut replay.companies {
        firm.sector.clone_from(&firm.id);
    }
    replay.phases.clear();
    let months = s
        .phases
        .iter()
        .flat_map(|p| std::iter::repeat_n(p, p.months as usize));
    for (frame, phase) in path.frames[1..].iter().zip(months) {
        let mut step = phase.clone();
        step.months = 1;
        step.noise = None;
        step.sector_growth.clear();
        for stock in &frame.stocks {
            let shock = frame.market_shock + stock.sector_shock + stock.company_shock;
            let rate = phase.growth_for(&stock.sector);
            let growth = rate + (1. + rate) * shock.exp_m1();
            step.sector_growth.insert(stock.id.clone(), growth);
        }
        replay.phases.push(step);
    }
    // Restore the original sector labels and the shocks behind the levels.
    let prices = generate(&replay, 0)?;
    for (frame, valued) in path.frames.iter_mut().zip(prices.frames) {
        for (stock, quote) in frame.stocks.iter_mut().zip(valued.stocks) {
            stock.revenue = quote.revenue;
            stock.earnings = quote.earnings;
            stock.equity_value = quote.equity_value;
            stock.price = quote.price;
            stock.floor_applied = quote.floor_applied;
        }
    }
    Ok(path)
}

pub fn gain_bp(s: &Scenario, seed: u64, market: &Market) -> Result<f64> {
    let control = Strategy::default();
    let capped = Strategy {
        cap: Some(PortfolioWeight::new(0.30)),
        ..control.clone()
    };
    let pair = analysis::compare(
        seed,
        s,
        Metric::NetReturn,
        &backtest::run(market, &control)?,
        &backtest::run(market, &capped)?,
    )?;
    Ok(10_000. * pair.overall.primary_delta)
}

fn main() -> Result<()> {
    let s = scenario();
    let mut ordinary = Vec::new();
    let mut matched = Vec::new();
    let mut changes = Vec::new();
    for seed in FIRST..FIRST + COUNT {
        let market = generate(&s, seed)?;
        let before = gain_bp(&s, seed, &market)?;
        let after = gain_bp(&s, seed, &persistent(&s, &market)?)?;
        ordinary.push(before);
        matched.push(after);
        changes.push(after - before);
    }
    println!("series,count,mean_bp,sd_bp,se_bp");
    for (name, values) in [
        ("ordinary", ordinary),
        ("persistent", matched),
        ("change", changes),
    ] {
        let row = analysis::summarize(&values)?;
        println!(
            "{name},{},{:.6},{:.6},{:.6}",
            row.count,
            row.mean,
            row.sample_sd.unwrap(),
            row.monte_carlo_se.unwrap()
        );
    }
    Ok(())
}
