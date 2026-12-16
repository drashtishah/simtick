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

fn at_cost(mut plan: Plan, bps: f64) -> Result<Plan> {
    let Comparison::Rule { field, variant } = &mut plan.comparison else {
        return Err(Error::new(
            "requires_rule",
            "comparison",
            "Expected one strategy rule comparison",
            "Use a rule plan such as example cap",
        ));
    };
    if field == "cost_bps" || plan.control.cost_bps == bps {
        return Err(Error::new(
            "invalid_cost_comparison",
            "cost_bps",
            "Fees must differ between runs and match within each pair",
            "Compare a non-cost rule and supply a different --cost-bps",
        ));
    }
    plan.control.cost_bps = bps;
    variant.cost_bps = bps;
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

pub(super) fn sensitivity(project: &Path, run_id: Option<String>, bps: f64) -> Result<Value> {
    let reuse = run_id.is_some();
    let id = match run_id {
        Some(id) => id,
        None => {
            let plan = demo()?;
            // Reject an invalid second fee without writing the first run.
            at_cost(plan.clone(), bps)?;
            launch(project, plan)?
        }
    };
    let first = locate(project, &id)?;
    let (plan, manifest) = verify(&first, &id)?;
    super::archive::require_current(&manifest)?;
    let revised = at_cost(plan.clone(), bps)?;
    if reuse {
        super::run::replay(&first, &id)?;
    }
    let next = launch(project, revised)?;
    let second = locate(project, &next)?;
    let (_, other) = verify(&second, &next)?;
    let mut base = Vec::new();
    let mut changed = Vec::new();
    let mut effects = Vec::new();
    for seed in &plan.seeds {
        let name = format!("{seed}/market.json");
        if manifest.sha256[&name] != other.sha256[&name] {
            return Err(Error::new(
                "different_markets",
                name,
                "A market changed between fee settings",
                "Use a common generator build and platform for both runs",
            ));
        }
        let path = format!("{seed}/pair.json");
        let a: Pair = load(&first.join(&path))?;
        let b: Pair = load(&second.join(&path))?;
        if a.seed != *seed || b.seed != *seed {
            return Err(Error::new(
                "misaligned_seed",
                path,
                "Stored pair has a different seed",
                "Check both runs and regenerate any inconsistent pair",
            ));
        }
        base.push(a.overall.primary_delta);
        changed.push(b.overall.primary_delta);
        let difference = b.overall.primary_delta - a.overall.primary_delta;
        if matches!(plan.primary, Metric::NetReturn)
            && unresolved_return(
                difference,
                plan.scenario.months(),
                &[
                    a.overall.control.net_return,
                    a.overall.variant.net_return,
                    b.overall.control.net_return,
                    b.overall.variant.net_return,
                ],
            )
        {
            return Err(Error::new(
                "analysis_precision",
                path,
                "Fee interaction is unresolved at this scale and horizon",
                format!(
                    "Inspect runs {id} and {next}. Reduce extreme growth or shorten the interval"
                ),
            ));
        }
        effects.push(difference);
    }
    Ok(json!({
        "primary":plan.primary,
        "question":plan.question,
        "method":"Within each seed subtract the original variant-minus-control effect from the new effect. Summarize these paired changes in the original metric units.",
        "matched_markets":effects.len(),
        "first":{"run_id":id,"cost_bps":plan.control.cost_bps,"effect":summarize(&base)?},
        "second":{"run_id":next,"cost_bps":bps,"effect":summarize(&changed)?},
        "change_in_effect":summarize(&effects)?,
        "scope":"The standard error describes simulation noise under the specified model. Inspect both saved runs for warnings, timing and sensitivity to the assumptions."
    }))
}
