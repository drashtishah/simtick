//! Reconstruct a close from saved evidence without rerunning the generator.
use super::ids::RunId;
use super::io::load;
use super::sectors::Sectors;
use serde::Serialize;
use serde_json::{Value, json};
use simtick::{
    Error, Result,
    analysis::Pair,
    backtest::{Backtest, Record},
    experiment::{Comparison, Plan},
    generator::{Frame, Market},
    units::{Nav, PortfolioWeight, ReturnFraction},
};
use std::{collections::BTreeMap, path::Path};

pub(super) fn inspect(dir: &Path, seed: u64, month: Option<u32>) -> Result<Value> {
    let plan: Plan = load(&dir.join("plan.json"))?;
    if !plan.seeds.contains(&seed) {
        return Err(Error::new(
            "unknown_seed",
            "seed",
            format!("Seed {seed} was not run"),
            "Choose a seed from plan.json",
        ));
    }
    let dir = dir.join(seed.to_string());
    let Some(month) = month else {
        return Ok(json!(load::<Pair>(&dir.join("pair.json"))?));
    };

    let evidence = Evidence::read(&dir, &plan)?;
    let control = close(&evidence.control_market, &evidence.control, month)?;
    let variant = close(evidence.variant_market(), &evidence.variant, month)?;
    let mut result = json!({
        "seed": seed, "month": month, "control": control, "variant": variant,
        "net_return_delta": variant.net_return.value() - control.net_return.value()
    });
    if let Some(sectors) = Sectors::from_plan(&plan) {
        let exposure = sectors.at(&control, &variant)?;
        result["net_return_delta"] = json!(exposure.net_active_return);
        result["sector_exposure"] = json!(exposure);
    }
    Ok(result)
}

pub(super) struct Evidence {
    pub control_market: Market,
    separate_market: Option<Market>,
    pub control: Backtest,
    pub variant: Backtest,
}

impl Evidence {
    pub fn read(dir: &Path, plan: &Plan) -> Result<Self> {
        Ok(Self {
            control_market: load(&dir.join("market.json"))?,
            separate_market: match plan.comparison {
                Comparison::Rule { .. } => None,
                Comparison::Scenario { .. } | Comparison::SectorGrowth { .. } => {
                    Some(load(&dir.join("variant_market.json"))?)
                }
            },
            control: load(&dir.join("control.json"))?,
            variant: load(&dir.join("variant.json"))?,
        })
    }
    pub fn variant_market(&self) -> &Market {
        self.separate_market
            .as_ref()
            .unwrap_or(&self.control_market)
    }
}

#[derive(Serialize)]
pub(super) struct Close<'a> {
    #[serde(flatten)]
    pub(super) frame: &'a Frame,
    pub(super) record: &'a Record,
    #[serde(skip_serializing_if = "Option::is_none")]
    lagged_signal: Option<&'a Frame>,
    pub(super) opening_nav: Nav,
    pub(super) contributions: BTreeMap<&'a str, Contribution>,
    pub(super) gross_return: ReturnFraction,
    cost_return: ReturnFraction,
    pub(super) net_return: ReturnFraction,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) attribution_warning: Option<String>,
}

#[derive(Serialize)]
pub(super) struct Contribution {
    opening_price: f64,
    opening_weight: PortfolioWeight,
    price_return: Option<ReturnFraction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    currency_breakdown: Option<CurrencyBreakdown>,
    #[serde(skip_serializing_if = "Option::is_none")]
    currency_warning: Option<&'static str>,
    pub(super) contribution: ReturnFraction,
}

// Components of a stock's price return, before applying its portfolio weight.
#[derive(Serialize)]
struct CurrencyBreakdown {
    local_return: ReturnFraction,
    fx_return: ReturnFraction,
    interaction: ReturnFraction,
}

pub(super) fn close<'a>(
    market: &'a Market,
    backtest: &'a Backtest,
    month: u32,
) -> Result<Close<'a>> {
    let invalid = || {
        Error::new(
            "invalid_evidence",
            "month",
            format!("Incomplete or inconsistent history for month {month}"),
            "Verify the run and check the market and account records",
        )
    };
    let at = |m: u32| {
        let frame = market.frames.get(m as usize).ok_or_else(invalid)?;
        let record = backtest.records.get(m as usize).ok_or_else(invalid)?;
        if frame.month != m
            || record.month != m
            || frame.stocks.is_empty()
            || record.nav.value() <= 0.0
        {
            return Err(invalid());
        }
        Ok((frame, record))
    };
    if month as usize >= market.frames.len() {
        return Err(Error::new(
            "unknown_month",
            "month",
            format!("No market frame for month {month}"),
            "Choose month 0 through the last close in pair.json",
        ));
    }
    let (frame, record) = at(month)?;
    let mut contributions = BTreeMap::new();
    let mut opening_nav = Nav::new(1.0);
    // No price interval precedes the free endowment at month zero.
    if let Some(previous_month) = month.checked_sub(1) {
        let (previous_frame, previous_record) = at(previous_month)?;
        opening_nav = previous_record.nav;
        if previous_frame.stocks.len() != frame.stocks.len() {
            return Err(invalid());
        }
        for (previous_stock, stock) in previous_frame.stocks.iter().zip(&frame.stocks) {
            let opening_weight = *previous_record.weights.get(&stock.id).ok_or_else(invalid)?;
            let price_return = stock.price / previous_stock.price - 1.0;
            if previous_stock.id != stock.id
                || previous_stock.price <= 0.0
                || stock.price <= 0.0
                || (!price_return.is_finite() && opening_weight.value() != 0.)
            {
                return Err(invalid());
            }
            let currency_breakdown = match (&previous_stock.local, &stock.local) {
                (None, None) => None,
                (Some(before), Some(after)) if before.currency == after.currency => {
                    let spot = |f: &Frame| {
                        let world = f.world.as_ref()?;
                        let quotes = &world.currencies;
                        let home = quotes.get(&after.currency)?.usd_per_unit;
                        let base = quotes.get(&world.base_currency)?.usd_per_unit;
                        (home.is_normal() && home > 0. && base.is_normal() && base > 0.)
                            .then_some(home / base)
                    };
                    let local = after.price / before.price - 1.;
                    let fx = spot(frame).ok_or_else(invalid)?
                        / spot(previous_frame).ok_or_else(invalid)?
                        - 1.;
                    // An unheld stock can have an unrepresentable return.
                    let interaction = local * fx;
                    // Finite large offsetting components can erase a small gain.
                    let residual = local + fx + interaction - price_return;
                    (residual.is_finite() && residual.abs() <= 1e-12 * price_return.abs().max(1.))
                        .then(|| CurrencyBreakdown {
                            local_return: ReturnFraction::new(local),
                            fx_return: ReturnFraction::new(fx),
                            interaction: ReturnFraction::new(interaction),
                        })
                }
                _ => return Err(invalid()),
            };
            contributions.insert(
                stock.id.as_str(),
                Contribution {
                    currency_warning: (stock.local.is_some() && currency_breakdown.is_none())
                        .then_some("Cannot reconcile the local and FX components at account precision. Use the price return in the account currency."),
                    currency_breakdown,
                    opening_price: previous_stock.price,
                    opening_weight,
                    price_return: price_return
                        .is_finite()
                        .then_some(ReturnFraction::new(price_return)),
                    contribution: ReturnFraction::new(if opening_weight.value() == 0. {
                        0.
                    } else {
                        opening_weight.value() * price_return
                    }),
                },
            );
        }
    }
    let gross_return = record.pre_nav.return_since(opening_nav);
    let cost_return = ReturnFraction::new(-record.cost.value() / opening_nav.value());
    let net_return = record.nav.return_since(opening_nav);
    if ![gross_return, cost_return, net_return]
        .iter()
        .all(|r| r.value().is_finite())
    {
        return Err(invalid());
    }
    // Test the reported terms in stock-ID order. Scale to the net result:
    // large offsetting gains and fees can erase a material part of it.
    let attributed = contributions
        .values()
        .map(|c| c.contribution.value())
        .sum::<f64>()
        + cost_return.value();
    let tolerance = 1e-12 * net_return.value().abs().max(1.0);
    let attribution_warning = (!attributed.is_finite() || (attributed - net_return.value()).abs() > tolerance)
        .then(|| format!(
            "Stock contributions plus cost_return total {attributed}, but NAV implies {}. Check for lost precision before interpreting the contributions.", net_return.value()
        ));
    let lagged_signal = match record.signal_month {
        Some(signal_month) if signal_month > month => return Err(invalid()),
        Some(signal_month) if signal_month < month => Some(at(signal_month)?.0),
        _ => None,
    };
    Ok(Close {
        lagged_signal,
        frame,
        record,
        opening_nav,
        contributions,
        gross_return,
        cost_return,
        net_return,
        attribution_warning,
    })
}

/// Called with a freshly generated path whose records match the market frames.
pub(super) fn events(
    id: &RunId,
    seed: u64,
    arm: &str,
    market: &Market,
    backtest: &Backtest,
) -> Vec<Value> {
    market.frames.iter().zip(&backtest.records).map(|(frame, record)| {
        let event = if record.month == 0 { "initial" } else if record.rebalanced { "rebalance" } else { "hold" };
        let floors: Vec<_> = frame.stocks.iter().filter(|s| s.floor_applied).map(|s| &s.id).collect();
        let mut exclusions = BTreeMap::new();
        let mut capped = Vec::new();
        for (stock, reason) in &record.reasons {
            match reason.as_str() {
                "capped" => capped.push(stock),
                "nonpositive" | "outside_top_k" => { exclusions.insert(stock, reason); }
                _ => {}
            }
        }
        json!({
            "run_id": id, "seed": seed, "arm": arm, "month": record.month, "signal_month":record.signal_month, "phase": frame.phase,
            "severity": if floors.is_empty() { "info" } else { "warning" },
            "event": event, "valuation_floor": floors, "exclusions": exclusions, "capped": capped,
            "turnover": record.turnover, "cost": record.cost, "pre_nav": record.pre_nav, "nav": record.nav
        })
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use simtick::{
        backtest::{Strategy, Weighting, run},
        generator::Stock,
    };

    #[test]
    fn drift_and_reset_reconcile_to_the_previous_close() {
        // Same two-stock example as src/backtest/README.md.
        let market = Market {
            frames: (0..=2)
                .map(|month| Frame {
                    month,
                    stocks: vec![
                        Stock {
                            id: "A".into(),
                            shares: 1.,
                            price: f64::from(month + 1),
                            ..Default::default()
                        },
                        Stock {
                            id: "B".into(),
                            shares: 1.,
                            price: 1.,
                            floor_applied: month == 2,
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                })
                .collect(),
        };
        let path = run(
            &market,
            &Strategy {
                weighting: Weighting::Equal,
                rebalance_months: 2,
                cost_bps: simtick::units::BasisPoints::new(100.),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(close(&market, &path, 0).unwrap().contributions.is_empty());
        let last = close(&market, &path, 2).unwrap();
        assert_eq!(last.opening_nav.value(), 1.5);
        assert_eq!(last.contributions["A"].opening_weight.value(), 2. / 3.);
        assert!(
            (last.contributions["A"].contribution.value() + last.cost_return.value()
                - last.net_return.value())
            .abs()
                < 1e-12
        );
        assert!((last.net_return.value() - 0.33).abs() < 1e-12);
        assert!(close(&market, &path, 3).is_err());
        let log = events(
            &"00000000000000000001-1".to_owned().try_into().unwrap(),
            1,
            "control",
            &market,
            &path,
        );
        assert_eq!(log[0]["event"], "initial");
        assert_eq!(log[1]["event"], "hold");
        assert_eq!(log[2]["event"], "rebalance");
        assert_eq!(log[2]["severity"], "warning");
        assert_eq!(log[2]["valuation_floor"], json!(["B"]));
    }

    #[test]
    fn an_unheld_extreme_price_cannot_change_the_portfolio() {
        let market = Market {
            frames: [1e-300, 1e300]
                .into_iter()
                .enumerate()
                .map(|(month, price)| Frame {
                    month: month as u32,
                    stocks: vec![
                        Stock {
                            id: "A".into(),
                            price: 1.,
                            shares: 1.,
                            ..Default::default()
                        },
                        Stock {
                            id: "B".into(),
                            price,
                            shares: 1.,
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                })
                .collect(),
        };
        let path = run(
            &market,
            &Strategy {
                top_k: Some(1),
                rebalance_months: 2,
                ..Default::default()
            },
        )
        .unwrap();
        let c = close(&market, &path, 1).unwrap();
        assert_eq!(c.record.nav.value(), 1.);
        assert_eq!(c.record.pre_weights["B"].value(), 0.);
        assert_eq!(c.contributions["B"].contribution.value(), 0.);
        assert_eq!(c.contributions["B"].price_return, None);
        assert_eq!(
            json!(c)["contributions"]["B"].get("price_return"),
            Some(&Value::Null)
        );
    }
}
