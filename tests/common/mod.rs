use serde_json::Value;
use std::{path::Path, process::Command};

/// Resolve relative paths from the repository, including the saved fixtures.
pub fn cli(project: &Path, args: &[&str], success: bool) -> Value {
    run(project, args, success, None)
}

/// Resolve relative inputs like design.json inside this test project.
pub fn cli_in_project(project: &Path, args: &[&str], success: bool) -> Value {
    run(project, args, success, Some(project))
}

fn run(project: &Path, args: &[&str], success: bool, working_dir: Option<&Path>) -> Value {
    let mut command = Command::new(env!("CARGO_BIN_EXE_simtick"));
    if let Some(dir) = working_dir {
        command.current_dir(dir);
    }
    let out = command
        .arg("--project")
        .arg(project)
        .args(args)
        .output()
        .unwrap();
    assert_eq!(out.status.success(), success, "{args:?} {out:?}");
    serde_json::from_slice(if success { &out.stdout } else { &out.stderr }).unwrap()
}
