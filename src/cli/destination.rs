//! Check a destination before any write can nest a new project in an older run.
use super::{io::disk, query};
use simtick::{Error, Result};
use std::path::{Path, PathBuf};

fn invalid(path: &Path) -> Error {
    Error::new(
        "project_destination",
        path.display().to_string(),
        "The destination must be a project directory outside saved runs",
        "Use a project directory with regular runs and failures directories",
    )
}

// Resolve existing ancestors (including aliases and ..) before writing any
// missing component. Relative --to paths are relative to the caller's cwd.
pub(super) fn resolve(destination: &Path) -> Result<PathBuf> {
    if destination.as_os_str().is_empty() {
        return Err(invalid(destination));
    }
    let absolute = std::path::absolute(destination).map_err(|e| disk(destination, e))?;
    let mut ancestor = absolute.as_path();
    while !ancestor.try_exists().map_err(|e| disk(ancestor, e))? {
        if ancestor.file_name().is_none() {
            return Err(invalid(destination));
        }
        ancestor = ancestor.parent().ok_or_else(|| invalid(destination))?;
    }
    let mut root = ancestor.canonicalize().map_err(|e| disk(ancestor, e))?;
    if ancestor != absolute {
        root.push(absolute.strip_prefix(ancestor).unwrap());
    }
    // A prior archive response contains both a project and a run path.
    // Using the latter as the next destination would alter that saved run.
    let inside_run = root.ancestors().any(|p| {
        let named_run = p.parent().is_some_and(|parent| parent.ends_with("runs"))
            && p.file_name()
                .and_then(|s| s.to_str())
                .is_some_and(query::valid);
        // Canonicalizing a linked runs directory can erase the runs/ID prefix.
        named_run || (p.join("manifest.json").is_file() && p.join("plan.json").is_file())
    });
    if inside_run || root.to_str().is_none() {
        return Err(invalid(destination));
    }
    for folder in ["runs", "failures"] {
        let path = root.join(folder);
        match path.symlink_metadata() {
            Ok(meta) if !meta.is_dir() => return Err(invalid(&path)),
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(disk(&path, e)),
            _ => {}
        }
    }
    Ok(root)
}
