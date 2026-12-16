//! An allowlist of files covers each experiment. Reviews can grow separately.
use super::io::{disk, encode, hash, load, save};
use serde::{Deserialize, Serialize};
use simtick::{Error, Result, experiment::Plan};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

pub(super) const ENGINE: &str = env!("CARGO_PKG_VERSION");
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Manifest {
    pub run_id: String,
    pub engine: String,
    pub generator: String,
    pub sha256: BTreeMap<String, String>,
}

pub(super) struct Archive<'a> {
    pub dir: &'a Path,
    pub manifest: Manifest,
    pub replay: bool,
}

fn mismatch(file: &str) -> Error {
    Error::new(
        "evidence_mismatch",
        file,
        "Missing, changed or incompatible evidence",
        "Recover the original run folder or create a new run from a known plan",
    )
}

impl<'a> Archive<'a> {
    pub fn new(dir: &'a Path, id: &str, replay: bool) -> Self {
        Self {
            dir,
            replay,
            manifest: Manifest {
                run_id: id.into(),
                engine: ENGINE.into(),
                generator: "annual-pe-v1".into(),
                sha256: BTreeMap::new(),
            },
        }
    }
    pub fn record(&mut self, name: &str, value: &impl Serialize) -> Result<()> {
        self.bytes(name, &encode(value)?)
    }
    pub fn bytes(&mut self, name: &str, bytes: &[u8]) -> Result<()> {
        let path = self.dir.join(name);
        if self.replay {
            if fs::read(&path).map_err(|e| disk(&path, e))? != bytes {
                return Err(mismatch(name));
            }
        } else {
            fs::write(&path, bytes).map_err(|e| disk(&path, e))?;
        }
        self.manifest.sha256.insert(name.into(), hash(bytes));
        Ok(())
    }
    pub fn finish(self) -> Result<()> {
        if !self.replay {
            save(&self.dir.join("manifest.json"), &self.manifest)?;
        }
        Ok(())
    }
}

pub(super) fn verify(dir: &Path, id: &str) -> Result<(Plan, Manifest)> {
    verify_selected(dir, id, |_| true)
}

/// Always check the manifest structure and plan. For small queries also check
/// the files that supply the result, without reading unrelated market paths.
pub(super) fn verify_selected(
    dir: &Path,
    id: &str,
    include: impl Fn(&str) -> bool,
) -> Result<(Plan, Manifest)> {
    let manifest: Manifest = load(&dir.join("manifest.json"))?;
    if manifest.run_id != id || manifest.engine != ENGINE || manifest.generator != "annual-pe-v1" {
        return Err(mismatch("manifest.json"));
    }
    let plan_bytes = fs::read(dir.join("plan.json")).map_err(|_| mismatch("plan.json"))?;
    if manifest.sha256.get("plan.json") != Some(&hash(&plan_bytes)) {
        return Err(mismatch("plan.json"));
    }
    let plan: Plan = super::io::parse(&plan_bytes)?;
    let design = plan.validate()?;
    let mut expected: BTreeSet<_> = ["plan.json", "review.json", "summary.json", "planning.json"]
        .map(String::from)
        .into();
    for seed in &plan.seeds {
        for file in [
            "market.json",
            "control.json",
            "variant.json",
            "pair.json",
            "events.jsonl",
        ] {
            expected.insert(format!("{seed}/{file}"));
        }
        if design.alternative.is_some() {
            expected.insert(format!("{seed}/variant_market.json"));
        }
    }
    if let Some(name) = expected
        .symmetric_difference(&manifest.sha256.keys().cloned().collect())
        .next()
    {
        return Err(mismatch(name));
    }
    for (name, sum) in &manifest.sha256 {
        if name == "plan.json" || !include(name) {
            continue;
        }
        let data = fs::read(dir.join(name)).map_err(|_| mismatch(name))?;
        if *sum != hash(&data) {
            return Err(mismatch(name));
        }
    }
    Ok((plan, manifest))
}
