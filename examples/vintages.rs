//! A synthetic monthly research account. Resolve facts at the signal, then let
//! Simtick hold, trade and charge costs at the next close.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use simtick::{
    backtest::{self, Expr, Strategy, Weighting},
    generator::{Frame, Market, Stock},
    units::BasisPoints,
};
use std::{collections::BTreeMap, env, error::Error, fs};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Study {
    cost_bps: f64,
    closes: Vec<Close>,
    reports: Vec<Report>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Close {
    at: String,
    quotes: Vec<Quote>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Quote {
    issuer: String,
    price: f64,
}

#[derive(Deserialize, Clone, Copy, Ord, PartialOrd, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Field {
    Earnings,
    Revenue,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    issuer: String,
    period: String,
    field: Field,
    revision: u32,
    value: f64,
    published_at: String,
    received_at: String,
}

// Fixed-width UTC instants compare chronologically. Reject invalid dates,
// fractional seconds and alternate offsets before using that ordering.
fn month(at: &str) -> Result<u32> {
    let invalid = "expected a valid UTC instant YYYY-MM-DDTHH:MM:SSZ";
    if at.len() != 20
        || !at
            .bytes()
            .zip(b"0000-00-00T00:00:00Z")
            .all(|(c, &pattern)| {
                if pattern == b'0' {
                    c.is_ascii_digit()
                } else {
                    c == pattern
                }
            })
    {
        return Err(invalid.into());
    }
    let year: u32 = at[..4].parse()?;
    let m: u32 = at[5..7].parse()?;
    let day: u32 = at[8..10].parse()?;
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let last = match m {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    };
    if year == 0
        || day == 0
        || day > last
        || &at[11..13] > "23"
        || &at[14..16] > "59"
        || &at[17..19] > "59"
    {
        return Err(invalid.into());
    }
    Ok(year * 12 + m)
}

fn end_month(period: &str) -> Result<u32> {
    let invalid = "expected a completed calendar quarter YYYY-Q1 through YYYY-Q4";
    if period.len() != 7
        || !period.as_bytes()[..4].iter().all(u8::is_ascii_digit)
        || !period[4..].starts_with("-Q")
        || !matches!(period.as_bytes()[6], b'1'..=b'4')
    {
        return Err(invalid.into());
    }
    let year: u32 = period[..4].parse()?;
    if year == 0 {
        return Err(invalid.into());
    }
    Ok(year * 12 + 3 * period[6..].parse::<u32>()?)
}

type History<'a> = BTreeMap<&'a str, BTreeMap<(&'a str, Field, u32), &'a Report>>;

impl Study {
    fn validate(&self) -> Result<History<'_>> {
        if !(2..=600).contains(&self.closes.len()) || self.reports.len() > 100_000 {
            return Err("use 2–600 closes and at most 100000 reports".into());
        }
        let mut prev = None;
        for close in &self.closes {
            let current = month(&close.at)?;
            if prev.is_some_and(|p| p + 1 != current) {
                return Err("expected consecutive monthly closes".into());
            }
            prev = Some(current);
        }
        let mut history = History::new();
        for q in &self.closes[0].quotes {
            history.entry(&q.issuer).or_default();
        }
        for r in &self.reports {
            if month(&r.published_at)? <= end_month(&r.period)? {
                return Err("publication before quarter end".into());
            }
            month(&r.received_at)?;
            if r.received_at < r.published_at {
                return Err("receipt before publication".into());
            }
            if r.field == Field::Revenue && r.value <= 0. {
                return Err("expected positive revenue".into());
            }
            let group = history.get_mut(r.issuer.as_str()).ok_or("unknown issuer")?;
            let key = (r.period.as_str(), r.field, r.revision);
            if group.insert(key, r).is_some() {
                return Err("duplicate revision".into());
            }
        }
        for group in history.values() {
            let mut prior: Option<&Report> = None;
            for &r in group.values() {
                if prior.is_some_and(|p| {
                    p.period == r.period && p.field == r.field && p.published_at >= r.published_at
                }) {
                    return Err("revisions must advance publication time".into());
                }
                prior = Some(r);
            }
        }
        Ok(history)
    }
}

#[derive(Clone, Copy)]
enum Feed {
    Public,
    Vendor,
}

impl Feed {
    fn available(self, r: &Report) -> &str {
        match self {
            Self::Public => &r.published_at,
            Self::Vendor => &r.received_at,
        }
    }

    fn fact(self, r: &Report) -> Value {
        json!({"value":r.value,"revision":r.revision,"published_at":r.published_at,
               "available_at":self.available(r)})
    }

    fn snapshot(self, history: &History, close: &Close, month: u32) -> Result<(Frame, Value)> {
        let mut stocks = Vec::new();
        let mut observed = json!({});
        for q in &close.quotes {
            // Descending period, then newest *visible* revision of each field.
            // An old delivery arriving later cannot overwrite an amendment.
            let group = history
                .get(q.issuer.as_str())
                .ok_or("unknown issuer in quotes")?;
            let mut period = "";
            let mut earnings = None;
            let mut revenue = None;
            let mut latest = None;
            for &r in group.values().rev() {
                if self.available(r) > close.at.as_str() {
                    continue;
                }
                latest.get_or_insert(r.period.as_str());
                if period != r.period {
                    period = &r.period;
                    earnings = None;
                    revenue = None;
                }
                match r.field {
                    Field::Earnings => earnings.get_or_insert(r),
                    Field::Revenue => revenue.get_or_insert(r),
                };
                if earnings.is_some() && revenue.is_some() {
                    break;
                }
            }
            let (Some(e), Some(s)) = (earnings, revenue) else {
                return Err(format!("no complete quarter for {} at {}", q.issuer, close.at).into());
            };
            observed[&q.issuer] = json!({"period":period,"latest_visible_period":latest,
                "earnings":self.fact(e),"revenue":self.fact(s)});
            stocks.push(Stock {
                id: q.issuer.clone(),
                price: q.price,
                shares: 1.,
                earnings: e.value,
                revenue: s.value,
                ..Stock::default()
            });
        }
        Ok((
            Frame {
                month,
                stocks,
                ..Frame::default()
            },
            observed,
        ))
    }

    fn run(self, study: &Study, history: &History, strategy: &Strategy) -> Result<Value> {
        let mut frames = Vec::new();
        let mut facts = Vec::new();
        for (i, close) in study.closes.iter().enumerate() {
            let (frame, snapshot) = self.snapshot(history, close, i as u32)?;
            frames.push(frame);
            facts.push(snapshot);
        }
        let account = backtest::run(&Market { frames }, strategy)?;
        let mut decisions = Vec::new();
        for row in &account.records {
            let signal = row.signal_month.ok_or("expected monthly decision")? as usize;
            let fill = &study.closes[row.month as usize];
            decisions.push(json!({
                "event":if row.month==0 {"opening_endowment"} else {"rebalance"},
                "signal_at":study.closes[signal].at,"fill_at":fill.at,"quotes":fill.quotes,
                "observed":facts[signal],"record":row
            }));
        }
        Ok(
            json!({"decisions":decisions,"final_nav":account.records.last().ok_or("empty account")?.nav.value()}),
        )
    }
}

fn main() -> Result<()> {
    let path = env::args_os().nth(1).ok_or("expected reports.json")?;
    let bytes = fs::read(path)?;
    let study: Study = serde_json::from_slice(&bytes)?;
    let raw: Value = serde_json::from_slice(&bytes)?;
    if !raw.is_object()
        || raw["closes"].as_array().is_none_or(|rows| {
            rows.iter().any(|c| {
                !c.is_object()
                    || c["quotes"]
                        .as_array()
                        .is_none_or(|qs| qs.iter().any(|q| !q.is_object()))
            })
        })
        || raw["reports"]
            .as_array()
            .is_none_or(|rows| rows.iter().any(|r| !r.is_object()))
    {
        return Err("use named objects for the study, closes, quotes and reports".into());
    }
    let history = study.validate()?;
    let strategy = Strategy {
        weighting: Weighting::Score(Expr::Div(Box::new([Expr::Earnings, Expr::Revenue]))),
        top_k: Some(1),
        signal_lag_months: 1,
        cost_bps: BasisPoints::new(study.cost_bps),
        ..Strategy::default()
    };
    let public = Feed::Public.run(&study, &history, &strategy)?;
    let vendor = Feed::Vendor.run(&study, &history, &strategy)?;
    if public["decisions"][0]["record"]["weights"] != vendor["decisions"][0]["record"]["weights"] {
        return Err("start with matching opening positions".into());
    }
    let delta = vendor["final_nav"].as_f64().ok_or("invalid vendor NAV")?
        - public["final_nav"].as_f64().ok_or("invalid public NAV")?;
    println!(
        "{}",
        json!({"strategy":strategy,"public":public,"vendor":vendor,"vendor_minus_public_nav":delta})
    );
    Ok(())
}
