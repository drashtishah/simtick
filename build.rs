//! Record the source inputs even in a checkout without Git metadata.
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn sources(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if entry.file_type().unwrap().is_dir() {
            sources(&path, files);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            files.push(path);
        }
    }
}

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

// Never label a dirty snapshot with the revision of an earlier clean one.
fn revision(inputs: &[&str]) -> Option<String> {
    if !Path::new(".git").exists() {
        return None;
    }
    for name in ["HEAD", "index"] {
        let path = git(&["rev-parse", "--git-path", name])?;
        println!("cargo:rerun-if-changed={path}");
    }
    if let Some(branch) = git(&["symbolic-ref", "-q", "HEAD"]) {
        let path = git(&["rev-parse", "--git-path", &branch])?;
        println!("cargo:rerun-if-changed={path}");
    }
    let mut args = vec!["--no-optional-locks", "status", "--porcelain", "--"];
    args.extend(inputs);
    if !git(&args)?.is_empty() {
        return None;
    }
    git(&["rev-parse", "HEAD"])
}

fn main() {
    let inputs = [
        "build.rs",
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "scenarios/carbon.json",
        "research/projects/sector-neutral/plan.json",
        "scenarios/wdi-growth.json",
        "src",
    ];
    let mut files = Vec::new();
    for input in inputs {
        println!("cargo:rerun-if-changed={input}");
        let path = Path::new(input);
        if path.is_dir() {
            sources(path, &mut files);
        } else {
            files.push(path.to_path_buf());
        }
    }
    files.sort();
    let mut hash = Sha256::new();
    for name in files {
        let bytes = fs::read(&name).unwrap();
        hash.update(name.to_string_lossy().replace('\\', "/"));
        hash.update([0]);
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    }
    println!("cargo:rustc-env=SIMTICK_SOURCE={:x}", hash.finalize());
    println!(
        "cargo:rustc-env=SIMTICK_TARGET={}",
        env::var("TARGET").unwrap()
    );
    if let Some(rev) = revision(&inputs) {
        println!("cargo:rustc-env=SIMTICK_REVISION={rev}");
    }
}
