use super::ids::RunId;
use super::{
    archive::{Archive, Manifest, verify},
    guidance,
    inspect::events,
    io::{disk, encode, hash, load, save, stamp},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use simtick::{
    Error, Result,
    analysis::{Distribution, Metric, compare, summarize},
    backtest,
    experiment::{Design, Plan},
    generator::{Market, generate},
};
use std::{fs, path::Path};

#[derive(Serialize, Deserialize)]
pub(super) struct RunSummary {
    pub run_id: RunId,
    pub question: String,
    pub hypothesis: String,
    pub primary: Metric,
    // Omit the default so earlier fictional summaries replay byte for byte.
    #[serde(
        default,
        skip_serializing_if = "simtick::scenario::Generation::is_fictional"
    )]
    pub generation: simtick::scenario::Generation,
    // Design carries arbitrary strategy fields or scenario phase values.
    pub change: Value,
    pub paired_by: Pairing,
    pub variant_minus_control: Distribution,
    // The first 0.2.0 writer predates uncertainty reporting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all_noise_zero: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precision: Option<String>,
    pub first_pairs: Vec<SeedDelta>,
    pub warning_events: usize,
    pub scope: String,
    pub next: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Pairing {
    AlignedBackgroundShocks,
    SharedMarket,
}

#[derive(Serialize, Deserialize)]
pub(super) struct SeedDelta {
    pub seed: u64,
    pub delta: f64,
}

pub(super) fn load_summary(dir: &Path, id: &RunId, plan: &Plan) -> Result<RunSummary> {
    let summary: RunSummary = load(&dir.join("summary.json"))?;
    if summary.run_id != *id
        || summary.variant_minus_control.count != plan.seeds.len()
        || summary.primary != plan.primary
        || summary.generation != plan.scenario.generation
        || summary.question != plan.question
        || summary.change != plan.validate()?.change
    {
        return Err(Error::new(
            "evidence_mismatch",
            "summary.json",
            "The run summary does not describe the saved plan",
            "Recover the original run and check it with verify and replay",
        ));
    }
    Ok(summary)
}

fn shocks_are_aligned(control_market: &Market, variant_market: &Market) -> bool {
    control_market.frames.len() == variant_market.frames.len()
        && control_market
            .frames
            .iter()
            .zip(&variant_market.frames)
            .all(|(control_frame, variant_frame)| {
                control_frame.month == variant_frame.month
                    && control_frame.world == variant_frame.world
                    && control_frame.market_shock == variant_frame.market_shock
                    && control_frame.stocks.len() == variant_frame.stocks.len()
                    && control_frame.stocks.iter().zip(&variant_frame.stocks).all(
                        |(control_stock, variant_stock)| {
                            control_stock.id == variant_stock.id
                                && control_stock.sector == variant_stock.sector
                                && control_stock.sector_shock == variant_stock.sector_shock
                                && control_stock.company_shock == variant_stock.company_shock
                        },
                    )
            })
}

fn run_seed_pair(
    archive: &mut Archive<'_>,
    plan: &Plan,
    design: &Design,
    seed: u64,
) -> Result<(f64, usize)> {
    let seed_dir = archive.dir.join(seed.to_string());
    if !archive.replay {
        fs::create_dir(&seed_dir).map_err(|e| disk(&seed_dir, e))?;
    }
    // Replay calculations from exact saved inputs, independent of any future RNG changes.
    let read_market = |name: &str, scenario| {
        if archive.replay {
            load(&seed_dir.join(name))
        } else {
            generate(scenario, seed)
        }
    };
    let control_market = read_market("market.json", &plan.scenario).map_err(|e| e.at("control"))?;
    let separate_market = design
        .alternative
        .as_ref()
        .map(|scenario| read_market("variant_market.json", scenario))
        .transpose()
        .map_err(|e| e.at("variant"))?;
    let variant_market = separate_market.as_ref().unwrap_or(&control_market);
    if separate_market.is_some() && !shocks_are_aligned(&control_market, variant_market) {
        return Err(Error::new(
            "unpaired_shocks",
            "scenario",
            "Scenario histories changed background shocks",
            "Check sector, identity and time alignment",
        ));
    }
    archive.record(&format!("{seed}/market.json"), &control_market)?;
    if separate_market.is_some() {
        archive.record(&format!("{seed}/variant_market.json"), variant_market)?;
    }
    let control_backtest =
        backtest::run(&control_market, &plan.control).map_err(|e| e.at("control"))?;
    let variant_backtest =
        backtest::run(variant_market, &design.strategy).map_err(|e| e.at("variant"))?;
    let pair = compare(
        seed,
        &plan.scenario,
        plan.primary,
        &control_backtest,
        &variant_backtest,
    )?;
    archive.record(&format!("{seed}/control.json"), &control_backtest)?;
    archive.record(&format!("{seed}/variant.json"), &variant_backtest)?;
    archive.record(&format!("{seed}/pair.json"), &pair)?;
    let mut event_log = vec![];
    let mut warning_count = 0;
    for (arm, market, backtest) in [
        ("control", &control_market, &control_backtest),
        ("variant", variant_market, &variant_backtest),
    ] {
        for event in events(&archive.manifest.run_id, seed, arm, market, backtest) {
            warning_count += usize::from(event["severity"] == "warning");
            event_log.extend(encode(&event)?);
            event_log.push(b'\n');
        }
    }
    archive.bytes(&format!("{seed}/events.jsonl"), &event_log)?;
    Ok((pair.overall.primary_delta, warning_count))
}

fn execute(mut archive: Archive<'_>, plan: &Plan, design: &Design) -> Result<RunSummary> {
    let id = archive.manifest.run_id.clone();
    archive.record("plan.json", plan)?;
    archive.record("planning.json", &guidance::checklist(plan, None))?;
    let mut deltas = vec![];
    let mut warning_count = 0;
    for &seed in &plan.seeds {
        let (delta, seed_warning_count) = run_seed_pair(&mut archive, plan, design, seed)
            .map_err(|e| e.at(&format!("seed[{seed}]")))?;
        deltas.push(delta);
        warning_count += seed_warning_count;
    }
    let distribution = summarize(&deltas)?;
    let first_pairs: Vec<_> = plan
        .seeds
        .iter()
        .zip(&deltas)
        .take(8)
        .map(|(&seed, &delta)| SeedDelta { seed, delta })
        .collect();
    // A USD charge in the alternative can create exchange-rate exposure
    // even if every control holding reports in the account currency.
    let deterministic = plan.scenario.all_noise_zero()
        && design
            .alternative
            .as_ref()
            .is_none_or(|s| s.all_noise_zero());
    let precision = if deterministic
        && matches!(
            plan.scenario.generation,
            simtick::scenario::Generation::International { .. }
        ) {
        "No shocks affect stock prices. Background country or currency paths can still vary. Repeating seeds adds no portfolio information."
    } else if deterministic {
        "All shocks are zero. Repeating seeds adds no information."
    } else if distribution.count == 1 {
        "One pair cannot estimate sampling uncertainty."
    } else if distribution.min == distribution.max {
        "No variation in observed differences. Check nonbinding rules, structural identities and rare events."
    } else {
        "Monte Carlo SE assumes independently sampled histories under a fixed model. It excludes model uncertainty and selection bias."
    };
    let summary = RunSummary {
        run_id: id.clone(),
        question: plan.question.clone(),
        hypothesis: plan.hypothesis.clone(),
        primary: plan.primary,
        generation: plan.scenario.generation.clone(),
        change: design.change.clone(),
        paired_by: if design.alternative.is_some() {
            Pairing::AlignedBackgroundShocks
        } else {
            Pairing::SharedMarket
        },
        variant_minus_control: distribution,
        all_noise_zero: Some(deterministic),
        precision: Some(precision.into()),
        first_pairs,
        warning_events: warning_count,
        scope: "Conditional on the synthetic model. Inspect the phase results, price floors and signal timing before interpreting.".into(),
        next: vec![
            format!("inspect --run {id} --seed {}", plan.seeds[0]),
            format!("review --run {id}"),
            format!("verify --run {id}"),
            format!("replay --run {id}"),
        ],
    };
    // Preserve sorted JSON keys at every level for byte-identical replay.
    archive.record("summary.json", &json!(summary))?;
    archive.record("review.json", &guidance::checklist(plan, Some(&id)))?;
    archive.finish()?;
    Ok(summary)
}

pub(super) fn run(project: &Path, plan: Plan) -> Result<RunSummary> {
    publish(project, plan, |_, _| Ok(())).map(|(summary, ())| summary)
}

// A reproduction needs the finished numerical evidence for its comparison.
// Publish it only after the extra work succeeds, using the same failure path.
pub(super) fn publish<T>(
    project: &Path,
    plan: Plan,
    before_publish: impl FnOnce(&Path, &RunId) -> Result<T>,
) -> Result<(RunSummary, T)> {
    let design = plan.validate()?;
    let id = RunId::try_from(stamp()?)?;
    let runs = project.join("runs");
    fs::create_dir_all(&runs).map_err(|e| disk(&runs, e))?;
    let tmp = runs.join(format!(".pending-{id}"));
    fs::create_dir(&tmp).map_err(|e| disk(&tmp, e))?;
    let result = execute(Archive::new(&tmp, &id, false), &plan, &design)
        .and_then(|summary| before_publish(&tmp, &id).map(|extra| (summary, extra)));
    if let Err(error) = &result {
        let failed = project.join("failures");
        let record_failure = || -> Result<()> {
            save(
                &tmp.join("failure.json"),
                &json!({"run_id":id,"severity":"error","event":"failure","error":error}),
            )?;
            fs::create_dir_all(&failed).map_err(|e| disk(&failed, e))?;
            fs::rename(&tmp, failed.join(&id)).map_err(|e| disk(&tmp, e))
        };
        if let Err(write_error) = record_failure() {
            let mut original = error.clone();
            original.hint = format!(
                "{}. Could not archive the failure ({write_error}). Check {}",
                original.hint,
                tmp.display()
            );
            return Err(original);
        }
        return Err(error.clone().at(&format!("failures/{id}")));
    }
    fs::rename(&tmp, runs.join(id)).map_err(|e| disk(&tmp, e))?;
    result
}

pub(super) fn replay(dir: &Path, id: &RunId) -> Result<Value> {
    let (plan, manifest) = verify(dir, id)?;
    execute(Archive::new(dir, id, true), &plan, &plan.validate()?).map_err(|mut e| {
        if super::archive::require_current(&manifest).is_err() {
            e.hint = format!("Use the original {} build for exact replay. Hashes passed. This build computes different evidence",manifest.engine);
        }
        e
    })?;
    Ok(
        json!({"run_id":id,"verified":true,"replayed":true,"source":"saved_markets","pairs":plan.seeds.len()}),
    )
}

/// Rebuild both sides of a scenario comparison. Never write to saved evidence.
pub(super) fn regenerate(plan: &Plan, manifest: &Manifest) -> Result<usize> {
    let design = plan.validate()?;
    let mut count = 0;
    for &seed in &plan.seeds {
        let mut check = |name: &str, scenario| -> Result<()> {
            let path = format!("{seed}/{name}");
            if hash(&encode(&generate(scenario, seed)?)?) != manifest.sha256[&path] {
                return Err(Error::new(
                    "regeneration_mismatch",
                    path,
                    "The plan and seed produced a different market",
                    "Compare source, generator and platform with the original build. Replay uses saved markets",
                ));
            }
            count += 1;
            Ok(())
        };
        check("market.json", &plan.scenario)?;
        if let Some(other) = &design.alternative {
            check("variant_market.json", other)?;
        }
    }
    Ok(count)
}
