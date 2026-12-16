//! Real bytes from the previous writer. The current executable never rewrites this fixture.
use serde_json::Value;
use std::{path::Path, process::Command};

const SEARCH: &str = "01797420182697340000-51526";
const FIRST: &str = "01797420182697905000-51526";

fn read(project: &Path, args: &[&str]) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_simtick"))
        .arg("--project")
        .arg(project)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn previous_writer_still_supports_inspection_replay_and_selection() {
    let root = Path::new("tests/fixtures/0.2.1");
    let project = root.join("searches").join(SEARCH);
    let proof = read(&project, &["verify", "--run", FIRST, "--regenerate"]);
    assert_eq!(proof["engine"], "0.2.1");
    assert_eq!(proof["regenerated_markets"], 1);
    let status = read(&project, &["status", "--run", FIRST]);
    assert_eq!(status["summary"]["variant_minus_control"]["count"], 1);
    let distribution = &status["summary"]["variant_minus_control"];
    assert_eq!(distribution.get("sample_sd"), Some(&Value::Null));
    assert_eq!(distribution.get("monte_carlo_se"), Some(&Value::Null));
    let pair = read(&project, &["inspect", "--run", FIRST, "--seed", "7"]);
    assert_eq!(pair["overall"]["variant"]["mean_hhi"], 0.28);
    assert_eq!(read(&project, &["replay", "--run", FIRST])["pairs"], 1);
    let decision = read(root, &["search", "--verify", SEARCH]);
    assert_eq!(decision["selected_index"], 1);
    assert_eq!(decision["replayed_runs"], 3);
}

// Recreate the earlier 0.2.0 summary shape in a disposable directory. This
// tests reading and the version gate, not numerical replay by the 0.2.0 engine.
#[test]
fn old_summaries_need_no_invented_uncertainty() {
    use sha2::{Digest, Sha256};
    use std::fs;
    let tmp = tempfile::tempdir().unwrap();
    let project = tmp.path();
    let from = Path::new("tests/fixtures/0.2.1/searches")
        .join(SEARCH)
        .join("runs")
        .join(FIRST);
    let to = project.join("runs").join(FIRST);
    fs::create_dir_all(to.join("7")).unwrap();
    for folder in ["", "7"] {
        for item in fs::read_dir(from.join(folder)).unwrap() {
            let item = item.unwrap();
            if item.file_type().unwrap().is_file() {
                fs::copy(item.path(), to.join(folder).join(item.file_name())).unwrap();
            }
        }
    }
    let load = |name| serde_json::from_slice::<Value>(&fs::read(to.join(name)).unwrap()).unwrap();
    let mut summary = load("summary.json");
    for key in ["precision", "all_noise_zero"] {
        summary.as_object_mut().unwrap().remove(key);
    }
    for key in ["sample_sd", "monte_carlo_se"] {
        summary["variant_minus_control"]
            .as_object_mut()
            .unwrap()
            .remove(key);
    }
    let bytes = summary.to_string();
    let mut manifest = load("manifest.json");
    manifest.as_object_mut().unwrap().remove("build");
    manifest["engine"] = "0.2.0".into();
    manifest["generator"] = "annual-pe-v1".into();
    manifest["sha256"]["summary.json"] = format!("{:x}", Sha256::digest(&bytes)).into();
    fs::write(to.join("summary.json"), bytes).unwrap();
    fs::write(to.join("manifest.json"), manifest.to_string()).unwrap();
    let result = read(project, &["status", "--run", FIRST]);
    assert!(result["summary"].get("precision").is_none());
    assert!(result["summary"]["variant_minus_control"]["sample_sd"].is_null());
}

#[test]
fn previous_scenario_keeps_both_markets_and_uncertainty() {
    let project = Path::new("tests/fixtures/0.2.1");
    let id = "01797420463912304000-53518";
    let proof = read(project, &["verify", "--run", id, "--regenerate"]);
    assert_eq!(proof["regenerated_markets"], 4);
    let summary = &read(project, &["status", "--run", id])["summary"];
    assert_eq!(summary["paired_by"], "aligned_background_shocks");
    let stats = &summary["variant_minus_control"];
    assert_eq!(stats["count"], 2);
    assert!(stats["mean"].as_f64().unwrap() < 0.0);
    let sd = stats["sample_sd"].as_f64().unwrap();
    let se = stats["monte_carlo_se"].as_f64().unwrap();
    assert!(sd > 1e-7 && (se - sd / 2.0_f64.sqrt()).abs() < 1e-15);
    assert_eq!(read(project, &["replay", "--run", id])["pairs"], 2);
}

#[test]
fn reproduction_from_030_keeps_its_older_source_and_market() {
    let root = Path::new("tests/fixtures/0.3.0");
    let id = "01797422949679694000-61826";
    let proof = read(root, &["verify", "--run", id, "--regenerate"]);
    assert_eq!(proof["engine"], "0.3.0");
    assert_eq!(proof["regenerated_markets"], 1);
    let index = read(root, &["history", "--details"]);
    let run = &index["attempts"][0];
    assert_eq!(run["integrity"], "verified");
    assert_eq!(run["reproduction"]["source_run_id"], FIRST);
    assert_eq!(run["reproduction"]["source_engine"], "0.2.1");
    assert_eq!(run["reproduction"]["same_results"], true);
    assert_eq!(read(root, &["replay", "--run", id])["pairs"], 1);
    let source = Path::new("tests/fixtures/0.2.1/searches").join(SEARCH);
    let source_dir = source.join("runs").join(FIRST);
    for (file, key) in [
        ("plan.json", "source_plan_sha256"),
        ("manifest.json", "source_manifest_sha256"),
    ] {
        use sha2::{Digest, Sha256};
        let bytes = std::fs::read(source_dir.join(file)).unwrap();
        assert_eq!(
            run["reproduction"][key],
            format!("{:x}", Sha256::digest(bytes))
        );
    }
    let comparison = read(
        root,
        &["compare", FIRST, id, "--from", source.to_str().unwrap()],
    );
    assert_eq!(comparison["same_plan"], true);
    assert_eq!(comparison["same_results"], true);
    assert_eq!(comparison["same_markets"], true);
    assert_eq!(comparison["primary_delta_difference"]["max_absolute"], 0.0);
}
