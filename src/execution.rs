//! Optional research account for dated benchmarks. No CLI or saved-plan changes.
//! See docs/research/execution.md for conventions, sources and hand calculations.
use crate::{
    Error, Result,
    backtest::{self, Strategy},
    generator::{Market, Stock},
    numeric::sum,
    units::{BasisPoints, Nav, PortfolioWeight, TradingCost},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default)]
pub enum Method {
    #[default]
    Full,
    Equal,
    Float,
    /// (Observation month, stock ID) -> first available close. Omitted reports stay private.
    Revenue(BTreeMap<(u32, String), u32>),
}

#[derive(Clone, Debug)]
pub struct Member {
    pub group: String,
    pub float: f64,
}

/// A complete replacement for the preceding parent basket.
#[derive(Clone, Debug)]
pub struct Basket {
    pub announced: u32,
    pub members: BTreeMap<String, Member>,
}

#[derive(Clone, Copy, Debug)]
pub struct Action {
    /// New shares received per old share. Use one for a dividend alone.
    pub split: f64,
    /// Cash per OLD share. Reinvested in this stock at the ex-close.
    pub dividend: f64,
}

#[derive(Clone, Debug)]
pub struct Liquidity {
    /// Assumed volume per trading window, in opening NAV units by stock.
    pub volume: BTreeMap<String, f64>,
    /// Reject the run if any trade exceeds this fraction of volume.
    pub limit: Option<f64>,
    /// Cost per side at 100% participation, scaled by square root of participation.
    pub impact: BasisPoints,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Terminal {
    #[default]
    Scheduled,
    Hold,
    Liquidate,
}

/// Default buys the full market for free at month zero and holds.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub method: Method,
    /// Effective month -> announced basket. Empty means all stocks, one group per ID.
    pub baskets: BTreeMap<u32, Basket>,
    pub group_cap: Option<PortfolioWeight>,
    /// Explicit fill closes after the opening endowment.
    pub reviews: BTreeSet<u32>,
    pub lag: u32,
    pub buy_opening: bool,
    pub terminal: Terminal,
    /// Full bid-ask spread and additional adverse execution per side.
    pub spread: Option<BasisPoints>,
    pub slippage: Option<BasisPoints>,
    pub liquidity: Option<Liquidity>,
    /// (Ex-month, ID) -> action. Prices and outstanding shares must be unadjusted.
    pub actions: BTreeMap<(u32, String), Action>,
}

#[derive(Debug, PartialEq)]
pub struct Close {
    pub month: u32,
    pub signal: Option<u32>,
    pub pre_nav: Nav,
    /// Signed orders in opening NAV units before costs. Empty on holds and endowment.
    pub orders: BTreeMap<String, f64>,
    pub spread: TradingCost,
    pub slippage: TradingCost,
    pub impact: TradingCost,
    pub nav: Nav,
    /// Includes zero weights for nonmembers. All zero after liquidation.
    pub weights: BTreeMap<String, PortfolioWeight>,
}

fn invalid(field: &str, message: impl Into<String>) -> Error {
    Error::new(
        "invalid_execution",
        field,
        message,
        "Check the dates, stock IDs, rates and units in docs/research/execution.md",
    )
}

fn positive(x: f64) -> bool {
    x > 0. && x.is_normal()
}

fn validate(market: &Market, plan: &Plan) -> Result<()> {
    backtest::check_market(market)?;
    let ids: BTreeSet<_> = market.frames[0].stocks.iter().map(|s| &s.id).collect();
    let last = market.frames.last().unwrap().month;
    if last == 0 || plan.reviews.iter().any(|&m| m == 0 || m > last) {
        return Err(invalid(
            "reviews",
            "Use at least two closes and review months in 1..=last",
        ));
    }
    if !plan.baskets.is_empty() && !plan.baskets.contains_key(&0) {
        return Err(invalid("baskets", "Missing opening basket"));
    }
    for (&month, basket) in &plan.baskets {
        if month > last
            || basket.announced > month
            || basket.members.is_empty()
            || basket.members.iter().any(|(id, m)| {
                !ids.contains(id) || m.group.trim().is_empty() || !positive(m.float) || m.float > 1.
            })
        {
            return Err(invalid(
                "baskets",
                format!("Invalid parent basket for month {month}"),
            ));
        }
    }
    if let Method::Revenue(dates) = &plan.method
        && dates
            .iter()
            .any(|((period, id), date)| period > date || *period > last || !ids.contains(id))
    {
        return Err(invalid("revenue", "Invalid report date or ID"));
    }
    for ((month, id), a) in &plan.actions {
        if *month == 0
            || *month > last
            || !ids.contains(id)
            || !positive(a.split)
            || !(a.dividend == 0. || positive(a.dividend))
        {
            return Err(invalid("actions", "Invalid corporate action"));
        }
    }
    if let Some(l) = &plan.liquidity
        && (l.volume.len() != ids.len()
            || l.volume
                .iter()
                .any(|(id, &v)| !ids.contains(id) || !positive(v))
            || l.limit.is_some_and(|p| !(0.0..=1.).contains(&p)))
    {
        return Err(invalid(
            "liquidity",
            "Supply positive volume per stock and a participation fraction in [0,1]",
        ));
    }
    for rate in [
        plan.spread,
        plan.slippage,
        plan.liquidity.as_ref().map(|l| l.impact),
    ]
    .into_iter()
    .flatten()
    {
        if !(0.0..10000.).contains(&rate.value()) {
            return Err(invalid("rates", "Use basis points in [0,10000)"));
        }
    }
    Ok(())
}

type Weights = BTreeMap<String, PortfolioWeight>;

fn targets(market: &Market, plan: &Plan, signal: u32, fill: u32) -> Result<Weights> {
    // A known future basket may first be used at its effective close.
    let basket = plan
        .baskets
        .range(..=fill)
        .rev()
        .map(|(_, b)| b)
        .find(|b| b.announced <= signal);
    let mut groups: BTreeMap<&str, Vec<(&str, f64)>> = BTreeMap::new();
    let mut weights = Weights::new();
    for (i, s) in market.frames[signal as usize].stocks.iter().enumerate() {
        weights.insert(s.id.clone(), PortfolioWeight::new(0.));
        let (group, float) = if let Some(b) = basket {
            let Some(member) = b.members.get(&s.id) else {
                continue;
            };
            (member.group.as_str(), member.float)
        } else {
            (s.id.as_str(), 1.)
        };
        let score = match &plan.method {
            Method::Full => s.price * s.shares,
            Method::Equal => 1.,
            Method::Float => s.price * s.shares * float,
            Method::Revenue(dates) => {
                let period = dates
                    .iter()
                    .filter(|((_, id), date)| id == &s.id && **date <= signal)
                    .map(|((month, _), _)| *month)
                    .max()
                    .ok_or_else(|| {
                        invalid(
                            "revenue",
                            format!("No public report for {} at month {signal}", s.id),
                        )
                    })?;
                market.frames[period as usize].stocks[i].revenue
            }
        };
        if !positive(score) {
            return Err(invalid(
                "score",
                format!("Invalid score for {} at month {signal}", s.id),
            ));
        }
        groups.entry(group).or_default().push((&s.id, score));
    }
    // One synthetic share per group lets the existing proportional allocator handle
    // cascading caps and feasibility. Split each result in the original score ratios.
    let totals: Vec<_> = groups
        .iter()
        .map(|(id, parts)| Stock {
            id: id.to_string(),
            shares: 1.,
            price: sum(parts.iter().map(|p| p.1)),
            ..Stock::default()
        })
        .collect();
    let rule = Strategy {
        cap: plan.group_cap,
        ..Strategy::default()
    };
    rule.validate(totals.len())?;
    let allocation = backtest::rules::decide(&totals, &rule, signal)?;
    for group in totals {
        for &(id, score) in &groups[group.id.as_str()] {
            let weight = allocation.targets[&group.id].value() * (score / group.price);
            if !positive(weight) {
                return Err(invalid("weight", "Member allocation underflow"));
            }
            weights.insert(id.to_owned(), PortfolioWeight::new(weight));
        }
    }
    Ok(weights)
}

fn drift(market: &Market, plan: &Plan, prior: &Close) -> Result<(Nav, BTreeMap<String, f64>)> {
    let month = prior.month + 1;
    let mut values = BTreeMap::new();
    for (old, new) in market.frames[prior.month as usize]
        .stocks
        .iter()
        .zip(&market.frames[month as usize].stocks)
    {
        let mut value = prior.weights[&new.id].value();
        if value > 0. {
            let a = plan
                .actions
                .get(&(month, new.id.clone()))
                .copied()
                .unwrap_or(Action {
                    split: 1.,
                    dividend: 0.,
                });
            value *= (new.price * a.split + a.dividend) / old.price;
            value *= prior.nav.value();
            if !positive(value) {
                return Err(invalid(
                    "drift",
                    "Invalid holding after corporate actions and price movement",
                ));
            }
        }
        values.insert(new.id.clone(), value);
    }
    let nav = sum(values.values().copied());
    if !positive(nav) {
        return Err(invalid("drift", "Invalid pre-trade NAV"));
    }
    Ok((Nav::new(nav), values))
}

fn charge(plan: &Plan, row: &mut Close) -> Result<()> {
    let gross = sum(row.orders.values().map(|x| x.abs()));
    let linear = |rate: Option<BasisPoints>| gross * (rate.map_or(0., BasisPoints::value) / 10000.);
    row.spread = TradingCost::new(linear(plan.spread) / 2.);
    row.slippage = TradingCost::new(linear(plan.slippage));
    if let Some(l) = &plan.liquidity {
        let mut impact = Vec::new();
        for (id, x) in &row.orders {
            let p = x.abs() / l.volume[id];
            if !p.is_finite() || l.limit.is_some_and(|limit| p > limit) {
                return Err(invalid(
                    "liquidity",
                    format!(
                        "Participation {p} unavailable for {id} at month {}",
                        row.month
                    ),
                ));
            }
            impact.push(x.abs() * (l.impact.value() / 10000.) * p.sqrt());
        }
        row.impact = TradingCost::new(sum(impact));
    }
    let total = sum([row.spread, row.slippage, row.impact].map(TradingCost::value));
    row.nav = row.pre_nav.after_cost(TradingCost::new(total));
    if !positive(row.nav.value()) {
        return Err(invalid(
            "costs",
            "Costs exhausted NAV or exceeded numeric range",
        ));
    }
    Ok(())
}

/// Compare final NAV to **one**, including any opening charges. Fees reduce the
/// whole post-trade account proportionally, using pre-fee order sizes.
pub fn run(market: &Market, plan: &Plan) -> Result<Vec<Close>> {
    validate(market, plan)?;
    let mut rows = Vec::new();
    for frame in &market.frames {
        let month = frame.month;
        let last = month as usize + 1 == market.frames.len();
        let (pre_nav, marked) = match rows.last() {
            None => (Nav::new(1.), BTreeMap::new()),
            Some(prior) => drift(market, plan, prior)?,
        };
        let scheduled =
            plan.reviews.contains(&month) && (!last || plan.terminal == Terminal::Scheduled);
        let signal = backtest::schedule::observation(month, scheduled, plan.lag);
        let sell = last && plan.terminal == Terminal::Liquidate;
        let weights = if let Some(t) = signal {
            targets(market, plan, t, month)?
        } else if sell {
            marked
                .keys()
                .map(|id| (id.clone(), PortfolioWeight::new(0.)))
                .collect()
        } else {
            let mut held = Weights::new();
            for (id, &value) in &marked {
                let w = value / pre_nav.value();
                if value > 0. && !positive(w) {
                    return Err(invalid("drift", "Holding underflow"));
                }
                held.insert(id.clone(), PortfolioWeight::new(w));
            }
            held
        };
        let mut orders = BTreeMap::new();
        if sell || (signal.is_some() && (month > 0 || plan.buy_opening)) {
            for (id, w) in &weights {
                // Normalizing an existing holding first can round an exact order
                // above a binding participation limit.
                let target = w.value() * pre_nav.value();
                if w.value() > 0. && !positive(target) {
                    return Err(invalid("orders", "Target outside numeric range"));
                }
                let amount = target - marked.get(id).copied().unwrap_or(0.);
                if amount != 0. {
                    if !amount.is_normal() {
                        return Err(invalid("orders", "Order outside numeric range"));
                    }
                    orders.insert(id.clone(), amount);
                }
            }
        }
        let mut row = Close {
            month,
            signal,
            pre_nav,
            orders,
            spread: TradingCost::new(0.),
            slippage: TradingCost::new(0.),
            impact: TradingCost::new(0.),
            nav: pre_nav,
            weights,
        };
        charge(plan, &mut row)?;
        rows.push(row);
    }
    Ok(rows)
}
