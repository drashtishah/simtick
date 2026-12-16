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
