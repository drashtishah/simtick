//! Exercise failed writes and inconsistent archives through the actual CLI.
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::Command};

fn cli(project: &Path, args: &[&str], success: bool) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_simtick"))
        .current_dir(project)
        .arg("--project")
        .arg(project)
        .args(args)
        .output()
        .unwrap();
    assert_eq!(out.status.success(), success, "{args:?} {out:?}");
    let (response, empty) = if success {
        (out.stdout, out.stderr)
    } else {
        (out.stderr, out.stdout)
    };
    assert!(empty.is_empty(), "{args:?}");
    serde_json::from_slice(&response).unwrap()
}

fn run(project: &Path, plan: &Value, success: bool) -> Value {
    fs::write(project.join("input.json"), plan.to_string()).unwrap();
    cli(project, &["run", "input.json"], success)
}

fn start(project: &Path, example: &str) -> String {
    let plan = cli(project, &["example", example], true);
    run(project, &plan, true)["run_id"].as_str().unwrap().into()
}

#[test]
fn retry_after_a_late_failure_preserves_the_earlier_pair_and_diagnostic() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let mut plan = cli(p, &["example", "custom"], true);
    plan["seeds"] = json!([19, 7]);
    // Kiln stays above $9 million annual sales for seed 19. In month 8 of
    // seed 7 it falls to $8.24 million and no company clears the threshold.
    plan["comparison"]["variant"]["weighting"] =
        json!({"score":{"sub":["revenue",{"constant":9_000_000}]}});
    let rejected = run(p, &plan, false);
    let status = cli(p, &["status"], true);
    let id = status["run_id"].as_str().unwrap();
    assert_eq!(status["status"], "failed");
    assert_eq!(rejected["error"]["code"], "invalid_strategy");
    assert_eq!(
        rejected["error"]["field"],
        format!("failures/{id}.seed[7].variant.strategy.weighting")
    );
    let failed = p.join("failures").join(id);
    let first_pair = fs::read(failed.join("19/pair.json")).unwrap();
    assert!(!failed.join("7/pair.json").exists());
    assert!(!failed.join("manifest.json").exists());
    assert_eq!(
        cli(p, &["verify", "--run", id], false)["error"]["code"],
        "unknown_run"
    );

    plan["comparison"]["variant"]["weighting"]["score"]["sub"][1]["constant"] = json!(8_000_000);
    let retry = run(p, &plan, true);
    let next = retry["run_id"].as_str().unwrap();
    assert_ne!(id, next);
    assert_eq!(cli(p, &["replay", "--run", next], true)["pairs"], 2);
    assert_eq!(cli(p, &["status", "--run", id], true), status);
    assert_eq!(fs::read(failed.join("19/pair.json")).unwrap(), first_pair);
    assert_eq!(
        cli(p, &["history"], true)["attempts"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn status_rejects_an_incomplete_or_misfiled_failure_record() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let mut plan = cli(p, &["example", "carbon"], true);
    plan["comparison"]["values"] = json!([1e308, 0, 0]);
    assert_eq!(run(p, &plan, false)["error"]["code"], "numeric_range");
    let status = cli(p, &["status"], true);
    let id = status["run_id"].as_str().unwrap();
    let file = p.join("failures").join(id).join("failure.json");
    for (pointer, replacement) in [
        ("/run_id", json!("00000000000000000001-1")),
        ("", json!({})),
        ("/event", json!("hold")),
        ("/severity", json!("info")),
        ("/error", json!(["bad", "x", "oops", "fix", false])),
        ("/error/field", json!("")),
        ("/error/hint", json!("  ")),
        ("/error/code", json!(" ")),
        ("/error/message", json!("")),
        ("/error/retryable", Value::Null),
    ] {
        let mut record = status["failure"].clone();
        *record.pointer_mut(pointer).unwrap() = replacement;
        fs::write(&file, record.to_string()).unwrap();
        let rejected = cli(p, &["status", "--run", id], false);
        assert_eq!(rejected["error"]["code"], "evidence_mismatch");
        assert_eq!(rejected["error"]["field"], "failure.json");
    }
    fs::write(&file, b"{").unwrap();
    assert_eq!(cli(p, &["status"], false)["error"]["code"], "invalid_json");
}

#[test]
fn failed_and_interrupted_answer_writes_never_count_as_findings() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let id = start(p, "cap");
    let args = ["answer", "--run", &id, "finding.json"];
    let review = ["review", "--run", &id];
    let original = cli(p, &review, true);
    let finding = json!({"question_id":"integrity","reviewer":"test","finding":"Checked pair 7","evidence":["7/pair.json"]});
    fs::write(p.join("finding.json"), finding.to_string()).unwrap();
    let answers = p.join("runs").join(&id).join("answers");
    // A regular file blocks directory creation, even under elevated privileges.
    fs::write(&answers, b"occupied").unwrap();
    assert_eq!(cli(p, &args, false)["error"]["code"], "io");
    assert_eq!(fs::read(&answers).unwrap(), b"occupied");
    fs::rename(&answers, p.join("obstruction")).unwrap();
    fs::create_dir(&answers).unwrap();
    // Model an interruption after writing the bytes but before final rename.
    let pending = answers.join("00000000000000000001-1.pending");
    fs::write(&pending, finding.to_string()).unwrap();
    assert_eq!(cli(p, &review, true), original);
    cli(p, &args, true);
    assert_eq!(cli(p, &review, true)["answers"], json!([finding]));
    assert_eq!(fs::read_to_string(&pending).unwrap(), finding.to_string());
    assert_eq!(cli(p, &["replay", "--run", &id], true)["replayed"], true);
}

// Simulate an internally inconsistent export with a fresh, matching checksum.
// This separates the guarantees of hashing, regeneration and replay.
fn replace_and_rehash(dir: &Path, name: &str, bytes: &[u8]) {
    fs::write(dir.join(name), bytes).unwrap();
    let path = dir.join("manifest.json");
    let mut manifest: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    manifest["sha256"][name] = json!(format!("{:x}", Sha256::digest(bytes)));
    fs::write(path, manifest.to_string()).unwrap();
}

#[test]
fn a_rehashed_variant_with_different_shocks_fails_both_independent_checks() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let id = start(p, "carbon");
    let dir = p.join("runs").join(&id);
    let file = "7/variant_market.json";
    let mut variant: simtick::generator::Market =
        serde_json::from_slice(&fs::read(dir.join(file)).unwrap()).unwrap();
    variant.frames[7].stocks[0].company_shock += 0.01;
    let changed = serde_json::to_vec(&variant).unwrap();
    replace_and_rehash(&dir, file, &changed);
    assert_eq!(cli(p, &["verify", "--run", &id], true)["verified"], true);
    let rebuilt = cli(p, &["verify", "--run", &id, "--regenerate"], false);
    assert_eq!(rebuilt["error"]["code"], "regeneration_mismatch");
    assert_eq!(rebuilt["error"]["field"], file);
    let replay = cli(p, &["replay", "--run", &id], false);
    assert_eq!(replay["error"]["code"], "unpaired_shocks");
    assert_eq!(replay["error"]["field"], "seed[7].scenario");
    assert_eq!(fs::read(dir.join(file)).unwrap(), changed);
}

#[test]
fn a_rehashed_pair_from_another_seed_cannot_start_a_fee_study() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let id = start(p, "cap");
    let dir = p.join("runs").join(&id);
    let other = fs::read(dir.join("19/pair.json")).unwrap();
    replace_and_rehash(&dir, "7/pair.json", &other);
    assert_eq!(
        cli(p, &["verify", "--run", &id, "--regenerate"], true)["regenerated_markets"],
        3
    );
    let before = cli(p, &["history"], true);
    let rejected = cli(
        p,
        &["cost-sensitivity", "--run", &id, "--cost-bps", "25"],
        false,
    );
    assert_eq!(rejected["error"]["code"], "evidence_mismatch");
    assert_eq!(rejected["error"]["field"], "seed[7].7/pair.json");
    assert_eq!(cli(p, &["history"], true), before);
    assert_eq!(fs::read(dir.join("7/pair.json")).unwrap(), other);
}
