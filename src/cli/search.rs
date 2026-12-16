//! Store a declared rule search and reconstruct the decision from its evidence.
mod design;
pub(super) use design::{Search, demo};

use super::{
    archive,
    io::{disk, encode, hash, load, save, stamp},
    query, run,
};
use rand::{RngCore, rngs::OsRng};
use serde_json::{Value, json};
use simtick::{
    Error, Result,
    analysis::{Pair, summarize},
    experiment::Plan,
};
use std::{collections::BTreeSet, fs, path::Path};

impl Search {
    pub(super) fn start(self, project: &Path, validate: bool) -> Result<Value> {
        self.validate()?;
        let n = self.additional_variants.len() + 1;
        if validate {
            return Ok(
                json!({"valid":true,"stage":"static","candidates":n,"discovery_paths_per_candidate":self.plan.seeds.len(),"holdout_paths":self.holdout_count,"resolved":self}),
            );
        }
        let id = stamp()?;
        let root = project.join("searches");
        fs::create_dir_all(&root).map_err(|e| disk(&root, e))?;
        let dir = root.join(&id);
        fs::create_dir(&dir).map_err(|e| disk(&dir, e))?;
        let report = self.execute(&dir, &id).map_err(|mut e| {
            e.hint = format!(
                "{}. No complete search result. Inspect {} with history and status before retrying",
                e.hint,
                dir.display()
            );
            e.at(&format!("searches/{id}"))
        })?;
        Ok(json!({"search_id":id,"project":dir,"result":report,
            "verify":["simtick","--project",project,"search","--verify",id]}))
    }

    fn execute(&self, dir: &Path, id: &str) -> Result<Value> {
        save(&dir.join("design.json"), self)?;
        let mut discovery = Vec::new();
        let mut means = Vec::new();
        for i in 0..=self.additional_variants.len() {
            let result =
                run::run(dir, self.candidate(i)).map_err(|e| e.at(&format!("candidate[{i}]")))?;
            let row = entry(dir, &self.plan, &result)?;
            means.push(mean(&row)?);
            discovery.push(row);
        }
        let selected = self.winner(&means)?;
        let mut plan = self.candidate(selected);
        plan.seeds = fresh_seeds(&self.plan.seeds, self.holdout_count)?;
        let frozen = self.selection(id, &discovery, selected, &plan)?;
        save(&dir.join("selection.json"), &frozen)?;
        let trial = run::run(dir, plan.clone()).map_err(|e| e.at("holdout"))?;
        let report = report(&frozen, &entry(dir, &plan, &trial)?)?;
        save(&dir.join("result.json"), &report)?;
        Ok(report)
    }

    // The writer and verifier must agree on every field, including resolved defaults.
    fn selection(
        &self,
        id: &str,
        discovery: &[Value],
        selected: usize,
        plan: &Plan,
    ) -> Result<Value> {
        Ok(json!({
            "search_id": id,
            "design_sha256": hash(&encode(self)?),
            "prefer": self.prefer,
            "discovery": discovery,
            "selected_index": selected,
            "holdout_plan": plan
        }))
    }
}

fn fresh_seeds(discovery: &[u64], n: usize) -> Result<Vec<u64>> {
    let mut used: BTreeSet<_> = discovery.iter().copied().collect();
    let mut seeds = Vec::with_capacity(n);
    while seeds.len() < n {
        let mut bytes = [0; 8];
        OsRng.try_fill_bytes(&mut bytes).map_err(|e| {
            Error::new(
                "randomness",
                "holdout",
                e.to_string(),
                "Restore OS randomness before a new search",
            )
        })?;
        let seed = u64::from_le_bytes(bytes) >> 11; // lossless in binary64 JSON clients
        if used.insert(seed) {
            seeds.push(seed);
        }
    }
    Ok(seeds)
}

fn entry(dir: &Path, plan: &Plan, summary: &Value) -> Result<Value> {
    let id = summary["run_id"]
        .as_str()
        .ok_or_else(|| mismatch("summary.run_id"))?;
    let path = query::locate(dir, id)?;
    let file = path.join("manifest.json");
    let manifest = fs::read(&file).map_err(|e| disk(&file, e))?;
    // Cancelling a huge shared benchmark twice can make two different
    // candidates look identical. Rank their own means on the common paths.
    let values: Vec<_> = plan
        .seeds
        .iter()
        .map(|seed| {
            let pair: Pair = load(&path.join(format!("{seed}/pair.json")))?;
            Ok(pair.overall.variant.get(plan.primary))
        })
        .collect::<Result<_>>()?;
    let variant_mean = summarize(&values)?.mean;
    Ok(
        json!({"run_id":id,"manifest_sha256":hash(&manifest),"change":summary["change"],
        "variant_mean":variant_mean,"variant_minus_control":summary["variant_minus_control"],
        "warning_events":summary["warning_events"],"precision":summary["precision"]}),
    )
}

fn mismatch(field: &str) -> Error {
    Error::new(
        "evidence_mismatch",
        field,
        "Missing or inconsistent search evidence",
        "Check design.json, selection.json and result.json against the original search folder",
    )
}

fn mean(row: &Value) -> Result<f64> {
    row["variant_mean"]
        .as_f64()
        .ok_or_else(|| mismatch("variant_mean"))
}

fn report(frozen: &Value, holdout: &Value) -> Result<Value> {
    Ok(
        json!({"search_id":frozen["search_id"],"selection_sha256":hash(&encode(frozen)?),
        "primary":frozen["holdout_plan"]["primary"],"prefer":frozen["prefer"],"discovery":frozen["discovery"],
        "selected_index":frozen["selected_index"],"holdout":holdout,
        "scope":"Discovery ranks variant_mean on common seeds. The first candidate within 1e-12 of the best wins. In this declaration the holdout compares the chosen rule with the control. Report it separately. Verification cannot detect other uses of the seeds. This result cannot rank the other rules, establish realism or correct for repeated searches."}),
    )
}

// Verify each ordinary run before using its mean to reconstruct the decision.
fn checked(dir: &Path, row: &Value, expected: &Plan) -> Result<f64> {
    let id = row["run_id"].as_str().ok_or_else(|| mismatch("run_id"))?;
    let path = query::locate(dir, id)?;
    let (saved, manifest) = archive::verify(&path, id)?;
    if encode(&saved)? != encode(expected)? {
        return Err(mismatch("plan or summary"));
    }
    let actual = entry(dir, expected, &load(&path.join("summary.json"))?)?;
    if encode(&actual)? != encode(row)? {
        return Err(mismatch("plan or summary"));
    }
    run::regenerate(expected, &manifest)?;
    run::replay(&path, id)?;
    mean(&actual)
}

pub(super) fn verify(project: &Path, id: &str) -> Result<Value> {
    if !query::valid(id) {
        return Err(mismatch("search_id"));
    }
    let dir = project.join("searches").join(id);
    let read = |file: &str| fs::read(dir.join(file)).map_err(|e| disk(&dir.join(file), e));
    let design_bytes = read("design.json")?;
    let design: Search = super::io::parse(&design_bytes).map_err(|e| e.at("design.json"))?;
    design.validate()?;
    if encode(&design)? != design_bytes {
        return Err(mismatch("design.json"));
    }
    let selection_bytes = read("selection.json")?;
    let frozen: Value = super::io::parse(&selection_bytes).map_err(|e| e.at("selection.json"))?;
    let result_bytes = read("result.json")?;
    let saved: Value = super::io::parse(&result_bytes).map_err(|e| e.at("result.json"))?;
    let rows = frozen["discovery"]
        .as_array()
        .ok_or_else(|| mismatch("discovery"))?;
    if rows.len() != design.additional_variants.len() + 1 {
        return Err(mismatch("discovery"));
    }
    let means: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            checked(&dir, row, &design.candidate(i)).map_err(|e| e.at(&format!("candidate[{i}]")))
        })
        .collect::<Result<_>>()?;
    let selected = design.winner(&means)?;
    let mut plan = design.candidate(selected);
    // Only the fresh seeds come from the saved plan. Decoding the entire plan
    // first would silently fill missing strategy fields or accept a positional array.
    let seen: BTreeSet<_> = plan.seeds.iter().copied().collect();
    plan.seeds = serde_json::from_value(frozen["holdout_plan"]["seeds"].clone())
        .map_err(|_| mismatch("selection.json"))?;
    plan.validate()?;
    if plan.seeds.len() != design.holdout_count
        || plan
            .seeds
            .iter()
            .any(|s| *s >= 1u64 << 53 || seen.contains(s))
        || encode(&design.selection(id, rows, selected, &plan)?)? != selection_bytes
    {
        return Err(mismatch("selection.json"));
    }
    if encode(&report(&frozen, &saved["holdout"])?)? != result_bytes {
        return Err(mismatch("result.json"));
    }
    checked(&dir, &saved["holdout"], &plan).map_err(|e| e.at("holdout"))?;
    Ok(
        json!({"verified":true,"search_id":id,"selected_index":selected,"replayed_runs":rows.len()+1}),
    )
}
