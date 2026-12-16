//! Repeat a controlled rule comparison at a second fee, keeping the seed pairs intact.
use super::{
    archive::verify,
    examples::{Example, example},
    io::load,
    query::locate,
    run::run,
};
use serde_json::{Value, json};
use simtick::{
    Error, Result,
    analysis::{Metric, Pair, summarize, unresolved_return},
    experiment::{Comparison, Plan},
};
use std::path::Path;

fn at_cost(mut plan: Plan, cost_bps: f64) -> Result<Plan> {
    let Comparison::Rule { field, variant } = &mut plan.comparison else {
        return Err(Error::new(
            "requires_rule",
            "comparison",
            "Expected one strategy rule comparison",
            "Use a rule plan such as example cap",
        ));
    };
    if field == "cost_bps" || plan.control.cost_bps == cost_bps {
        return Err(Error::new(
            "invalid_cost_comparison",
            "cost_bps",
            "Fees must differ between runs and match within each pair",
            "Compare a non-cost rule and supply a different --cost-bps",
        ));
    }
    plan.control.cost_bps = cost_bps;
    variant.cost_bps = cost_bps;
    plan.validate()?;
    Ok(plan)
}

fn demo() -> Result<Plan> {
    let mut plan = example(Example::Cap)?;
    plan.seeds = (1..=64).collect();
    plan.primary = Metric::NetReturn;
    plan.question =
        "How do trading costs affect the net return difference made by a 40% cap?".into();
    plan.hypothesis = "The cap's effect on net return decreases at higher costs.".into();
    at_cost(plan, 0.)
}

fn launch(project: &Path, plan: Plan) -> Result<String> {
    let summary = run(project, plan)?;
    summary["run_id"].as_str().map(String::from).ok_or_else(|| {
        Error::new(
            "missing_run_id",
            "run_id",
            "Could not find the saved trial",
            "Check history for the most recent run",
        )
    })
}

pub(super) fn sensitivity(project: &Path, run_id: Option<String>, cost_bps: f64) -> Result<Value> {
    let reuse_baseline = run_id.is_some();
    let baseline_id = match run_id {
        Some(baseline_id) => baseline_id,
        None => {
            let plan = demo()?;
            // Reject an invalid second fee without writing the first run.
            at_cost(plan.clone(), cost_bps)?;
            launch(project, plan)?
        }
    };
    let baseline_dir = locate(project, &baseline_id)?;
    let (plan, baseline_manifest) = verify(&baseline_dir, &baseline_id)?;
    super::archive::require_current(&baseline_manifest)?;
    let changed_fee_plan = at_cost(plan.clone(), cost_bps)?;
    if reuse_baseline {
        super::run::replay(&baseline_dir, &baseline_id)?;
    }
    let changed_fee_id = launch(project, changed_fee_plan)?;
    let changed_fee_dir = locate(project, &changed_fee_id)?;
    let (_, changed_fee_manifest) = verify(&changed_fee_dir, &changed_fee_id)?;
    let mut baseline_effects = Vec::new();
    let mut changed_fee_effects = Vec::new();
    let mut effect_changes_by_seed = Vec::new();
    for seed in &plan.seeds {
        let market_file = format!("{seed}/market.json");
        if baseline_manifest.sha256[&market_file] != changed_fee_manifest.sha256[&market_file] {
            return Err(Error::new(
                "different_markets",
                market_file,
                "A market changed between fee settings",
                "Use a common generator build and platform for both runs",
            ));
        }
        let pair_file = format!("{seed}/pair.json");
        let baseline_pair: Pair = load(&baseline_dir.join(&pair_file))?;
        let changed_fee_pair: Pair = load(&changed_fee_dir.join(&pair_file))?;
        if baseline_pair.seed != *seed || changed_fee_pair.seed != *seed {
            return Err(Error::new(
                "misaligned_seed",
                pair_file,
                "Stored pair has a different seed",
                "Check both runs and regenerate any inconsistent pair",
            ));
        }
        baseline_effects.push(baseline_pair.overall.primary_delta);
        changed_fee_effects.push(changed_fee_pair.overall.primary_delta);
        let change_in_effect =
            changed_fee_pair.overall.primary_delta - baseline_pair.overall.primary_delta;
        if matches!(plan.primary, Metric::NetReturn)
            && unresolved_return(
                change_in_effect,
                plan.scenario.months(),
                &[
                    baseline_pair.overall.control.net_return,
                    baseline_pair.overall.variant.net_return,
                    changed_fee_pair.overall.control.net_return,
                    changed_fee_pair.overall.variant.net_return,
                ],
            )
        {
            return Err(Error::new(
                "analysis_precision",
                pair_file,
                "Fee interaction is unresolved at this scale and horizon",
                format!(
                    "Inspect runs {baseline_id} and {changed_fee_id}. Reduce extreme growth or shorten the interval"
                ),
            ));
        }
        effect_changes_by_seed.push(change_in_effect);
    }
    Ok(json!({
        "primary":plan.primary,
        "question":plan.question,
        "method":"Within each seed subtract the original variant-minus-control effect from the new effect. Summarize these paired changes in the original metric units.",
        "matched_markets":effect_changes_by_seed.len(),
        "first":{"run_id":baseline_id,"cost_bps":plan.control.cost_bps,"effect":summarize(&baseline_effects)?},
        "second":{"run_id":changed_fee_id,"cost_bps":cost_bps,"effect":summarize(&changed_fee_effects)?},
        "change_in_effect":summarize(&effect_changes_by_seed)?,
        "scope":"The standard error describes simulation noise under the specified model. Inspect both saved runs for warnings, timing and sensitivity to the assumptions."
    }))
}
