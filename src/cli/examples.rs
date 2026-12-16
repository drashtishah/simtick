use super::io::parse;
use clap::ValueEnum;
use simtick::{
    Result,
    analysis::Metric,
    backtest::{Strategy, Weighting},
    experiment::{Comparison, PhaseField, Plan},
};

#[derive(Clone, Copy, ValueEnum)]
pub(super) enum Example {
    Cap,
    Carbon,
    Custom,
    Lag,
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
            field: "cap".into(),
            variant: Strategy {
                cap: Some(0.4),
                ..control.clone()
            },
        },
    };
    match which {
        Example::Cap => {}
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
                field: "signal_lag_months".into(),
                variant: Strategy {
                    signal_lag_months: 1,
                    ..plan.control.clone()
                },
            };
        }
        Example::Custom => {
            plan.question = "What happens to turnover when we weight by net profit margin?".into();
            plan.hypothesis = "Profit margin weighting increases one-way turnover.".into();
            plan.primary = Metric::Turnover;
            let weighting: Weighting = parse(br#"{"score":{"div":["earnings","revenue"]}}"#)?;
            plan.comparison = Comparison::Rule {
                field: "weighting".into(),
                variant: Strategy {
                    weighting,
                    ..control
                },
            };
        }
    }
    Ok(plan)
}
