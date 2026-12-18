//! Repeat a saved plan in this build. Keep the source immutable and the child portable.
use super::ids::RunId;
use super::{
    archive::{self, Archive},
    compare::{self, Difference},
    io::{disk, encode, hash, parse},
    query, run,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use simtick::{Error, Result};
use std::{fs, path::Path};

pub(super) const FILE: &str = "reproduction.json";

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Reproduction {
    run_id: RunId,
    source_run_id: RunId,
    source_engine: String,
    source_generator: String,
    source_build: Option<archive::Build>,
    source_manifest_sha256: String,
    source_plan_sha256: String,
    same_plan: bool,
    same_markets: bool,
    same_results: bool,
    primary_delta_difference: Difference,
}

fn mismatch() -> Error {
    Error::new(
        "evidence_mismatch",
        FILE,
        "Invalid reproduction record",
        "Recover the original record or reproduce the source in a new run",
    )
}

// Validate the local record without requiring the source to remain on this machine.
pub(super) fn decode(bytes: &[u8], id: &RunId) -> Result<Reproduction> {
    let record: Reproduction = parse(bytes).map_err(|_| mismatch())?;
    let digest = |s: &str| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit());
    if record.run_id != *id
        || record.source_run_id == *id
        || !archive::supported_build(
            &record.source_engine,
            &record.source_generator,
            record.source_build.as_ref(),
        )
        || !digest(&record.source_manifest_sha256)
        || !digest(&record.source_plan_sha256)
        || !record.same_plan
        || record.primary_delta_difference.max_absolute < 0.0
        || (record.same_results
            && (record.primary_delta_difference.max_absolute != 0.
                || record.primary_delta_difference.mean_right_minus_left != 0.))
        || encode(&record)? != bytes
    {
        return Err(mismatch());
    }
    Ok(record)
}

fn manifest_digest(dir: &Path) -> Result<String> {
    let path = dir.join("manifest.json");
    Ok(hash(&fs::read(&path).map_err(|e| disk(&path, e))?))
}

pub(super) fn reproduce(project: &Path, from: &Path, source_id: &RunId) -> Result<Value> {
    let source = query::locate(from, source_id)?;
    let digest = manifest_digest(&source)?;
    let (plan, original) = archive::verify(&source, source_id)?;
    run::load_summary(&source, source_id, &plan)?;
    let destination = super::destination::resolve(project)?;
    let (summary, (record, warning)) = run::publish(&destination, plan, |dir, id| {
        let (comparison, manifest) = compare::compare_runs(&source, source_id, dir, id)?;
        if !comparison.same_plan || manifest_digest(&source)? != digest {
            return Err(Error::new(
                "source_changed",
                "manifest.json",
                "Source changed during reproduction",
                "Verify the saved run before trying again",
            ));
        }
        let record = Reproduction {
            run_id: id.clone(),
            source_run_id: source_id.clone(),
            source_engine: original.engine,
            source_generator: original.generator,
            source_build: original.build,
            source_manifest_sha256: digest,
            source_plan_sha256: original.sha256["plan.json"].clone(),
            same_plan: comparison.same_plan,
            same_markets: comparison.same_markets,
            same_results: comparison.same_results,
            primary_delta_difference: comparison.primary_delta_difference.ok_or_else(mismatch)?,
        };
        let mut child = Archive {
            dir,
            manifest,
            replay: false,
        };
        child.record(FILE, &record)?;
        child.finish()?;
        archive::verify(dir, id)?;
        Ok((record, comparison.precision_warning))
    })?;
    let mut output = json!(summary);
    output["reproduction"] = json!(record);
    if let Some(message) = warning {
        output["precision_warning"] = json!(message);
    }
    super::add_commands(&mut output, project);
    Ok(output)
}
