use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};

fn cli(cwd: &Path, args: &[&str], success: bool) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_simtick"))
        .current_dir(cwd)
        .args(args)
        .output()
        .unwrap();
    assert_eq!(out.status.success(), success, "{args:?} {out:?}");
    serde_json::from_slice(if success { &out.stdout } else { &out.stderr }).unwrap()
}

fn start(cwd: &Path) -> String {
    let plan = cli(cwd, &["example", "carbon"], true);
    fs::write(cwd.join("plan.json"), plan.to_string()).unwrap();
    cli(cwd, &["run", "plan.json"], true)["run_id"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn default_archive_preserves_evidence_and_answer_history() {
    let temp = tempfile::tempdir().unwrap();
    let cwd = temp.path().join("work");
    fs::create_dir(&cwd).unwrap();
    let id = start(&cwd);
    let source = cwd.join(".simtick/runs").join(&id);
    let review = cli(&cwd, &["review", "--run", &id], true);
    let mut names = vec![];
    for finding in ["First reading", "Second reading"] {
        let answer = json!({"question_id":review["questions"][0]["id"],"reviewer":"Reader",
            "finding":finding,"evidence":["7/variant_market.json"]});
        fs::write(cwd.join("answer.json"), answer.to_string()).unwrap();
        let saved = cli(&cwd, &["answer", "--run", &id, "answer.json"], true);
        names.push(saved["file"].as_str().unwrap().to_owned());
    }
    let result = cli(&cwd, &["archive", &id], true);
    let project = temp.path().join("simtick-archives").canonicalize().unwrap();
    assert_eq!(result["project"], json!(project));
    assert_eq!(result["answers"], 2);
    let copy = project.join("runs").join(&id);
    let nested = copy.join("another-project");
    let error = cli(
        &cwd,
        &["archive", &id, "--to", nested.to_str().unwrap()],
        false,
    );
    assert_eq!(error["error"]["code"], "archive_destination");
    assert!(!nested.exists());
    for name in names
        .iter()
        .map(String::as_str)
        .chain(["manifest.json", "7/variant_market.json"])
    {
        assert_eq!(
            fs::read(copy.join(name)).unwrap(),
            fs::read(source.join(name)).unwrap()
        );
    }
    let read = |command| {
        cli(
            &cwd,
            &["--project", "../simtick-archives", command, "--run", &id],
            true,
        )
    };
    assert_eq!(read("verify")["verified"], true);
    assert_eq!(read("replay")["replayed"], true);
    assert_eq!(read("review"), cli(&cwd, &["review", "--run", &id], true));
    fs::write(copy.join("summary.json"), "preserve").unwrap();
    assert_eq!(
        cli(&cwd, &["archive", &id], false)["error"]["code"],
        "archive_exists"
    );
    assert_eq!(fs::read(copy.join("summary.json")).unwrap(), b"preserve");
    assert_eq!(cli(&cwd, &["verify", "--run", &id], true)["verified"], true);
}

#[test]
fn rejects_nested_destination_existing_empty_run_and_damaged_evidence() {
    let temp = tempfile::tempdir().unwrap();
    let cwd = temp.path();
    let id = start(cwd);
    let archive = |dest| cli(cwd, &["archive", &id, "--to", dest], false);
    assert_eq!(
        archive(".simtick/copy")["error"]["code"],
        "archive_destination"
    );
    assert!(!cwd.join(".simtick/copy").exists());
    let empty = cwd.join("other/runs").join(&id);
    fs::create_dir_all(&empty).unwrap();
    assert_eq!(archive("other")["error"]["code"], "archive_exists");
    assert_eq!(fs::read_dir(empty).unwrap().count(), 0);
    let source = cwd.join(".simtick/runs").join(&id);
    fs::create_dir(source.join("answers")).unwrap();
    fs::write(source.join("answers/bad.json"), "{}").unwrap();
    archive("broken");
    fs::remove_file(source.join("answers/bad.json")).unwrap();
    fs::write(source.join("7/control.json"), "{}").unwrap();
    assert_eq!(archive("broken")["error"]["code"], "evidence_mismatch");
    assert!(!cwd.join("broken").exists());
}

#[cfg(unix)]
#[test]
fn refuses_links_even_when_the_hash_matches() {
    use std::os::unix::fs::symlink;
    let temp = tempfile::tempdir().unwrap();
    let cwd = temp.path();
    let id = start(cwd);
    let archive = || cli(cwd, &["archive", &id, "--to", "other"], false);
    fs::create_dir(cwd.join("other")).unwrap();
    symlink(cwd.join(".simtick/runs"), cwd.join("other/runs")).unwrap();
    archive();
    fs::remove_file(cwd.join("other/runs")).unwrap();
    let file = cwd.join(".simtick/runs").join(&id).join("7/market.json");
    fs::rename(&file, cwd.join("external")).unwrap();
    symlink(cwd.join("external"), &file).unwrap();
    assert_eq!(archive()["error"]["code"], "archive_layout");
    assert!(!cwd.join("other/runs").exists());
}

#[test]
fn relative_destination_and_custom_project_default() {
    let temp = tempfile::tempdir().unwrap();
    let cwd = temp.path();
    let id = start(cwd);
    let first = cli(cwd, &["archive", &id, "--to", "studies/first copy"], true);
    let expected = cwd.join("studies/first copy").canonicalize().unwrap();
    assert_eq!(first["project"], json!(expected));
    let second = cli(
        cwd,
        &["--project", "studies/first copy", "archive", &id],
        true,
    );
    let sibling = cwd
        .join("studies/first copy-archives")
        .canonicalize()
        .unwrap();
    assert_eq!(second["project"], json!(sibling));
    assert!(
        sibling
            .join("runs")
            .join(&id)
            .join("manifest.json")
            .is_file()
    );
}
