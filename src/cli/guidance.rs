//! Machine-readable hints for planning a trial and challenging its result.
use super::ids::RunId;
use serde_json::{Value, json};
use simtick::{
    analysis::Metric,
    backtest::{Strategy, Weighting},
    experiment::{Comparison, PhaseField, Plan, StrategyField},
};

pub(super) fn capabilities() -> Value {
    json!({
        "version": 1,
        "engine": super::archive::ENGINE,
        "build": super::archive::Build::current(),
        "scope": "Offline paired experiments on fictional monthly equity paths. Results depend on model inputs and do not forecast real returns.",
        "usage": "simtick [--project DIR] [--json] COMMAND. JSON by default. PLAN is a JSON file or - for stdin.",
        "commands": [
            "capabilities", "economies [CODE]", "example [cap|carbon|custom|lag|sector|sector-neutral|international|regional] [--mode MODE] [--economy CODE] [--loss-pct P --phase N]", "schema [--scenario|--search]", "generate [SCENARIO] --seed S [--month M | --full] [--mode MODE] [--economy CODE] [--loss-pct P --phase N]", "validate PLAN",
            "exposure FILE", "exposure --example", "exposure --schema",
            "search --example", "search FILE [--validate]", "search --verify SEARCH_ID",
            "review --plan PLAN", "run PLAN", "status [--run ID]", "history [--details]", "cost-sensitivity [--run ID] [--cost-bps BPS]",
            "attribution --run ID [--against SECOND_ID]",
            "reproduce RUN_ID [--from DIR]", "compare LEFT RIGHT [--from DIR]", "archive RUN_ID [--to DIR]",
            "review --run ID [--blind]", "inspect --run ID --seed S [--month M]",
            "logs --run ID [--seed S] [--month M] [--event E] [--severity L] [--limit N] [--offset N]",
            "verify --run ID [--regenerate]", "replay --run ID", "answer --run ID FILE"
        ],
        "generate": "Pass only the scenario object, or omit it for the built-in charged market (cap control and carbon variant). --full returns the exact market.json bytes. Redirect large outputs to a file.",
        "exposure": "Offline quarterly log elasticity study. Compare same-period growth with three controls. No scenario is changed. See docs/research/exposure.md.",
        "generation_modes": {
            "fictional": "Default. User-defined scenario, no country mapping.",
            "calibrated": "Use --economy CODE to set common sales trend and market log shock scale from 2015–24 real GDP growth. Sector and company shocks remain fictional.",
            "stress": "Relative sales level loss over one phase, default --loss-pct 25 --phase 2. Optional calibrated base with --economy CODE, otherwise retain the fictional trends and noise.",
            "regional": "Use example regional for a EUR account. Set generation.world.base_currency to USD or a declared quote. Countries and FX may share a regional group. Squared global and regional loadings must sum to at most one. See docs/research/regional.md.",
            "international": "Start with example international. Multiple WDI economies share a global shock. Specify sales weights, betas and USD per currency unit. FX and loadings are scenario assumptions. See docs/research/international.md.",
            "limits": "Single-profile modes accept one economy or WDI aggregate per scenario. No sector growth overrides in calibrated or stress mode. Use the resolved scenario without adding another mode. See docs/research/worldwide.md."
        },
        "design": {
            "rule": "Copy control into comparison.variant and change exactly one top-level strategy field named by comparison.field. Both use one market per seed.",
            "scenario": "Hold strategy and shocks fixed. Replace carbon_price or monthly_growth with comparison.values in phase order, one per phase.",
            "sector_growth": "Within a phase, sector_growth maps exact sector names to replacement monthly sales growth. To change one sector alone set comparison.kind to sector_growth with sector and one value per phase in values.",
            "phase_noise": "Set a complete noise object on a phase to replace the three scenario scales for that phase. Draws advance even at zero scale.",
            "limits": "1 to 10000 distinct u64 seeds. Use integers through 9007199254740991 with binary64 JSON clients. Validate the resolved plan before running. At most 1000000 companies × frames per history including month 0. Validate before running. Start small to check storage."
        },
        "primary": {
            "net_return": "closing NAV / opening NAV - 1",
            "turnover": "sum of one-way turnover",
            "fees": "sum of costs in NAV units",
            "mean_hhi": "mean sum of squared weights held into each return",
            "max_drawdown": "largest fractional decline from a running NAV peak within the interval"
        },
        "delta": "Variant minus control by seed. Positive means larger. Absolute deltas <= 1e-12 count as ties. Phase intervals start at the previous close.",
        "cost_sensitivity":"Reuse a saved rule comparison and change trading costs on both sides, preserving its primary metric. No --run creates two 64-seed cap experiments at 0 and 25 bps by default. Compare the two effects within each seed.",
        "precision":"Across seed-level primary deltas report sample_sd (n-1 denominator) and monte_carlo_se = sample_sd / sqrt(n). Both null for one seed. Reusing seeds for selection biases inference.",
        "search":"Start with search --example. Set one rule plan and additional variants changing the same field. Prefer higher or lower variant_mean of the primary measure. The earliest candidate within 1e-12 of the best wins. Use search FILE --validate first. Each search saves all runs in a separate project under searches/ID. Use the returned project for run commands and the original project for search --verify ID. Keep failed attempts and all discovery results. Report the fresh holdout separately. Repeated selection on holdouts biases inference.",
        "strategy_defaults": Strategy::default(),
        "weighting": {
            "choices": ["market", "equal", {"score":{"div":["earnings","market_cap"]}},{"sector":{"budgets":{"metals":0.6,"health":0.4},"score":{"div":["earnings","market_cap"]},"top_per_sector":1}}],
            "sector":"Use exact sector names and positive target fractions totaling one. Rank positive scores within each sector at resets. Omit cap and top_k. Empty eligible sectors fail. Inspect sector_exposure for target drift and variant minus control weights.",
            "operands": ["price","shares","market_cap","earnings","revenue","carbon_cost",{"constant":2}],
            "syntax": "Nest two operands under add, sub, mul, div, min or max. Only stock data from the signal month. Check units yourself. Max 16 levels and 255 nodes. Undefined arithmetic fails.",
            "selection": "Rank positive scores descending. Group scores within 8 × binary64 epsilon relative to each descending group leader. Break cutoff ties by ascending ID and retain original scores for weights. Keep up to top_k and weight proportionally. Redistribute excess above cap proportionally. Too few eligible stocks to invest fully fails."
        },
        "units": "Annual USD inputs, CO2 tonnes, USD/tonne carbon_price. Output stock amounts and prices are in account currency (default USD). Stock.local uses home currency. Fractional margin, pass_through, cap and monthly_growth. Noise is monthly log revenue shock standard deviation.",
        "model": "Revenue compounds by (1 + effective growth) × exp(market + sector + company shocks). Use the sector rate when present and monthly_growth otherwise. Annual earnings = revenue × margin - tonnes × carbon_price × (1 - pass_through). Fixed P/E, equity floored at 1% of opening value. No opening carbon charge. International paths use weighted country log growth instead of common growth and market noise. Translate sales and the floor once into USD before applying USD carbon costs to earnings.",
        "timing": "Fully invested long only, free NAV 1 at month 0. Earn prior holdings' price returns before resetting at multiples of rebalance_months using signals from signal_lag_months earlier (default 0). The initial allocation always uses month 0. Hold until a scheduled close has enough history. Weights drift between decisions. No dividends, taxes, slippage or liquidation.",
        "cost": "Even a scheduled final reset costs pre_nav × turnover × cost_bps / 10000. One-way turnover = half the sum of absolute weight trades. 0 <= cost_bps < 10000.",
        "precision_limits":"Check earnings near break-even and near the valuation floor. While a company’s shock multiplier equals one the generator carries sales rounding residuals across months and can report growth_precision near break-even. The generator allows eight binary64 epsilons of the larger annual flow plus half an input step in partial pass-through times the gross bill. Unresolved comparisons of returns or fees can fail with analysis_precision. For saved comparisons read precision_warning before interpreting a difference. Review attribution_warning on inspected closes.",
        "method_review": {
            "guide":"docs/research/method-review.md",
            "register":"docs/research/methods.json",
            "check":["python3","verification/methods.py"],
            "sequence":["declare the claim, counterexample, data vintage and units","link a primary source and isolate local choices","work an independent answer and break the assumption","review the calculation and challenge the claim separately","record fixes, limits and the exact code reviewed"]
        },
        "attribution":"Report linked stock contributions and fees in fractions of each interval's opening NAV. A second study requires matching seeds, phase calendar, primary metric and market bytes for both arms. Changes are second effect minus first effect.",
        "research_modules":["macro_paths","stress","execution"],
        "review_sequence": [
            {"role":"model_validator","task":"Trace sales through earnings to price. Change one exposure and check an unaffected company on identical draws."},
            {"role":"numerical_analyst","task":"Construct a known break-even path. Perturb the charge on both sides and inspect eligibility as well as price."},
            {"role":"simulation_statistician","task":"Rebuild paired differences by seed and their standard error. Challenge the selection on fresh histories."},
            {"role":"performance_analyst","task":"Reconcile one close from opening holdings through price returns and fees. Separate fees paid from compounded wealth lost."},
            {"role":"portfolio_operations","task":"Trace a signal to its fill and next return, if any. Add just the last fee back to final NAV to isolate its effect."},
            {"role":"rust_maintainer","task":"Trace one assumption to its owner, public inputs and tests. Try a change that should fail one independent check."},
            {"role":"systems_architect","task":"Follow a saved study across a version change. Distinguish verification, replay and regeneration and test an interrupted write."},
            {"role":"research_director","task":"State the narrowest supported claim, a counterexample to a stronger one and the next missing control."}
        ],
        "review_lenses":{
            "skeptic":"Construct a matched null or counterexample. Recompute the primary effect independently, check floors, timing, fees and near ties.",
            "research_director":"Name the strongest defensible claim, the result that could reverse it and the evidence missing for a stronger claim. Separate concentration from performance and loss from underperformance.",
            "sources":"https://github.com/drashtishah/simtick/tree/main/docs/reviews/2026-12-16"
        },
        "reproduction":"verify checks saved hashes. Add --regenerate to rebuild markets from plan and seeds. replay recomputes using saved markets. reproduce makes a new run with the original plan and seeds, compares it to the source and records the source manifest digest. Reused seeds provide no fresh test. compare reads two verified runs. archive copies a run with its findings into a separate project.",
        "review": "Use --blind to reason before reading prior findings. Omit --blind to see saved answers and outstanding questions. Use the answer_format template and cite manifest.json or paths under its sha256 key.",
        "logging": "Filter event by initial, hold or rebalance and severity by info or warning. A failed simulation has a separate failure.json accessible with status. The history command lists search folders separately. Add --details to check saved run files and verify each completed search. Inspect integrity on each row.",
        "evidence": [
            "runs/ID/{plan,summary,manifest,review}.json",
            "runs/ID/reproduction.json (reproductions only)",
            "runs/ID/SEED/{market,control,variant,pair}.json",
            "runs/ID/SEED/variant_market.json (scenario or sector_growth)",
            "runs/ID/SEED/events.jsonl"
        ]
    })
}

fn prompt(id: &str, question: &str, evidence: &str) -> Value {
    json!({"id":id, "question":question, "evidence":evidence})
}

pub(super) fn checklist(plan: &Plan, run_id: Option<&RunId>) -> Value {
    let (metric, calculation) = match plan.primary {
        Metric::NetReturn => (
            "net_return",
            "divide final NAV by initial NAV and subtract one",
        ),
        Metric::Turnover => (
            "turnover",
            "sum half the absolute trades across stocks and months",
        ),
        Metric::Fees => (
            "fees",
            "sum pre_nav × turnover × cost_bps / 10000 in NAV units",
        ),
        Metric::MeanHhi => (
            "mean_hhi",
            "average summed squared weights from month zero through the penultimate close",
        ),
        Metric::MaxDrawdown => (
            "max_drawdown",
            "take the maximum of 1 - NAV / running peak NAV and identify both dates",
        ),
    };
    let (field, pairing, variant) = match &plan.comparison {
        Comparison::Rule { field, variant } => (
            field.as_str(),
            "Compare resolved strategies and use identical market frames for each pair.",
            variant,
        ),
        Comparison::SectorGrowth { .. } => (
            "sector_growth",
            "Keep draws and the strategy fixed. Check the effective trend for the named sector and an unchanged stock outside it.",
            &plan.control,
        ),
        Comparison::Scenario { field, .. } => (
            match field {
                PhaseField::CarbonPrice => "carbon_price",
                PhaseField::MonthlyGrowth => "monthly_growth",
            },
            "Compare phase inputs, keep one strategy and match market, sector and company shocks across both markets.",
            &plan.control,
        ),
    };
    let strategies = [&plan.control, variant];
    let mut checks = vec![
        "Compare record.signal_month to each fill date, check final reset costs and challenge zero-lag fills.",
    ];
    if strategies
        .iter()
        .any(|s| matches!(s.weighting, Weighting::Score(_) | Weighting::Sector(_)))
    {
        checks.push(
            "Recompute scores from stock inputs, check units, divisors and nonpositive exclusions.",
        );
    }
    if strategies
        .iter()
        .any(|s| matches!(s.weighting, Weighting::Sector(_)))
    {
        checks.push("Check sector budgets and within-sector ranks at each reset. Separate drift from active weights. Match the budgets across arms before interpreting a selection effect.");
    }
    if strategies.iter().any(|s| s.top_k.is_some()) {
        checks.push("Check top_k ranks and ties by stock ID.");
    }
    if strategies.iter().any(|s| s.cap.is_some()) {
        checks.push("Check cap feasibility and redistribution at decisions, then measure drift.");
    }
    if matches!(
        &plan.comparison,
        Comparison::Scenario {
            field: PhaseField::CarbonPrice,
            ..
        }
    ) {
        checks.push("Check absorbed annual tonnes times price, fixed multiples and floors. A fixed-share market can have the same terminal tax effect across every seed.");
    }
    if matches!(
        &plan.comparison,
        Comparison::Rule {
            field: StrategyField::Cap,
            ..
        }
    ) {
        checks.push("Separate concentration from performance. With fixed shares and zero lag an uncapped market control may never trade. Try a control that trades too.");
    }
    if plan
        .scenario
        .phases
        .iter()
        .any(|p| !p.sector_growth.is_empty())
    {
        checks.push("Compare sector trends to the common rate. Overrides replace it for that phase. Trace the new level into the next month.");
    }
    if plan.scenario.phases.iter().any(|p| p.noise.is_some()) {
        checks.push("Check each phase’s log variance and shared shock exposure. Higher log variance also changes mean sales at fixed growth.");
    }
    if let simtick::scenario::Generation::International { world } = &plan.scenario.generation {
        if world.uses_extensions() {
            checks.push("Check the base currency and regional groups. Reconcile local returns with home and base quotes. Carbon charges remain USD per tonne.");
        } else {
            checks.push("Check country profiles, sales weights, betas and the home currency of each firm. Vary the hypothetical factor loadings and FX paths. Reconcile local and USD returns including their interaction.");
        }
    } else if !plan.scenario.generation.is_fictional() {
        checks.push("Inspect scenario.generation. Verify the economy, input vintage and log conversions where present. Challenge the output-to-sales proxy and separate the hypothetical cumulative stress from random shocks.");
    }
    let checks = checks.join(" ");
    let questions = match run_id {
        None => vec![
            prompt(
                "prediction",
                &format!(
                    "What sign and minimum size of variant minus control in {metric} would support the hypothesis?"
                ),
                &format!(
                    "Record a falsifying outcome and horizon before running. To check each arm, {calculation}."
                ),
            ),
            prompt(
                "pairing",
                &format!("How will you isolate {field}?"),
                pairing,
            ),
            prompt(
                "strategy",
                "Can both arms invest fully on the intended terms?",
                &format!("Work a sample close by hand. {checks}"),
            ),
            prompt(
                "sampling",
                &format!(
                    "What variation can {} planned seed(s) reveal?",
                    plan.seeds.len()
                ),
                "Justify the shocks and seed count. Zero noise repeats the same path. Specify a sensitivity test and a model assumption that could reverse the prediction.",
            ),
        ],
        Some(id) => vec![
            prompt(
                "integrity",
                "Can another reader reproduce this run?",
                &format!(
                    "Check runs/{id}/manifest.json and plan.json. Report verify --run {id} --regenerate and replay --run {id} outcomes or unresolved discrepancies."
                ),
            ),
            prompt(
                "pairing",
                &format!("Did only {field} change as an input?"),
                &format!("{pairing} Cite seed, month and paired values."),
            ),
            prompt(
                "arithmetic",
                &format!("Can you independently recover the {metric} delta?"),
                &format!(
                    "Using control.json and variant.json for a named seed, {calculation}. Subtract control from variant and compare with pair.json."
                ),
            ),
            prompt(
                "mechanism",
                &format!("Which holdings or trades explain the effect of {field}, if any?"),
                &format!(
                    "Trace a seed, month and stock from market prices through weights, trades and net NAV. {checks}"
                ),
            ),
            prompt(
                "challenge",
                &format!("Where is the evidence for the predicted {metric} effect weakest?"),
                "Compare summary.json with per-seed and phase deltas. Report magnitude, range, sign counts, ties and a counterexample if present. Check sample_sd and monte_carlo_se. Flag sparse or identical paths, repeated searches, or seeds chosen after seeing results.",
            ),
            prompt(
                "limits",
                "Which assumptions could reverse the result?",
                "Check floor_applied, fixed P/E and trading assumptions against the cited path. Name a follow-up test and bound the claim to the simulated conditions.",
            ),
        ],
    };
    json!({"version":1,"questions":questions})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advertised_score_is_executable() {
        let info = capabilities();
        let strategy: Strategy =
            serde_json::from_value(json!({"weighting": info["weighting"]["choices"][2]})).unwrap();
        strategy.validate(2).unwrap();
        assert!(matches!(strategy.weighting, Weighting::Score(_)));
    }

    #[test]
    fn prompts_follow_design_and_stage() {
        let mut plan = Plan {
            schema_version: 1,
            question: "Do caps reduce concentration?".into(),
            hypothesis: "Lower HHI".into(),
            primary: Metric::MeanHhi,
            seeds: vec![2],
            scenario: serde_json::from_str(include_str!("../../scenarios/carbon.json")).unwrap(),
            control: Strategy::default(),
            comparison: Comparison::Rule {
                field: StrategyField::Cap,
                variant: Strategy {
                    cap: Some(simtick::units::PortfolioWeight::new(0.5)),
                    ..Default::default()
                },
            },
        };
        plan.validate().unwrap();
        let before = checklist(&plan, None).to_string();
        assert!(before.contains("mean_hhi") && before.contains("cap feasibility"));
        assert!(!before.contains("replay"));
        plan.primary = Metric::Fees;
        plan.comparison = Comparison::Scenario {
            field: PhaseField::CarbonPrice,
            values: vec![0.; plan.scenario.phases.len()],
        };
        plan.validate().unwrap();
        let id = RunId::try_from("00000000000000000001-1".to_owned()).unwrap();
        let after = checklist(&plan, Some(&id)).to_string();
        assert!(after.contains("fees") && after.contains("carbon_price"));
        assert!(
            after.contains(&format!("replay --run {id}")) && !after.contains("cap feasibility")
        );
    }
}
