use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::Command};

const PREVIOUS: &str = "tests/fixtures/0.2.1";
const SOURCE: &str = "01797420463912304000-53518";
const SEARCH: &str = "tests/fixtures/0.2.1/searches/01797420182697340000-51526";
const RULE: &str = "01797420182697905000-51526";

fn cli(project: &Path, args: &[&str], success: bool) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_simtick"))
        .arg("--project")
        .arg(project)
        .args(args)
        .output()
        .unwrap();
    assert_eq!(out.status.success(), success, "{args:?} {out:?}");
    serde_json::from_slice(if success { &out.stdout } else { &out.stderr }).unwrap()
}

fn sha(path: &Path) -> String {
    format!("{:x}", Sha256::digest(fs::read(path).unwrap()))
}

#[test]
fn previous_scenario_gets_a_new_portable_record_without_new_seeds() {
    let work = tempfile::tempdir().unwrap();
    let dest = work.path();
    let original = Path::new(PREVIOUS).join("runs").join(SOURCE);
    let digest = sha(&original.join("manifest.json"));
    let result = cli(dest, &["reproduce", SOURCE, "--from", PREVIOUS], true);
    let id = result["run_id"].as_str().unwrap();
    let record = &result["reproduction"];
    assert_ne!(SOURCE, id);
    assert_eq!(record["source_run_id"], SOURCE);
    assert_eq!(record["run_id"], id);
    assert_eq!(record["source_manifest_sha256"], digest);
    assert_eq!(
        record["source_plan_sha256"],
        sha(&original.join("plan.json"))
    );
    assert_eq!(record["source_engine"], "0.2.1");
    for field in ["same_plan", "same_markets", "same_results"] {
        assert_eq!(record[field], true);
    }
    assert_eq!(record["primary_delta_difference"]["max_absolute"], 0.0);
    assert_eq!(result["next_argv"][0][2], json!(dest));
    let compare = cli(dest, &["compare", SOURCE, id, "--from", PREVIOUS], true);
    assert_eq!(compare["same_results"], true);
    assert_eq!(compare["changed_fields"], json!([]));
    assert_eq!(compare["right"]["engine"], env!("CARGO_PKG_VERSION"));
    assert_eq!(
        cli(dest, &["status", "--run", id], true)["reproduction"],
        *record
    );
    assert_eq!(
        cli(dest, &["verify", "--run", id, "--regenerate"], true)["regenerated_markets"],
        4
    );
    let archive = tempfile::tempdir().unwrap();
    cli(
        dest,
        &["archive", id, "--to", archive.path().to_str().unwrap()],
        true,
    );
    assert_eq!(
        cli(archive.path(), &["replay", "--run", id], true)["pairs"],
        2
    );
    let listed = cli(archive.path(), &["history", "--details"], true);
    assert_eq!(listed["attempts"][0]["reproduction"], *record);
    assert_eq!(listed["attempts"][0]["histories"], 2);
    assert_eq!(sha(&original.join("manifest.json")), digest);
    let variant = archive
        .path()
        .join("runs")
        .join(id)
        .join("7/variant_market.json");
    fs::write(variant, "changed").unwrap();
    let damaged = cli(archive.path(), &["history", "--details"], true);
    let row = &damaged["attempts"][0];
    assert_eq!(row["integrity"], "error");
    assert!(row.get("reproduction").is_none() && row.get("variant_minus_control").is_none());
    assert_eq!(cli(dest, &["verify", "--run", id], true)["verified"], true);
}

#[test]
fn reject_a_destination_inside_the_source_before_creating_anything() {
    let work = tempfile::tempdir().unwrap();
    let dest = work.path();
    cli(
        Path::new(SEARCH),
        &["archive", RULE, "--to", dest.to_str().unwrap()],
        true,
    );
    let original = dest.join("runs").join(RULE);
    let args = ["reproduce", RULE, "--from", dest.to_str().unwrap()];
    cli(&original, &args, false);
    assert!(!original.join("runs").exists());
    #[cfg(unix)]
    {
        let link = dest.join("alias");
        std::os::unix::fs::symlink(&original, &link).unwrap();
        cli(&link.join("nested"), &args, false);
        assert!(!original.join("nested").exists());
        let project = dest.join("other");
        fs::create_dir(&project).unwrap();
        std::os::unix::fs::symlink(&original, project.join("runs")).unwrap();
        cli(&project, &args, false);
        // A linked runs directory can resolve to a directory with any name.
        let linked = dest.join("linked-project");
        fs::create_dir(&linked).unwrap();
        let storage = dest.join("offsite");
        fs::rename(dest.join("runs"), &storage).unwrap();
        std::os::unix::fs::symlink(&storage, linked.join("runs")).unwrap();
        let through_link = linked.join("runs").join(RULE);
        cli(
            &through_link,
            &["reproduce", RULE, "--from", linked.to_str().unwrap()],
            false,
        );
        assert!(!through_link.join("runs").exists());
        fs::rename(storage, dest.join("runs")).unwrap();
    }
    assert_eq!(
        cli(dest, &["verify", "--run", RULE], true)["verified"],
        true
    );
}

#[test]
fn findings_stay_with_the_source_and_broken_evidence_is_isolated() {
    let work = tempfile::tempdir().unwrap();
    let p = work.path();
    cli(
        Path::new(SEARCH),
        &["archive", RULE, "--to", p.to_str().unwrap()],
        true,
    );
    let question = cli(p, &["review", "--run", RULE], true)["questions"][0]["id"].clone();
    let finding = json!({"question_id":question,"reviewer":"Reader","finding":"Check first weights","evidence":["7/pair.json"]});
    let file = p.join("finding.json");
    fs::write(&file, finding.to_string()).unwrap();
    cli(p, &["answer", "--run", RULE, file.to_str().unwrap()], true);
    let child = cli(p, &["reproduce", RULE], true);
    let id = child["run_id"].as_str().unwrap();
    assert_eq!(
        cli(p, &["review", "--run", RULE], true)["answers"],
        json!([finding])
    );
    assert_eq!(cli(p, &["review", "--run", id], true)["answers"], json!([]));
    let dir = p.join("runs").join(id);
    let record = dir.join("reproduction.json");
    let manifest = dir.join("manifest.json");
    let mut original: Value = serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
    assert_eq!(original["sha256"]["reproduction.json"], sha(&record));
    let content = fs::read(&record).unwrap();
    let build_hash = child["reproduction"]["source_build"]["source_sha256"]
        .as_str()
        .unwrap();
    let bad_build = std::str::from_utf8(&content)
        .unwrap()
        .replace(build_hash, "invalid");
    fs::write(&record, bad_build).unwrap();
    let mut changed = original.clone();
    changed["sha256"]["reproduction.json"] = json!(sha(&record));
    fs::write(&manifest, changed.to_string()).unwrap();
    cli(p, &["verify", "--run", id], false);
    fs::write(&manifest, original.to_string()).unwrap();
    fs::write(&record, "{}").unwrap();
    for command in ["verify", "status", "replay"] {
        assert_eq!(
            cli(p, &[command, "--run", id], false)["error"]["code"],
            "evidence_mismatch"
        );
    }
    cli(p, &["reproduce", id], false);
    let list = cli(p, &["history", "--details"], true);
    assert_eq!(list["attempts"].as_array().unwrap().len(), 2);
    assert_eq!(list["attempts"][0]["integrity"], "error");
    assert!(list["attempts"][0].get("reproduction").is_none());
    assert_eq!(list["attempts"][1]["integrity"], "verified");
    original["sha256"]["reproduction.json"] = json!(sha(&record));
    fs::write(&manifest, original.to_string()).unwrap();
    cli(p, &["verify", "--run", id], false);
    original["sha256"]
        .as_object_mut()
        .unwrap()
        .remove("reproduction.json");
    fs::write(&manifest, original.to_string()).unwrap();
    fs::write(&record, content).unwrap();
    cli(p, &["verify", "--run", id], false);
}

#[test]
fn only_the_new_builds_reproduction_can_be_reused_for_a_fee_study() {
    let work = tempfile::tempdir().unwrap();
    let p = work.path();
    cli(
        Path::new(SEARCH),
        &["archive", RULE, "--to", p.to_str().unwrap()],
        true,
    );
    let copied = cli(p, &["compare", RULE, RULE, "--from", SEARCH], true);
    assert_eq!(copied["same_results"], true);
    let fees = |id: &str, ok| {
        cli(
            p,
            &["cost-sensitivity", "--run", id, "--cost-bps", "25"],
            ok,
        )
    };
    assert_eq!(fees(RULE, false)["error"]["code"], "different_build");
    assert_eq!(
        cli(p, &["history"], true)["attempts"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let child = cli(p, &["reproduce", RULE], true);
    let id = child["run_id"].as_str().unwrap();
    let report = fees(id, true);
    assert_eq!(report["matched_markets"], 1);
    assert_eq!(report["first"]["run_id"], id);
    assert_eq!(report["second"]["cost_bps"], 25.0);
    assert_eq!(report["change_in_effect"]["mean"], 0.0);
}

#[test]
fn a_030_reproduction_can_be_a_source_but_a_021_run_cannot_claim_lineage() {
    let work = tempfile::tempdir().unwrap();
    let source = "01797422949679694000-61826";
    let project = "tests/fixtures/0.3.0";
    let child = cli(work.path(), &["reproduce", source, "--from", project], true);
    let id = child["run_id"].as_str().unwrap();
    let status = cli(work.path(), &["status", "--run", id], true);
    assert_eq!(status["reproduction"]["source_engine"], "0.3.0");
    assert_eq!(status["reproduction"]["source_run_id"], source);
    assert_eq!(status["reproduction"]["same_results"], true);

    // A writer predating reproduction records could never have emitted this file.
    let file = work.path().join("runs").join(id).join("manifest.json");
    let mut manifest: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    manifest["engine"] = json!("0.2.1");
    fs::write(file, manifest.to_string()).unwrap();
    let error = cli(work.path(), &["verify", "--run", id], false);
    assert_eq!(error["error"]["code"], "evidence_mismatch");
    assert_eq!(error["error"]["field"], "reproduction.json");
}
