use super::{
    archive::{Archive, Manifest, verify},
    guidance,
    inspect::events,
    io::{disk, encode, hash, load, save, stamp},
};
use serde_json::{Value, json};
use simtick::{
    Error, Result,
    analysis::{compare, summarize},
    backtest,
    experiment::{Design, Plan},
    generator::{Market, generate},
};
use std::{fs, path::Path};

fn aligned(a: &Market, b: &Market) -> bool {
    a.frames.len() == b.frames.len()
        && a.frames.iter().zip(&b.frames).all(|(x, y)| {
            x.month == y.month
                && x.market_shock == y.market_shock
                && x.stocks.len() == y.stocks.len()
                && x.stocks.iter().zip(&y.stocks).all(|(s, t)| {
                    s.id == t.id
                        && s.sector == t.sector
                        && s.sector_shock == t.sector_shock
                        && s.company_shock == t.company_shock
                })
        })
}

fn trial(
    archive: &mut Archive<'_>,
    plan: &Plan,
    design: &Design,
    seed: u64,
) -> Result<(f64, usize)> {
    let path = archive.dir.join(seed.to_string());
    if !archive.replay {
        fs::create_dir(&path).map_err(|e| disk(&path, e))?;
    }
    // Replay calculations from exact saved inputs, independent of any future RNG changes.
    let read_market = |name: &str, scenario| {
        if archive.replay {
            load(&path.join(name))
        } else {
            generate(scenario, seed)
        }
    };
    let control = read_market("market.json", &plan.scenario).map_err(|e| e.at("control"))?;
    let alt = design
        .alternative
        .as_ref()
        .map(|s| read_market("variant_market.json", s))
        .transpose()
        .map_err(|e| e.at("variant"))?;
    let variant = alt.as_ref().unwrap_or(&control);
    if alt.is_some() && !aligned(&control, variant) {
        return Err(Error::new(
            "unpaired_shocks",
            "scenario",
            "Scenario histories changed background shocks",
            "Check sector, identity and time alignment",
        ));
    }
    archive.record(&format!("{seed}/market.json"), &control)?;
    if alt.is_some() {
        archive.record(&format!("{seed}/variant_market.json"), variant)?;
    }
    let a = backtest::run(&control, &plan.control).map_err(|e| e.at("control"))?;
    let b = backtest::run(variant, &design.strategy).map_err(|e| e.at("variant"))?;
    let pair = compare(seed, &plan.scenario, plan.primary, &a, &b)?;
    archive.record(&format!("{seed}/control.json"), &a)?;
    archive.record(&format!("{seed}/variant.json"), &b)?;
    archive.record(&format!("{seed}/pair.json"), &pair)?;
    let mut logs = vec![];
    let mut warnings = 0;
    for (arm, market, book) in [("control", &control, &a), ("variant", variant, &b)] {
        for event in events(&archive.manifest.run_id, seed, arm, market, book) {
            warnings += usize::from(event["severity"] == "warning");
            logs.extend(encode(&event)?);
            logs.push(b'\n');
        }
    }
    archive.bytes(&format!("{seed}/events.jsonl"), &logs)?;
    Ok((pair.overall.primary_delta, warnings))
}

fn execute(mut archive: Archive<'_>, plan: &Plan, design: &Design) -> Result<Value> {
    let id = archive.manifest.run_id.clone();
    archive.record("plan.json", plan)?;
    archive.record("planning.json", &guidance::checklist(plan, None))?;
    let mut deltas = vec![];
    let mut warnings = 0;
    for &seed in &plan.seeds {
        let (delta, w) =
            trial(&mut archive, plan, design, seed).map_err(|e| e.at(&format!("seed[{seed}]")))?;
        deltas.push(delta);
        warnings += w;
    }
    let dist = summarize(&deltas)?;
    let examples: Vec<_> = plan
        .seeds
        .iter()
        .zip(&deltas)
        .take(8)
        .map(|(s, d)| json!({"seed":s,"delta":d}))
        .collect();
    let noise = &plan.scenario.noise;
    let deterministic = noise.company == 0. && noise.market == 0. && noise.sector == 0.;
    let precision = if deterministic {
        "All shocks are zero. Repeating seeds adds no information."
    } else if dist.count == 1 {
        "One pair cannot estimate sampling uncertainty."
    } else if dist.min == dist.max {
        "No variation in observed differences. Check nonbinding rules, structural identities and rare events."
    } else {
        "Monte Carlo SE assumes independently sampled histories under a fixed model. It excludes model uncertainty and selection bias."
    };
    let summary = json!({
        "run_id":id,"question":plan.question,"hypothesis":plan.hypothesis,
        "primary":plan.primary,"change":design.change,
        "paired_by":if design.alternative.is_some() {"aligned_background_shocks"}else{"shared_market"},
        "variant_minus_control":dist,"all_noise_zero":deterministic,"precision":precision,"first_pairs":examples,"warning_events":warnings,
        "scope":"Conditional on the synthetic model. Inspect the phase results, price floors and signal timing before interpreting.",
        "next":[format!("inspect --run {id} --seed {}",plan.seeds[0]),format!("review --run {id}"),format!("verify --run {id}"),format!("replay --run {id}")]
    });
    archive.record("summary.json", &summary)?;
    archive.record("review.json", &guidance::checklist(plan, Some(&id)))?;
    archive.finish()?;
    Ok(summary)
}

pub(super) fn run(project: &Path, plan: Plan) -> Result<Value> {
    let design = plan.validate()?;
    let id = stamp()?;
    let runs = project.join("runs");
    fs::create_dir_all(&runs).map_err(|e| disk(&runs, e))?;
    let tmp = runs.join(format!(".pending-{id}"));
    fs::create_dir(&tmp).map_err(|e| disk(&tmp, e))?;
    let result = execute(Archive::new(&tmp, &id, false), &plan, &design);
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

pub(super) fn replay(dir: &Path, id: &str) -> Result<Value> {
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
