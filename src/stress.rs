//! Opt-in diagnostics for a single seeded history. These never write new Market
//! prices or create tradable signals. See docs/research/stress.md.
use crate::{
    Error, Result,
    generator::{Market, annual_earnings, generate},
    scenario::Scenario,
};
use std::collections::BTreeMap;

fn invalid(field: &str, hint: &str) -> Error {
    Error::new("invalid_stress", field, "Invalid stress comparison", hint)
}

fn check(values: &[f64]) -> Result<()> {
    if values.iter().any(|x| !x.is_finite() || x.is_subnormal()) {
        return Err(invalid("range", "Use moderate amounts and rates"));
    }
    Ok(())
}

/// Keep one validated, immutable path for every comparison.
pub struct History<'a> {
    scenario: &'a Scenario,
    market: Market,
}

#[derive(Debug, PartialEq)]
pub struct Quote {
    pub month: u32,
    pub annual_sales: f64,
    /// USD per share under the generated fixed multiple.
    pub fixed: f64,
    /// USD per share, after the same 1% floor.
    pub expected: f64,
    /// Unfloored cost PV per share, including months beyond this history.
    pub bill_pv: f64,
}

impl<'a> History<'a> {
    pub fn new(scenario: &'a Scenario, seed: u64) -> Result<Self> {
        if matches!(
            scenario.generation,
            crate::scenario::Generation::International { .. }
        ) {
            return Err(invalid(
                "generation",
                "Use the paired international backtest. Single-market diagnostics assume a fixed USD floor",
            ));
        }
        Ok(Self {
            scenario,
            market: generate(scenario, seed)?,
        })
    }

    fn index(&self, id: &str) -> Result<usize> {
        self.scenario
            .companies
            .iter()
            .position(|c| c.id == id)
            .ok_or_else(|| invalid("id", "Use an existing firm"))
    }

    /// A single constant charge, inferred from the phases. Announcement may
    /// be at opening. Expiry is the first untaxed month, None means forever.
    pub fn quotes(&self, id: &str, announcement: u32, expiry: Option<u32>) -> Result<Vec<Quote>> {
        let i = self.index(id)?;
        let c = &self.scenario.companies[i];
        let frames = &self.market.frames;
        let first = frames
            .iter()
            .find(|f| f.carbon_price > 0.)
            .ok_or_else(|| invalid("charge", "Include a positive policy rate"))?;
        let start = first.month;
        if announcement > start
            || frames.iter().any(|f| {
                let active = f.month >= start && expiry.is_none_or(|end| f.month < end);
                f.carbon_price != if active { first.carbon_price } else { 0. }
            })
        {
            return Err(invalid(
                "schedule",
                "Announce by implementation and match one rate through expiry",
            ));
        }
        // The known rate and fixed exposure determine every bill. No later
        // sales observation enters today's price. Monthly rate 1/(12*PE)
        // makes the perpetual bill worth exactly PE times the annual flow.
        let log_growth = ((1. / c.pe) / 12.).ln_1p();
        let perpetual = c.tonnes * first.carbon_price;
        check(&[log_growth, perpetual])?;
        let floor = frames[0].stocks[i].equity_value * 0.01;
        frames
            .iter()
            .map(|f| {
                let s = &f.stocks[i];
                let from = start.max(f.month);
                let annual_equivalent =
                    if f.month < announcement || expiry.is_some_and(|end| end <= from) {
                        0.
                    } else {
                        let duration = expiry
                            .map_or(1., |end| -(-log_growth * f64::from(end - from)).exp_m1());
                        perpetual * duration * (-log_growth * f64::from(from - f.month)).exp()
                    };
                let (earnings, _) =
                    annual_earnings(s.revenue * c.margin, annual_equivalent, c.pass_through);
                let raw = earnings * c.pe;
                let expected = raw.max(floor) / c.shares;
                let bill_pv = annual_equivalent * (1. - c.pass_through) * c.pe / c.shares;
                check(&[raw, expected, bill_pv])?;
                Ok(Quote {
                    month: f.month,
                    annual_sales: s.revenue,
                    fixed: s.price,
                    expected,
                    bill_pv,
                })
            })
            .collect()
    }
}

#[derive(Clone, Copy)]
pub enum Trigger {
    BindingFloor,
    NonpositiveEarnings,
}

/// Fixed opening share counts. All wealth levels in units of initial wealth.
#[derive(Debug)]
pub struct Wealth {
    pub month: u32,
    pub new_exits: usize,
    pub floor: f64,
    pub write_off: f64,
    pub hold_cash: f64,
    pub reinvest: f64,
}

impl History<'_> {
    /// Permanent removal at the first trigger. Pay a fraction of last month's
    /// mark. Buy survivors at this close in proportion to their capitalizations.
    pub fn exits(&self, trigger: Trigger, recovery: f64) -> Result<Vec<Wealth>> {
        if !(0.0..=1.0).contains(&recovery) {
            return Err(invalid("recovery", "Choose a fraction from zero to one"));
        }
        let frames = &self.market.frames;
        let mut gone = vec![false; self.scenario.companies.len()];
        let opening: f64 = frames[0].stocks.iter().map(|s| s.equity_value).sum();
        check(&[opening])?;
        let (mut cash, mut lots, mut residual) = (0., 1., 0.);
        let mut path = Vec::with_capacity(frames.len());
        for (t, f) in frames.iter().enumerate() {
            let (mut new_exits, mut live, mut payout, mut total) = (0, 0., 0., 0.);
            for (i, s) in f.stocks.iter().enumerate() {
                total += s.equity_value;
                if gone[i] {
                    continue;
                }
                let failed = match trigger {
                    Trigger::BindingFloor => s.floor_applied,
                    Trigger::NonpositiveEarnings => s.earnings <= 0.,
                };
                if t > 0 && failed {
                    gone[i] = true;
                    new_exits += 1;
                    payout += recovery * frames[t - 1].stocks[i].equity_value;
                } else {
                    live += s.equity_value;
                }
            }
            cash += payout;
            let reinvest = residual + lots * (live + payout);
            if live > 0. {
                if payout > 0. {
                    lots += lots * (payout / live);
                }
            } else {
                // No eligible security remains. Keep the last settlement.
                residual = reinvest;
                lots = 0.;
            }
            let row = Wealth {
                month: f.month,
                new_exits,
                floor: total / opening,
                write_off: live / opening,
                hold_cash: (live + cash) / opening,
                reinvest: reinvest / opening,
            };
            check(&[lots, row.floor, row.write_off, row.hold_cash, row.reinvest])?;
            path.push(row);
        }
        Ok(path)
    }
}

/// One region per firm. A supplier transmits only its direct physical loss.
pub struct Hazard<'a> {
    pub regions: BTreeMap<&'a str, &'a str>,
    pub affected: &'a str,
    pub lost_fraction: f64,
}

#[derive(Clone, Copy)]
pub struct Link<'a> {
    pub supplier: &'a str,
    pub buyer: &'a str,
    pub dependent_fraction: f64,
}

#[derive(Clone, Copy)]
pub enum Emissions {
    Fixed,
    /// Annual tonnes proportional to units sold. Use zero to isolate output.
    PerUnit {
        demand_elasticity: f64,
    },
}

#[derive(Debug, PartialEq)]
pub struct Operations {
    pub id: String,
    /// Annual units at a pre-charge price of USD 1 each.
    pub units: f64,
    pub tonnes: f64,
    pub surcharge_per_unit: f64,
    pub annual_receipts: f64,
    pub gross_bill: f64,
    pub annual_earnings: f64,
}

impl History<'_> {
    /// A one-month snapshot. Policy uses the frame's USD/tonne rate.
    pub fn climate(
        &self,
        month: u32,
        policy: bool,
        hazard: Option<&Hazard<'_>>,
        link: Option<Link<'_>>,
        emissions: Emissions,
    ) -> Result<Vec<Operations>> {
        let f = self
            .market
            .frames
            .get(month as usize)
            .ok_or_else(|| invalid("month", "Use an observed month"))?;
        let firms = &self.scenario.companies;
        let mut damage = vec![0.; firms.len()];
        if let Some(h) = hazard {
            if h.regions.len() != firms.len()
                || !h.regions.values().any(|r| *r == h.affected)
                || !(0.0..=1.).contains(&h.lost_fraction)
            {
                return Err(invalid(
                    "hazard",
                    "Match a region and specify a loss from zero to one",
                ));
            }
            for (i, c) in firms.iter().enumerate() {
                let region = h
                    .regions
                    .get(c.id.as_str())
                    .filter(|r| !r.trim().is_empty())
                    .ok_or_else(|| invalid("regions", "Locate each company exactly once"))?;
                if *region == h.affected {
                    damage[i] = h.lost_fraction;
                }
            }
        }
        let mut supply = vec![1.; firms.len()];
        if let Some(l) = link {
            if l.supplier == l.buyer || !(0.0..=1.).contains(&l.dependent_fraction) {
                return Err(invalid(
                    "link",
                    "Use distinct firms and a dependency from zero to one",
                ));
            }
            supply[self.index(l.buyer)?] -= damage[self.index(l.supplier)?] * l.dependent_fraction;
        }
        let rate = if policy { f.carbon_price } else { 0. };
        firms
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let capacity = f.stocks[i].revenue * (1. - damage[i]) * supply[i];
                let (units, tonnes, surcharge) = match emissions {
                    Emissions::Fixed => {
                        let extra = if capacity == 0. {
                            0.
                        } else {
                            c.tonnes * rate * c.pass_through / capacity
                        };
                        (capacity, c.tonnes, extra)
                    }
                    Emissions::PerUnit {
                        demand_elasticity: e,
                    } => {
                        if !e.is_finite() || e < 0. {
                            return Err(invalid(
                                "elasticity",
                                "Use a finite nonnegative elasticity magnitude",
                            ));
                        }
                        let intensity = c.tonnes / c.revenue;
                        let extra = intensity * rate * c.pass_through;
                        let units = capacity * (-e * extra.ln_1p()).exp();
                        (units, units * intensity, extra)
                    }
                };
                let gross_bill = tonnes * rate;
                let passed = if units > 0. { c.pass_through } else { 0. };
                let annual_receipts = units + gross_bill * passed;
                let (annual_earnings, _) = annual_earnings(units * c.margin, gross_bill, passed);
                check(&[
                    units,
                    tonnes,
                    surcharge,
                    gross_bill,
                    annual_receipts,
                    annual_earnings,
                ])?;
                if (capacity > 0. && units == 0.) || (units > 0. && c.tonnes > 0. && tonnes == 0.) {
                    return Err(invalid("range", "Reduce the demand or emissions scale"));
                }
                Ok(Operations {
                    id: c.id.clone(),
                    units,
                    tonnes,
                    surcharge_per_unit: surcharge,
                    annual_receipts,
                    gross_bill,
                    annual_earnings,
                })
            })
            .collect()
    }
}
