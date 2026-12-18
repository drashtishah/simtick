use simtick::{
    generator::generate,
    scenario::{Noise, Scenario},
    stress::{Emissions::*, Hazard, History, Link, Trigger::*},
};

fn example() -> Scenario {
    serde_json::from_str(include_str!("../scenarios/carbon.json")).unwrap()
}

fn flat() -> Scenario {
    let mut s = example();
    s.noise = Noise {
        market: 0.,
        company: 0.,
        sector: 0.,
    };
    for p in &mut s.phases {
        p.monthly_growth = 0.;
    }
    s
}

fn close(x: f64, y: f64) {
    assert!((x - y).abs() < 1e-12 * y.abs().max(1.), "{x} versus {y}");
}

#[test]
fn announcement_moves_the_price_once_and_duration_matters() {
    let mut s = flat();
    s.phases[1].months = 1;
    for expiry in [Some(8), None] {
        s.phases[2].carbon_price = if expiry.is_some() { 0. } else { 50. };
        let h = History::new(&s, 7).unwrap();
        let expected = h.quotes("kiln", 6, expiry).unwrap();
        let surprise = h.quotes("kiln", 7, expiry).unwrap();
        let cost = if expiry.is_some() {
            40_000. / 12. * 144. / 145. / 1e6
        } else {
            0.48
        };
        assert_eq!(&expected[..6], &surprise[..6]);
        assert_eq!(surprise[6].expected, 24.);
        close(expected[6].expected, 24. - cost * 144. / 145.);
        // Predict implementation from the prior quote, with just discount roll.
        close(expected[7].bill_pv, expected[6].bill_pv * 145. / 144.);
        assert_eq!(&expected[7..], &surprise[7..]);
        close(expected[7].fixed, 23.52);
        close(expected[7].expected, 24. - cost);
        close(
            expected[8].expected,
            if expiry.is_some() { 24. } else { 23.52 },
        );
        assert!(h.quotes("kiln", 8, expiry).is_err());
        assert!(h.quotes("kiln", 6, Some(7)).is_err());
        assert!(
            h.quotes("kiln", 6, if expiry.is_some() { None } else { Some(8) })
                .is_err()
        );
    }
}

#[test]
fn only_policy_news_can_reach_back_to_announcement() {
    let mut s = example();
    let before = History::new(&s, 7)
        .unwrap()
        .quotes("kiln", 2, None)
        .unwrap();
    s.phases[1].monthly_growth = 0.5;
    let h = History::new(&s, 7).unwrap();
    let after = h.quotes("kiln", 2, None).unwrap();
    assert_eq!(&before[..7], &after[..7]);
    assert_ne!(before[7].annual_sales, after[7].annual_sales);
    let temporary = h.quotes("kiln", 2, Some(13)).unwrap();
    for (m, t) in after.iter().zip(temporary) {
        assert_eq!(m.annual_sales, t.annual_sales);
        assert_eq!(m.fixed, t.fixed);
    }
    assert!(after[12].bill_pv > 0.47);
    close(h.quotes("thread", 0, None).unwrap()[6].bill_pv, 0.);
    assert!(h.quotes("missing", 2, None).is_err());
}

fn distressed() -> Scenario {
    let mut s = flat();
    s.companies.retain(|c| c.id == "kiln" || c.id == "thread");
    for p in &mut s.phases {
        p.months = 1;
    }
    s.phases[0].carbon_price = 2500.;
    s.phases[1].carbon_price = 0.;
    s.phases[1].monthly_growth = 0.1;
    s.phases[2].carbon_price = 0.;
    s
}

#[test]
fn floor_rebound_is_lost_after_exit() {
    let mut s = distressed();
    let h = History::new(&s, 7).unwrap();
    let w = h.exits(NonpositiveEarnings, 0.1).unwrap();
    assert_eq!(w[1].new_exits, 1);
    close(w[1].floor, 6.24 / 30.);
    close(w[1].write_off, 0.2);
    close(w[1].hold_cash, 0.28);
    close(w[1].reinvest, 0.28);
    close(w[2].floor, 1.1);
    close(w[2].write_off, 0.22);
    close(w[2].hold_cash, 0.30);
    close(w[2].reinvest, 0.308);
    assert!(h.exits(BindingFloor, f64::NAN).is_err());

    // Positive earnings can still bind the floor.
    s.phases[0].carbon_price = 2490.;
    let h = History::new(&s, 7).unwrap();
    let keep = h.exits(NonpositiveEarnings, 0.).unwrap();
    let exit = h.exits(BindingFloor, 0.).unwrap();
    assert_eq!(keep[1].new_exits, 0);
    assert_eq!(exit[1].new_exits, 1);
    close(keep[2].write_off, 1.10);
    close(exit[2].reinvest, 0.22);
}

#[test]
fn second_default_settles_the_reinvested_shares_then_holds_cash() {
    let mut s = distressed();
    s.companies[1].tonnes = 60.;
    s.phases[1].monthly_growth = 0.;
    s.phases[1].carbon_price = 5000.;
    let w = History::new(&s, 7)
        .unwrap()
        .exits(NonpositiveEarnings, 0.1)
        .unwrap();
    // Thread closes at $3m. Kiln pays $2.4m, buying 80% more Thread.
    for row in &w[2..] {
        close(row.write_off, 0.);
        close(row.hold_cash, 2.7 / 30.);
        close(row.reinvest, 0.54 / 30.);
    }
    assert_eq!(w[3].new_exits, 0);
    close(w[3].floor, 1.);
}

fn flood() -> Hazard<'static> {
    Hazard {
        regions: [
            ("kiln", "east"),
            ("forge", "west"),
            ("loom", "west"),
            ("thread", "west"),
        ]
        .into(),
        affected: "east",
        lost_fraction: 0.2,
    }
}

#[test]
fn isolate_location_supplier_intensity_and_demand() {
    let s = flat();
    let h = History::new(&s, 7).unwrap();
    let flood = flood();
    let link = Link {
        supplier: "kiln",
        buyer: "loom",
        dependent_fraction: 0.5,
    };
    let base = h.climate(7, false, None, None, Fixed).unwrap();
    let physical = h.climate(7, false, Some(&flood), None, Fixed).unwrap();
    let policy = h.climate(7, true, None, None, Fixed).unwrap();
    let joint = h.climate(7, true, Some(&flood), None, Fixed).unwrap();
    assert_eq!(&policy[1..], &joint[1..]);
    assert_eq!(&base[1..], &physical[1..]);
    for (obs, earnings) in [
        (&base, 2e6),
        (&physical, 1.6e6),
        (&policy, 1.96e6),
        (&joint, 1.56e6),
    ] {
        close(obs[0].annual_earnings, earnings);
    }
    assert_eq!(policy, h.climate(7, true, None, Some(link), Fixed).unwrap());
    let linked = h.climate(7, true, Some(&flood), Some(link), Fixed).unwrap();
    close(linked[2].units, 3.6e6);
    assert_eq!(&linked[..2], &joint[..2]);
    assert_eq!(linked[3], joint[3]);
    let output = |e| {
        h.climate(
            7,
            true,
            Some(&flood),
            Some(link),
            PerUnit {
                demand_elasticity: e,
            },
        )
        .unwrap()
    };
    let fixed_demand = output(0.);
    close(fixed_demand[0].units, 8e6);
    close(fixed_demand[0].tonnes, 800.);
    close(fixed_demand[0].gross_bill, 40_000.);
    close(fixed_demand[0].annual_earnings, 1_568_000.);
    let elastic = output(1.);
    close(elastic[0].surcharge_per_unit, 0.001);
    close(elastic[0].annual_receipts, 8e6);
    close(elastic[0].units, 8e6 / 1.001);
    close(elastic[0].tonnes, 800. / 1.001);
    close(elastic[0].annual_earnings, 1_568_000. / 1.001);
    assert_eq!(elastic[3], base[3]);
}

#[test]
fn noisy_control_matches_generation_and_complete_outage_cannot_pass_costs() {
    let s = example();
    let market = generate(&s, 7).unwrap();
    let h = History::new(&s, 7).unwrap();
    let control = h.climate(7, true, None, None, Fixed).unwrap();
    for (a, b) in control.iter().zip(&market.frames[7].stocks) {
        assert_eq!(a.units, b.revenue);
        close(a.annual_earnings, b.earnings);
    }
    let mut outage = flood();
    outage.lost_fraction = 1.;
    let stopped = h.climate(7, true, Some(&outage), None, Fixed).unwrap();
    close(stopped[0].annual_receipts, 0.);
    close(stopped[0].annual_earnings, -50_000.);
    let clean = h
        .climate(
            7,
            true,
            Some(&outage),
            None,
            PerUnit {
                demand_elasticity: 1.,
            },
        )
        .unwrap();
    close(clean[0].gross_bill, 0.);
    let bad = Link {
        supplier: "kiln",
        buyer: "kiln",
        dependent_fraction: 0.5,
    };
    assert!(h.climate(7, true, None, Some(bad), Fixed).is_err());
    assert!(
        h.climate(
            7,
            true,
            None,
            None,
            PerUnit {
                demand_elasticity: -1.
            }
        )
        .is_err()
    );
    outage.regions.remove("forge");
    assert!(h.climate(7, true, Some(&outage), None, Fixed).is_err());
}

#[test]
fn localize_the_flood_then_measure_the_policy_interaction() {
    let s = flat();
    let h = History::new(&s, 7).unwrap();
    let mut hazard = flood();
    let outputs = PerUnit {
        demand_elasticity: 0.,
    };
    let results = |tax, event| h.climate(7, tax, event, None, outputs).unwrap();
    let dry = results(false, None);
    let taxed = results(true, None);
    let wet = results(false, Some(&hazard));
    let both = results(true, Some(&hazard));
    let dry_bill = dry[0].annual_earnings - taxed[0].annual_earnings;
    let wet_bill = wet[0].annual_earnings - both[0].annual_earnings;
    close(dry_bill - wet_bill, 8000.);
    // Exchange only the affected location. Industry membership stays fixed.
    hazard.affected = "west";
    let west = h.climate(7, true, Some(&hazard), None, outputs).unwrap();
    assert_eq!(west[0], taxed[0]);
    close(west[1].units, 4e6);
    close(west[3].units, 2.4e6);
}

#[test]
fn temporary_break_even_need_not_bind_the_expected_price_floor() {
    let mut s = distressed();
    let h = History::new(&s, 7).unwrap();
    let one = h.quotes("kiln", 1, Some(2)).unwrap();
    close(one[1].fixed, 0.24);
    close(one[1].expected, 24. - 24. / 145.);
    for phase in &mut s.phases {
        phase.carbon_price = 2500.;
    }
    let forever = History::new(&s, 7)
        .unwrap()
        .quotes("kiln", 1, None)
        .unwrap();
    close(forever[1].expected, 0.24);
}

#[test]
fn climate_and_perpetual_quotes_use_the_generators_break_even_rule() {
    for (id, i, pass, charge) in [
        ("forge", 1, 0.8, 2500.),
        ("kiln", 0, 0.9999999999999999, 1.35e19),
    ] {
        let mut s = flat();
        s.companies[i].pass_through = pass;
        for p in &mut s.phases[1..] {
            p.carbon_price = charge;
        }
        let market = generate(&s, 7).unwrap();
        let stock = &market.frames[7].stocks[i];
        let h = History::new(&s, 7).unwrap();
        assert_eq!(stock.earnings, 0.);
        assert_eq!(
            h.climate(7, true, None, None, Fixed).unwrap()[i].annual_earnings,
            stock.earnings
        );
        assert_eq!(h.quotes(id, 7, None).unwrap()[7].expected, stock.price);
    }
}
