use super::io::parse;
use clap::ValueEnum;
use simtick::{
    Result,
    analysis::Metric,
    backtest::{Strategy, Weighting},
    experiment::{Comparison, PhaseField, Plan, StrategyField},
};

#[derive(Clone, Copy, ValueEnum)]
pub(super) enum Example {
    Cap,
    Carbon,
    Custom,
    Lag,
    Sector,
    SectorNeutral,
    International,
    Regional,
}

pub(super) fn example(which: Example) -> Result<Plan> {
    let control = Strategy::default();
    let mut plan = Plan {
        schema_version: 1,
        question:
            "Does a 40% stock cap reduce concentration through a rally, selloff and recovery?"
                .into(),
        hypothesis: "Mean holding-period HHI falls under the cap.".into(),
        primary: Metric::MeanHhi,
        seeds: vec![7, 19, 42],
        scenario: parse(include_bytes!("../../scenarios/carbon.json"))?,
        control: control.clone(),
        comparison: Comparison::Rule {
            field: StrategyField::Cap,
            variant: Strategy {
                cap: Some(simtick::units::PortfolioWeight::new(0.4)),
                ..control.clone()
            },
        },
    };
    match which {
        Example::Cap => {}
        Example::SectorNeutral => {
            return parse(include_bytes!(
                "../../research/projects/sector-neutral/plan.json"
            ));
        }
        Example::International | Example::Regional => {
            let regional = matches!(which, Example::Regional);
            plan.scenario = plan
                .scenario
                .with_generation(super::modes::international(regional)?)?;
            plan.question = "Does a 40% stock cap reduce concentration for a USD investor with unhedged foreign holdings?".into();
            if regional {
                plan.question="Does a 40% stock cap reduce concentration for a EUR investor with a shared European factor?".into();
            }
            super::modes::label_periods(&mut plan.scenario);
        }
        Example::Sector => {
            plan.question = "Does a 40% stock cap soften a one-month materials selloff?".into();
            plan.hypothesis = "The cap reduces exposure to materials and limits the loss.".into();
            plan.primary = Metric::NetReturn;
            plan.seeds = vec![7];
            plan.scenario.noise = simtick::scenario::Noise {
                market: 0.,
                sector: 0.,
                company: 0.,
            };
            plan.scenario.phases.truncate(1);
            let phase = &mut plan.scenario.phases[0];
            phase.name = "selloff".into();
            phase.months = 1;
            phase.monthly_growth = 0.;
            phase.carbon_price = 0.;
            phase.sector_growth.insert("materials".into(), -0.028);
            plan.control.cost_bps = simtick::units::BasisPoints::new(0.);
            if let Comparison::Rule { variant, .. } = &mut plan.comparison {
                variant.cost_bps = plan.control.cost_bps;
            }
        }
        Example::Carbon => {
            plan.question =
                "How does an unexpected carbon charge change the market portfolio's net return?"
                    .into();
            plan.hypothesis = "The charge reduces earnings and the portfolio's net return.".into();
            plan.primary = Metric::NetReturn;
            let values = plan
                .scenario
                .phases
                .iter_mut()
                .map(|p| std::mem::take(&mut p.carbon_price))
                .collect();
            plan.comparison = Comparison::Scenario {
                field: PhaseField::CarbonPrice,
                values,
            };
        }
        Example::Lag => {
            plan.question =
                "How does using month-old stock scores affect the strategy's net return?".into();
            plan.hypothesis = "Delayed signals change the portfolio response to the charge.".into();
            plan.primary = Metric::NetReturn;
            plan.control.weighting = parse(br#"{"score":{"div":["earnings","revenue"]}}"#)?;
            plan.comparison = Comparison::Rule {
                field: StrategyField::SignalLagMonths,
                variant: Strategy {
                    signal_lag_months: 1,
                    ..plan.control.clone()
                },
            };
        }
        Example::Custom => {
            plan.question = "What happens to turnover when we weight by annual earnings divided by base sales before surcharges?".into();
            plan.hypothesis =
                "Weighting by earnings over base sales increases one-way turnover.".into();
            plan.primary = Metric::Turnover;
            let weighting: Weighting = parse(br#"{"score":{"div":["earnings","revenue"]}}"#)?;
            plan.comparison = Comparison::Rule {
                field: StrategyField::Weighting,
                variant: Strategy {
                    weighting,
                    ..control
                },
            };
        }
    }
    Ok(plan)
}

pub(super) fn generate(
    file: Option<&std::path::Path>,
    seed: u64,
    month: Option<u32>,
    full: bool,
    generation: super::modes::Options,
) -> Result<Vec<u8>> {
    use super::io::{encode, hash, input, line};
    use serde_json::json;
    use simtick::{Error, generator::generate, scenario::Scenario};
    let scenario: Scenario = if let Some(path) = file {
        input(path).map_err(|mut e|{
            if e.code=="invalid_json" {e.hint="Use simtick schema --scenario. Supply just the scenario object from the example plan, or omit the file to use the built-in carbon scenario.".into();}
            e
        })?
    } else {
        parse(include_bytes!("../../scenarios/carbon.json"))?
    };
    let builtin = file.is_none()
        || scenario == parse::<Scenario>(include_bytes!("../../scenarios/carbon.json"))?;
    let mut scenario = generation.resolve(scenario)?;
    if builtin {
        super::modes::label_periods(&mut scenario);
    }
    if let Some(m) = month
        && m > scenario.months()
    {
        return Err(Error::new(
            "unknown_month",
            "month",
            format!("Unknown month {m}"),
            format!("Use 0 through {}", scenario.months()),
        ));
    }
    let market = generate(&scenario, seed)?;
    if full {
        // Match the file representation used for pair evidence.
        return encode(&market);
    }
    if let Some(m) = month {
        let frame = &market.frames[m as usize];
        return line(&json!({"seed":seed, "generation":scenario.generation, "frame":frame}));
    }
    let floors = market
        .frames
        .iter()
        .flat_map(|f| &f.stocks)
        .filter(|s| s.floor_applied)
        .count();
    line(
        &json!({"seed":seed,"generation":scenario.generation,"market_sha256":hash(&encode(&market)?),"companies":scenario.companies.len(),"months":scenario.months(),"floor_observations":floors,"next":"Repeat with --month N or --full to inspect the history."}),
    )
}
