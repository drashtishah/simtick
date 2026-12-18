//! Repeat a controlled rule comparison at a second fee, keeping the seed pairs intact.
use super::ids::RunId;
use super::{
    archive::{Manifest, verify},
    examples::{Example, example},
    io::load,
    query::locate,
    run::run,
};
use serde_json::{Value, json};
use simtick::{
    Error, Result,
    analysis::{Metric, Pair, summarize},
    experiment::{Comparison, Plan, StrategyField},
    units::BasisPoints,
};
use std::path::Path;

fn at_cost(mut plan: Plan, cost_bps: BasisPoints) -> Result<Plan> {
    let Comparison::Rule { field, variant } = &mut plan.comparison else {
        return Err(Error::new(
            "requires_rule",
            "comparison",
            "Expected one strategy rule comparison",
            "Use a rule plan such as example cap",
        ));
    };
    if *field == StrategyField::CostBps || plan.control.cost_bps == cost_bps {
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
    at_cost(plan, BasisPoints::new(0.0))
}

pub(super) fn require_same_market(
    file: &str,
    baseline_hash: &str,
    changed_fee_hash: &str,
) -> Result<()> {
    if baseline_hash != changed_fee_hash {
        return Err(Error::new(
            "different_markets",
            file,
            "The two studies use different markets",
            "Use identical market inputs, generator build and platform for both runs",
        ));
    }
    Ok(())
}

pub(super) fn require_seed(file: &str, expected: u64, saved: u64) -> Result<()> {
    if saved != expected {
        return Err(Error::new(
            "misaligned_seed",
            file,
            "Stored pair has a different seed",
            "Check both runs and regenerate any inconsistent pair",
        ));
    }
    Ok(())
}

// Kept separate from run creation so both defenses can be exercised
// with real files after manifest verification.
fn fee_pairs(
    seed: u64,
    first: (&Path, &Manifest),
    second: (&Path, &Manifest),
) -> Result<(Pair, Pair)> {
    let market_file = format!("{seed}/market.json");
    require_same_market(
        &market_file,
        &first.1.sha256[&market_file],
        &second.1.sha256[&market_file],
    )?;
    let file = format!("{seed}/pair.json");
    let baseline: Pair = load(&first.0.join(&file))?;
    let changed: Pair = load(&second.0.join(&file))?;
    require_seed(&file, seed, baseline.seed)?;
    require_seed(&file, seed, changed.seed)?;
    Ok((baseline, changed))
}

pub(super) fn sensitivity(
    project: &Path,
    run_id: Option<RunId>,
    cost_bps: BasisPoints,
) -> Result<Value> {
    let reuse_baseline = run_id.is_some();
    let baseline_id = match run_id {
        Some(baseline_id) => baseline_id,
        None => {
            let plan = demo()?;
            // Reject an invalid second fee without writing the first run.
            at_cost(plan.clone(), cost_bps)?;
            run(project, plan)?.run_id
        }
    };
    let baseline_dir = locate(project, &baseline_id)?;
    let (plan, baseline_manifest) = verify(&baseline_dir, &baseline_id)?;
    super::archive::require_current(&baseline_manifest)?;
    let changed_fee_plan = at_cost(plan.clone(), cost_bps)?;
    if reuse_baseline {
        super::run::replay(&baseline_dir, &baseline_id)?;
    }
    let changed_fee_id = run(project, changed_fee_plan)?.run_id;
    let changed_fee_dir = locate(project, &changed_fee_id)?;
    let (_, changed_fee_manifest) = verify(&changed_fee_dir, &changed_fee_id)?;
    let mut baseline_effects = Vec::new();
    let mut changed_fee_effects = Vec::new();
    let mut effect_changes_by_seed = Vec::new();
    for seed in &plan.seeds {
        let (baseline_pair, changed_fee_pair) = fee_pairs(
            *seed,
            (&baseline_dir, &baseline_manifest),
            (&changed_fee_dir, &changed_fee_manifest),
        )?;
        baseline_effects.push(baseline_pair.overall.primary_delta);
        changed_fee_effects.push(changed_fee_pair.overall.primary_delta);
        let change_in_effect =
            changed_fee_pair.overall.primary_delta - baseline_pair.overall.primary_delta;
        if plan
            .primary
            .unresolved_change(&baseline_pair.overall, &changed_fee_pair.overall)
        {
            return Err(Error::new(
                "analysis_precision",
                format!("{seed}/pair.json"),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fee_guards_check_saved_markets_and_pair_files_after_verification() {
        use super::super::io::{hash, save};
        use std::fs;
        let temp = tempfile::tempdir().unwrap();
        let project = temp.path();
        let save_run = |plan| {
            let id = run(project, plan).unwrap().run_id;
            let dir = locate(project, &id).unwrap();
            let (_, manifest) = verify(&dir, &id).unwrap();
            (dir, manifest)
        };
        let base = example(Example::Sector).unwrap();
        let mut paid = at_cost(base.clone(), BasisPoints::new(25.)).unwrap();
        let (a, ma) = save_run(base);
        let (b, mut mb) = save_run(paid.clone());
        fee_pairs(7, (&a, &ma), (&b, &mb)).unwrap();
        paid.scenario.phases[0].monthly_growth = 0.02;
        let (c, mc) = save_run(paid);
        let mismatch = fee_pairs(7, (&a, &ma), (&c, &mc)).unwrap_err();
        assert_eq!(mismatch.code, "different_markets");
        assert_eq!(mismatch.field, "7/market.json");

        // A raw edit fails the digest check. A deliberately rehashed
        // inconsistent pair passes that check but still fails replay.
        let file = "7/pair.json";
        let mut pair: Pair = load(&b.join(file)).unwrap();
        pair.seed = 8;
        save(&b.join(file), &pair).unwrap();
        assert!(verify(&b, &mb.run_id).is_err());
        mb.sha256
            .insert(file.into(), hash(&fs::read(b.join(file)).unwrap()));
        save(&b.join("manifest.json"), &mb).unwrap();
        let (_, checked) = verify(&b, &mb.run_id).unwrap();
        let mismatch = fee_pairs(7, (&a, &ma), (&b, &checked)).unwrap_err();
        assert_eq!(mismatch.code, "misaligned_seed");
        assert_eq!(mismatch.field, file);
        assert_eq!(
            fee_pairs(7, (&b, &checked), (&a, &ma)).unwrap_err().code,
            "misaligned_seed"
        );
        assert_eq!(
            fee_pairs(7, (&b, &checked), (&b, &checked))
                .unwrap_err()
                .code,
            "misaligned_seed"
        );
        assert!(super::super::run::replay(&b, &mb.run_id).is_err());
    }

    #[test]
    fn fee_settings_must_share_the_market_digest() {
        let file = "7/market.json";
        require_same_market(file, "abc", "abc").unwrap();
        assert!(require_same_market(file, "abd", "abc").is_err());
        let error = require_same_market(file, "abc", "abd").unwrap_err();
        assert_eq!(error.code, "different_markets");
        assert_eq!(error.field, file);
    }

    #[test]
    fn both_pairs_must_match_the_planned_seed() {
        let file = "7/pair.json";
        require_seed(file, 7, 7).unwrap();
        for saved in [8, 6] {
            let error = require_seed(file, 7, saved).unwrap_err();
            assert_eq!(error.code, "misaligned_seed");
            assert_eq!(error.field, file);
        }
    }
}
