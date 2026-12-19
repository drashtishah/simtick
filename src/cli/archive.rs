//! An allowlist of files covers each experiment. Reviews can grow separately.
use super::ids::RunId;
use super::io::{disk, encode, hash, save};
use super::lineage;
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{Error as _, MapAccess, Visitor},
};
use simtick::{Error, Result, experiment::Plan};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

pub(super) const ENGINE: &str = env!("CARGO_PKG_VERSION");
const GENERATOR: &str = "annual-pe-v4";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Build {
    source_sha256: String,
    revision: Option<String>,
    target: String,
}

impl Build {
    pub fn current() -> Self {
        Self {
            source_sha256: env!("SIMTICK_SOURCE").into(),
            revision: option_env!("SIMTICK_REVISION").map(String::from),
            target: env!("SIMTICK_TARGET").into(),
        }
    }

    fn well_formed(&self) -> bool {
        self.source_sha256.len() == 64
            && self.source_sha256.bytes().all(|b| b.is_ascii_hexdigit())
            && !self.target.trim().is_empty()
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Manifest {
    pub run_id: RunId,
    pub engine: String,
    pub generator: String,
    pub build: Option<Build>,
    #[serde(deserialize_with = "unique_hashes")]
    pub sha256: BTreeMap<String, String>,
    // Decode this from the checked bytes once. Only the digest is stored here.
    #[serde(skip)]
    pub reproduction: Option<lineage::Reproduction>,
}

// A normal map silently replaces a previous checksum for the same path.
// Check each key while the JSON reader can still see both occurrences.
fn unique_hashes<'de, D: Deserializer<'de>>(
    reader: D,
) -> std::result::Result<BTreeMap<String, String>, D::Error> {
    struct Hashes;
    impl<'de> Visitor<'de> for Hashes {
        type Value = BTreeMap<String, String>;

        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("one checksum per evidence path")
        }

        fn visit_map<A: MapAccess<'de>>(
            self,
            mut map: A,
        ) -> std::result::Result<Self::Value, A::Error> {
            let mut hashes = BTreeMap::new();
            while let Some((path, digest)) = map.next_entry()? {
                if hashes.insert(path, digest).is_some() {
                    return Err(A::Error::custom("duplicate evidence path"));
                }
            }
            Ok(hashes)
        }
    }
    reader.deserialize_map(Hashes)
}

fn read_manifest(path: &Path) -> Result<Manifest> {
    let bytes = fs::read(path).map_err(|e| disk(path, e))?;
    let invalid = || mismatch("manifest.json");
    let manifest: Manifest = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
    // Serde also accepts positional arrays for structs. Only inspect the JSON
    // shape if an array is possible. A bracket inside a string is harmless.
    if bytes.contains(&b'[') {
        let raw: serde_json::Value = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
        if !raw.is_object() || (manifest.build.is_some() && !raw["build"].is_object()) {
            return Err(invalid());
        }
    }
    Ok(manifest)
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
    pub fn new(dir: &'a Path, id: &RunId, replay: bool) -> Self {
        Self {
            dir,
            replay,
            manifest: Manifest {
                run_id: id.clone(),
                engine: ENGINE.into(),
                generator: GENERATOR.into(),
                build: Some(Build::current()),
                sha256: BTreeMap::new(),
                reproduction: None,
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
            self.manifest.sha256.insert(name.into(), hash(bytes));
        }
        Ok(())
    }
    pub fn finish(self) -> Result<()> {
        if !self.replay {
            save(&self.dir.join("manifest.json"), &self.manifest)?;
        }
        Ok(())
    }
}

// Apply the same version and build rules to a run and to a recorded source.
pub(super) fn supported_build(engine: &str, generator: &str, build: Option<&Build>) -> bool {
    match engine {
        "0.2.0" => generator == "annual-pe-v1" && build.is_none(),
        "0.2.1" | "0.3.0" | "0.4.0" => {
            generator == "annual-pe-v2" && build.is_some_and(Build::well_formed)
        }
        "0.4.1" => generator == "annual-pe-v3" && build.is_some_and(Build::well_formed),
        "0.5.0" | "0.6.0" | "0.7.0" | "0.8.0" | "0.9.0" | "0.10.0" => {
            generator == "annual-pe-v4" && build.is_some_and(Build::well_formed)
        }
        ENGINE => generator == GENERATOR && build.is_some_and(Build::well_formed),
        _ => false,
    }
}

pub(super) fn verify(dir: &Path, id: &RunId) -> Result<(Plan, Manifest)> {
    verify_selected(dir, id, |_| true)
}

/// Always check the manifest structure and plan. For small queries also check
/// the files that supply the result, without reading unrelated market paths.
pub(super) fn verify_selected(
    dir: &Path,
    id: &RunId,
    include: impl Fn(&str) -> bool,
) -> Result<(Plan, Manifest)> {
    let mut manifest = read_manifest(&dir.join("manifest.json"))?;
    if manifest.run_id != *id
        || !supported_build(
            &manifest.engine,
            &manifest.generator,
            manifest.build.as_ref(),
        )
    {
        return Err(mismatch("manifest.json"));
    }
    let plan_bytes = fs::read(dir.join("plan.json")).map_err(|_| mismatch("plan.json"))?;
    if manifest.sha256.get("plan.json") != Some(&hash(&plan_bytes)) {
        return Err(mismatch("plan.json"));
    }
    let plan: Plan = super::io::parse(&plan_bytes)?;
    use simtick::scenario::Generation;
    let supported_mode = match &plan.scenario.generation {
        Generation::Fictional { .. } => true,
        Generation::International { world } => {
            matches!(manifest.engine.as_str(), "0.9.0" | "0.10.0" | ENGINE)
                || (manifest.engine == "0.8.0" && !world.uses_extensions())
        }
        _ => matches!(
            manifest.engine.as_str(),
            "0.7.0" | "0.8.0" | "0.9.0" | "0.10.0" | ENGINE
        ),
    };
    if !supported_mode {
        return Err(mismatch("plan.json"));
    }
    let design = plan.validate()?;
    if manifest.engine != ENGINE
        && [&plan.control, &design.strategy]
            .iter()
            .any(|s| matches!(s.weighting, simtick::backtest::Weighting::Sector(_)))
    {
        return Err(mismatch("plan.json"));
    }
    let mut expected: BTreeSet<_> = ["plan.json", "review.json", "summary.json", "planning.json"]
        .map(String::from)
        .into();
    // A reproduction record must be present and covered by its child manifest.
    if dir
        .join(lineage::FILE)
        .try_exists()
        .map_err(|_| mismatch(lineage::FILE))?
    {
        if !matches!(
            manifest.engine.as_str(),
            "0.3.0"
                | "0.4.0"
                | "0.4.1"
                | "0.5.0"
                | "0.6.0"
                | "0.7.0"
                | "0.8.0"
                | "0.9.0"
                | "0.10.0"
                | ENGINE
        ) {
            return Err(mismatch(lineage::FILE));
        }
        expected.insert(lineage::FILE.into());
    }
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
        if name == "plan.json" || (name != lineage::FILE && !include(name)) {
            continue;
        }
        let data = fs::read(dir.join(name)).map_err(|_| mismatch(name))?;
        if *sum != hash(&data) {
            return Err(mismatch(name));
        }
        if name == lineage::FILE {
            manifest.reproduction = Some(lineage::decode(&data, id)?);
        }
    }
    Ok((plan, manifest))
}

/// Only mix fee experiments from the same source and target. Hash checking,
/// inspection and replay remain available for compatible older archives.
pub(super) fn require_current(manifest: &Manifest) -> Result<()> {
    let current = Build::current();
    if !manifest.build.as_ref().is_some_and(|saved| {
        saved.source_sha256 == current.source_sha256 && saved.target == current.target
    }) {
        return Err(Error::new(
            "different_build",
            "manifest.build",
            "The saved run has a different or unknown engine build",
            "Run the original plan again in this build before changing fees. Preserve the old run",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_sales_change_has_its_own_generator_version() {
        let build = Build::current();
        assert!(supported_build("0.4.0", "annual-pe-v2", Some(&build)));
        assert!(!supported_build("0.4.0", "annual-pe-v3", Some(&build)));
        assert!(!supported_build(ENGINE, "annual-pe-v2", Some(&build)));
        assert!(supported_build("0.4.1", "annual-pe-v3", Some(&build)));
        assert!(!supported_build("0.4.1", "annual-pe-v4", Some(&build)));
        assert!(supported_build("0.5.0", "annual-pe-v4", Some(&build)));
        assert!(!supported_build("0.5.0", "annual-pe-v3", Some(&build)));
        assert!(supported_build("0.6.0", "annual-pe-v4", Some(&build)));
        assert!(supported_build("0.8.0", "annual-pe-v4", Some(&build)));
        assert!(supported_build("0.9.0", "annual-pe-v4", Some(&build)));
        assert!(supported_build("0.10.0", "annual-pe-v4", Some(&build)));
        assert!(supported_build("0.7.0", "annual-pe-v4", Some(&build)));
        assert!(!supported_build("0.6.0", "annual-pe-v3", Some(&build)));
        assert!(!supported_build(ENGINE, "annual-pe-v3", Some(&build)));
        assert!(supported_build(ENGINE, "annual-pe-v4", Some(&build)));
    }

    #[test]
    fn only_writing_collects_checksums_but_replay_still_checks_the_bytes() {
        let project = tempfile::tempdir().unwrap();
        let id = RunId::try_from("00000000000000000001-1".to_owned()).unwrap();
        let mut writer = Archive::new(project.path(), &id, false);
        writer.bytes("summary.json", b"{}").unwrap();
        assert_eq!(writer.manifest.sha256["summary.json"], hash(b"{}"));
        writer.finish().unwrap();
        let manifest = project.path().join("manifest.json");
        let original = fs::read(&manifest).unwrap();

        let mut replay = Archive::new(project.path(), &id, true);
        replay.bytes("summary.json", b"{}").unwrap();
        assert!(replay.manifest.sha256.is_empty());
        replay.finish().unwrap();
        assert_eq!(fs::read(manifest).unwrap(), original);

        let mut replay = Archive::new(project.path(), &id, true);
        let error = replay.bytes("summary.json", b"{} ").unwrap_err();
        assert_eq!(error.code, "evidence_mismatch");
        assert_eq!(error.field, "summary.json");
        assert_eq!(
            fs::read(project.path().join("summary.json")).unwrap(),
            b"{}"
        );
    }
}
