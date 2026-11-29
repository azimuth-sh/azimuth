//! The verb `discover`: the Cargo packages with tests under a folder, for `azimuth init`. In a
//! workspace each member package with tests is a suite of its own.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::error::{error, AdapterError};

// Folders that hold build output or other repositories' content, never a package of this one.
const SKIPPED_FOLDERS: [&str; 2] = ["target", "node_modules"];

pub fn report(folder: &str) -> Result<Value, AdapterError> {
    let root = std::env::current_dir()
        .map_err(|cause| error(format!("the current folder is unknown: {cause}")))?;
    let mut packages = Vec::new();
    packages_under(&root.join(folder), &mut packages);
    packages.sort();
    let projects: Vec<Value> = packages
        .iter()
        .map(|package| json!({ "path": relative(&root, package) }))
        .collect();
    Ok(json!({ "projects": projects }))
}

fn relative(root: &Path, folder: &Path) -> String {
    let parts: Vec<String> = folder
        .strip_prefix(root)
        .unwrap_or(folder)
        .components()
        .map(|part| part.as_os_str().to_string_lossy().to_string())
        .collect();
    if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    }
}

fn packages_under(folder: &Path, found: &mut Vec<PathBuf>) {
    if has_package_with_tests(folder) {
        found.push(folder.to_path_buf());
    }
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.')
            || SKIPPED_FOLDERS.contains(&name.as_str())
            || !entry.file_type().is_ok_and(|kind| kind.is_dir())
        {
            continue;
        }
        packages_under(&entry.path(), found);
    }
}

fn has_package_with_tests(folder: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(folder.join("Cargo.toml")) else {
        return false;
    };
    let Ok(manifest) = text.parse::<toml::Table>() else {
        return false;
    };
    manifest.contains_key("package")
        && (folder.join("tests").is_dir() || has_test_module(&folder.join("src")))
}

fn has_test_module(folder: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return false;
    };
    entries.filter_map(Result::ok).any(|entry| {
        let path = entry.path();
        if path.is_dir() {
            has_test_module(&path)
        } else {
            path.extension().is_some_and(|extension| extension == "rs")
                && std::fs::read_to_string(&path).is_ok_and(|text| text.contains("#[cfg(test)]"))
        }
    })
}
