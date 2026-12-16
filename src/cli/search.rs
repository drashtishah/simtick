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
        let candidate_count = self.additional_variants.len() + 1;
        if validate {
            return Ok(
                json!({"valid":true,"stage":"static","candidates":candidate_count,"discovery_paths_per_candidate":self.plan.seeds.len(),"holdout_paths":self.holdout_count,"resolved":self}),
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
        let mut discovery_rows = Vec::new();
        let mut discovery_means = Vec::new();
        for i in 0..=self.additional_variants.len() {
            let discovery_summary =
                run::run(dir, self.candidate(i)).map_err(|e| e.at(&format!("candidate[{i}]")))?;
            let row = entry(dir, &self.plan, &discovery_summary)?;
            discovery_means.push(read_variant_mean(&row)?);
            discovery_rows.push(row);
        }
        let selected_index = self.winner(&discovery_means)?;
        let mut holdout_plan = self.candidate(selected_index);
        holdout_plan.seeds = fresh_seeds(&self.plan.seeds, self.holdout_count)?;
        let frozen_selection =
            self.selection(id, &discovery_rows, selected_index, &holdout_plan)?;
        save(&dir.join("selection.json"), &frozen_selection)?;
        let holdout_summary = run::run(dir, holdout_plan.clone()).map_err(|e| e.at("holdout"))?;
        let report = report(
            &frozen_selection,
            &entry(dir, &holdout_plan, &holdout_summary)?,
        )?;
        save(&dir.join("result.json"), &report)?;
        Ok(report)
    }

    // The writer and verifier must agree on every field, including resolved defaults.
    fn selection(
        &self,
        id: &str,
        discovery_rows: &[Value],
        selected_index: usize,
        holdout_plan: &Plan,
    ) -> Result<Value> {
        Ok(json!({
            "search_id": id,
            "design_sha256": hash(&encode(self)?),
            "prefer": self.prefer,
            "discovery": discovery_rows,
            "selected_index": selected_index,
            "holdout_plan": holdout_plan
        }))
    }
}

fn fresh_seeds(discovery_seeds: &[u64], holdout_count: usize) -> Result<Vec<u64>> {
    let mut used_seeds: BTreeSet<_> = discovery_seeds.iter().copied().collect();
    let mut holdout_seeds = Vec::with_capacity(holdout_count);
    while holdout_seeds.len() < holdout_count {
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
        if used_seeds.insert(seed) {
            holdout_seeds.push(seed);
        }
    }
    Ok(holdout_seeds)
}

fn entry(dir: &Path, plan: &Plan, summary: &run::RunSummary) -> Result<Value> {
    let run_id = &summary.run_id;
    let run_dir = query::locate(dir, run_id)?;
    let file = run_dir.join("manifest.json");
    let manifest = fs::read(&file).map_err(|e| disk(&file, e))?;
    // Cancelling a huge shared benchmark twice can make two different
    // candidates look identical. Rank their own means on the common paths.
    let variant_values: Vec<_> = plan
        .seeds
        .iter()
        .map(|seed| {
            let pair: Pair = load(&run_dir.join(format!("{seed}/pair.json")))?;
            Ok(pair.overall.variant.get(plan.primary))
        })
        .collect::<Result<_>>()?;
    let variant_mean = summarize(&variant_values)?.mean;
    Ok(
        json!({"run_id":run_id,"manifest_sha256":hash(&manifest),"change":summary.change,
        "variant_mean":variant_mean,"variant_minus_control":summary.variant_minus_control,
        "warning_events":summary.warning_events,"precision":summary.precision}),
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

fn read_variant_mean(row: &Value) -> Result<f64> {
    row["variant_mean"]
        .as_f64()
        .ok_or_else(|| mismatch("variant_mean"))
}

fn report(frozen_selection: &Value, holdout_row: &Value) -> Result<Value> {
    Ok(
        json!({"search_id":frozen_selection["search_id"],"selection_sha256":hash(&encode(frozen_selection)?),
        "primary":frozen_selection["holdout_plan"]["primary"],"prefer":frozen_selection["prefer"],"discovery":frozen_selection["discovery"],
        "selected_index":frozen_selection["selected_index"],"holdout":holdout_row,
        "scope":"Discovery ranks variant_mean on common seeds. The first candidate within 1e-12 of the best wins. In this declaration the holdout compares the chosen rule with the control. Report it separately. Verification cannot detect other uses of the seeds. This result cannot rank the other rules, establish realism or correct for repeated searches."}),
    )
}

// Verify each ordinary run before using its mean to reconstruct the decision.
fn verify_run_and_read_variant_mean(dir: &Path, row: &Value, expected_plan: &Plan) -> Result<f64> {
    let run_id = row["run_id"].as_str().ok_or_else(|| mismatch("run_id"))?;
    let run_dir = query::locate(dir, run_id)?;
    let (saved_plan, manifest) = archive::verify(&run_dir, run_id)?;
    if encode(&saved_plan)? != encode(expected_plan)? {
        return Err(mismatch("plan or summary"));
    }
    let reconstructed_row = entry(
        dir,
        expected_plan,
        &run::load_summary(&run_dir, run_id, expected_plan)?,
    )?;
    if encode(&reconstructed_row)? != encode(row)? {
        return Err(mismatch("plan or summary"));
    }
    run::regenerate(expected_plan, &manifest)?;
    run::replay(&run_dir, run_id)?;
    read_variant_mean(&reconstructed_row)
}

pub(super) fn verify(project: &Path, id: &str) -> Result<Value> {
    let checked = checked_result(project, id)?;
    Ok(
        json!({"verified":true,"search_id":id,"selected_index":checked.selected_index,
        "replayed_runs":checked.replayed_runs}),
    )
}

pub(super) struct CheckedSearch {
    pub question: String,
    pub selected_index: usize,
    pub report: Value,
    replayed_runs: usize,
}

pub(super) fn checked_result(project: &Path, id: &str) -> Result<CheckedSearch> {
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
    let frozen_selection: Value =
        super::io::parse(&selection_bytes).map_err(|e| e.at("selection.json"))?;
    let result_bytes = read("result.json")?;
    let saved_report: Value = super::io::parse(&result_bytes).map_err(|e| e.at("result.json"))?;
    let discovery_rows = frozen_selection["discovery"]
        .as_array()
        .ok_or_else(|| mismatch("discovery"))?;
    if discovery_rows.len() != design.additional_variants.len() + 1 {
        return Err(mismatch("discovery"));
    }
    let discovery_means: Vec<_> = discovery_rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            verify_run_and_read_variant_mean(&dir, row, &design.candidate(i))
                .map_err(|e| e.at(&format!("candidate[{i}]")))
        })
        .collect::<Result<_>>()?;
    let selected_index = design.winner(&discovery_means)?;
    let mut holdout_plan = design.candidate(selected_index);
    // Only the fresh seeds come from the saved plan. Decoding the entire plan
    // first would silently fill missing strategy fields or accept a positional array.
    let discovery_seeds: BTreeSet<_> = holdout_plan.seeds.iter().copied().collect();
    holdout_plan.seeds = serde_json::from_value(frozen_selection["holdout_plan"]["seeds"].clone())
        .map_err(|_| mismatch("selection.json"))?;
    holdout_plan.validate()?;
    if holdout_plan.seeds.len() != design.holdout_count
        || holdout_plan
            .seeds
            .iter()
            .any(|s| *s >= 1u64 << 53 || discovery_seeds.contains(s))
        || encode(&design.selection(id, discovery_rows, selected_index, &holdout_plan)?)?
            != selection_bytes
    {
        return Err(mismatch("selection.json"));
    }
    if encode(&report(&frozen_selection, &saved_report["holdout"])?)? != result_bytes {
        return Err(mismatch("result.json"));
    }
    verify_run_and_read_variant_mean(&dir, &saved_report["holdout"], &holdout_plan)
        .map_err(|e| e.at("holdout"))?;
    Ok(CheckedSearch {
        question: design.plan.question,
        selected_index,
        report: saved_report,
        replayed_runs: discovery_rows.len() + 1,
    })
}
