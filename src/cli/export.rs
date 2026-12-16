//! Copy a completed run to another local project. Only a manifest marks completion.
use super::{
    archive,
    io::{disk, hash},
    query, review,
};
use serde_json::{Value, json};
use simtick::{Error, Result};
use std::{
    collections::BTreeMap,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

fn invalid(path: &Path) -> Error {
    Error::new(
        "archive_layout",
        path.display().to_string(),
        "Unexpected file, directory or link in run",
        "Use a completed run with regular evidence files and JSON answers only",
    )
}

fn directory(path: &Path) -> Result<()> {
    if !path.symlink_metadata().map_err(|e| disk(path, e))?.is_dir() {
        return Err(invalid(path));
    }
    Ok(())
}

fn entries(dir: &Path) -> Result<Vec<fs::DirEntry>> {
    fs::read_dir(dir)
        .and_then(|items| items.collect())
        .map_err(|e| disk(dir, e))
}

// Inspect file types before any verifier opens evidence. The only subdirectories
// in the run format are seed numbers and the optional answer history.
fn snapshot(dir: &Path, id: &str) -> Result<BTreeMap<PathBuf, String>> {
    let mut files = vec![];
    for item in entries(dir)? {
        let name = PathBuf::from(item.file_name());
        let kind = item.file_type().map_err(|e| disk(&item.path(), e))?;
        if kind.is_file() {
            files.push(name);
        } else if kind.is_dir()
            && (name == Path::new("answers")
                || name
                    .to_str()
                    .is_some_and(|s| s.bytes().all(|b| b.is_ascii_digit())))
        {
            let children = entries(&item.path())?;
            if children.is_empty() && name != Path::new("answers") {
                return Err(invalid(&item.path()));
            }
            for child in children {
                if !child
                    .file_type()
                    .map_err(|e| disk(&child.path(), e))?
                    .is_file()
                {
                    return Err(invalid(&child.path()));
                }
                files.push(name.join(child.file_name()));
            }
        } else {
            return Err(invalid(&item.path()));
        }
    }
    let (_, manifest) = archive::verify(dir, id)?;
    review::report(dir, id, false)?;
    let mut sums: BTreeMap<PathBuf, _> = manifest
        .sha256
        .into_iter()
        .map(|(name, sum)| (PathBuf::from(name), sum))
        .collect();
    for name in files {
        if sums.contains_key(&name) {
            continue;
        }
        let path = dir.join(&name);
        if name != Path::new("manifest.json")
            && !(name.starts_with("answers") && name.extension().is_some_and(|ext| ext == "json"))
        {
            return Err(invalid(&path));
        }
        sums.insert(name, hash(&fs::read(&path).map_err(|e| disk(&path, e))?));
    }
    Ok(sums)
}

fn bad_destination(path: &Path) -> Error {
    Error::new(
        "archive_destination",
        path.display().to_string(),
        "Archive needs a separate local project",
        "Use --to DIR outside the source project with a real runs directory",
    )
}

fn default_destination(project: &Path) -> Result<PathBuf> {
    let parent = project.parent().ok_or_else(|| bad_destination(project))?;
    // Nested search runs also belong to the enclosing .simtick project.
    if let Some(outer) = project.ancestors().find(|p| p.ends_with(".simtick")) {
        return Ok(outer
            .parent()
            .and_then(Path::parent)
            .ok_or_else(|| bad_destination(project))?
            .join("simtick-archives"));
    }
    let mut name = project.file_name().unwrap().to_owned();
    name.push("-archives");
    Ok(parent.join(name))
}

// Resolve existing ancestors (including aliases and ..) before writing any
// missing component. Relative --to paths are relative to the caller's cwd.
fn prepare(project: &Path, destination: &Path) -> Result<PathBuf> {
    if destination.as_os_str().is_empty() {
        return Err(bad_destination(destination));
    }
    let absolute = std::path::absolute(destination).map_err(|e| disk(destination, e))?;
    let mut ancestor = absolute.as_path();
    while !ancestor.try_exists().map_err(|e| disk(ancestor, e))? {
        if ancestor.file_name().is_none() {
            return Err(bad_destination(destination));
        }
        ancestor = ancestor
            .parent()
            .ok_or_else(|| bad_destination(destination))?;
    }
    let mut root = ancestor.canonicalize().map_err(|e| disk(ancestor, e))?;
    if ancestor != absolute {
        root.push(absolute.strip_prefix(ancestor).unwrap());
    }
    let runs = root.join("runs");
    // A prior archive response contains both a project and a run path.
    // Using the latter as the next destination would alter that saved run.
    let inside_run = root.ancestors().any(|p| {
        p.parent().is_some_and(|parent| parent.ends_with("runs"))
            && p.file_name()
                .and_then(|s| s.to_str())
                .is_some_and(query::valid)
    });
    if inside_run
        || root.to_str().is_none()
        || root.starts_with(project)
        || runs.starts_with(project)
    {
        return Err(bad_destination(destination));
    }
    fs::create_dir_all(&runs).map_err(|e| disk(&runs, e))?;
    directory(&runs)?;
    if runs
        .canonicalize()
        .map_err(|e| disk(&runs, e))?
        .starts_with(project)
    {
        return Err(bad_destination(destination));
    }
    Ok(root)
}

pub(super) fn archive_run(project: &Path, id: &str, destination: Option<&Path>) -> Result<Value> {
    let runs = project.join("runs");
    let source = runs.join(id);
    if !query::valid(id)
        || !runs.symlink_metadata().is_ok_and(|m| m.is_dir())
        || !source.symlink_metadata().is_ok_and(|m| m.is_dir())
        || !source
            .join("manifest.json")
            .symlink_metadata()
            .is_ok_and(|m| m.is_file())
    {
        return Err(Error::new(
            "unknown_run",
            "run",
            id,
            "Choose a completed run with real directories and a regular manifest",
        ));
    }
    let sums = snapshot(&source, id)?;
    let project = project.canonicalize().map_err(|e| disk(project, e))?;
    let requested = match destination {
        Some(path) => path.to_owned(),
        None => default_destination(&project)?,
    };
    let root = prepare(&project, &requested)?;
    let target = root.join("runs").join(id);
    // Reserve even against a simultaneous archive. Never clean up a directory
    // we did not create. A crash before the final rename leaves no visible run.
    fs::create_dir(&target).map_err(|e| {
        if e.kind() == ErrorKind::AlreadyExists {
            Error::new(
                "archive_exists",
                target.display().to_string(),
                "Destination run already exists",
                "Choose another --to DIR or verify the existing copy",
            )
        } else {
            disk(&target, e)
        }
    })?;
    let copy = || -> Result<()> {
        let stage = target.join(".pending");
        fs::create_dir(&stage).map_err(|e| disk(&stage, e))?;
        for name in sums.keys() {
            let path = stage.join(name);
            fs::create_dir_all(path.parent().unwrap()).map_err(|e| disk(&path, e))?;
            fs::copy(source.join(name), &path).map_err(|e| disk(&path, e))?;
        }
        if snapshot(&stage, id)? != sums || snapshot(&source, id)? != sums {
            return Err(Error::new(
                "archive_changed",
                id,
                "Run changed during copy",
                "Wait for pending answers to finish and retry",
            ));
        }
        for item in entries(&stage)? {
            if item.file_name() != "manifest.json" {
                fs::rename(item.path(), target.join(item.file_name()))
                    .map_err(|e| disk(&item.path(), e))?;
            }
        }
        let marker = target.join(".manifest");
        fs::rename(stage.join("manifest.json"), &marker).map_err(|e| disk(&marker, e))?;
        fs::remove_dir(&stage).map_err(|e| disk(&stage, e))?;
        fs::rename(&marker, target.join("manifest.json")).map_err(|e| disk(&marker, e))
    };
    if let Err(mut error) = copy() {
        if let Err(e) = fs::remove_dir_all(&target) {
            error.hint.push_str(&format!(
                ". Check incomplete archive {} ({e})",
                target.display()
            ));
        }
        return Err(error);
    }
    Ok(
        json!({"archived":true,"verified":true,"run_id":id,"project":root,"path":target,
        "copied_files":sums.len(),"answers":sums.keys().filter(|p| p.starts_with("answers")).count(),
        "next_argv":[["simtick","--project",root,"verify","--run",id],
                     ["simtick","--project",root,"review","--run",id]]}),
    )
}
