//! The document of the last pass, kept with the digest of each input it was read from.
//! rust-analyzer keeps nothing between runs, so any changed input takes a full pass.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::cargo::{relative, Mounts};
use crate::paths;
use crate::{Options, VERSION};

const DOCUMENT: &str = "document.json";
const INPUTS: &str = "inputs.json";

#[derive(Default)]
pub struct Inputs {
    /// The folders whose Rust files and manifests are inputs, from the root of the repository.
    folders: Vec<String>,
    /// The patterns of the files of the area that are inputs, whatever their names.
    patterns: Vec<String>,
    /// Each file with its digest, or none where no file stands, so that adding one counts too.
    files: BTreeMap<String, Option<String>>,
}

impl Inputs {
    /// Call before the file is read: the first digest stays, so an edit made during the pass
    /// differs from it on the next run.
    pub fn add(&mut self, root: &Path, file: &str) {
        self.files
            .entry(file.to_string())
            .or_insert_with(|| digest(&root.join(file)));
    }

    /// Every file that could enter the build is an input, because cargo finds a new target or a
    /// module's file with no edit of a file that was read before.
    pub fn add_folders(&mut self, root: &Path, folders: Vec<String>) {
        for folder in &folders {
            for file in sources_below(root, folder) {
                self.add(root, &file);
            }
        }
        self.folders = folders;
    }

    /// Returns the files of the area that the patterns match, which are inputs from now on.
    pub fn add_matching(
        &mut self,
        root: &Path,
        mounts: &Mounts,
        patterns: Vec<String>,
    ) -> Vec<String> {
        let files = matching(root, mounts, &patterns);
        for file in &files {
            self.add(root, file);
        }
        self.patterns = patterns;
        files
    }
}

fn digest(file: &Path) -> Option<String> {
    let bytes = std::fs::read(file).ok()?;
    Some(format!("{:x}", Sha256::digest(bytes)))
}

/// The Rust files, manifests and lock files below a folder of the repository.
fn sources_below(root: &Path, folder: &str) -> Vec<String> {
    listing(root, folder, |file| {
        let name = file.rsplit('/').next().unwrap_or(file);
        name.ends_with(".rs") || name == "Cargo.toml" || name == "Cargo.lock"
    })
}

fn matching(root: &Path, mounts: &Mounts, patterns: &[String]) -> Vec<String> {
    if patterns.is_empty() {
        return Vec::new();
    }
    let mut files = listing(root, "", |file| {
        mounts.in_area(file)
            && patterns
                .iter()
                .any(|pattern| paths::matches(pattern, file).is_some())
    });
    files.sort();
    files
}

/// The files below a folder of the repository that are kept, from the root of the repository.
fn listing(root: &Path, folder: &str, keep: impl Fn(&str) -> bool) -> Vec<String> {
    let mut found = Vec::new();
    let mut folders = vec![root.join(folder)];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                // Cargo marks its target folder with this file, under any name of the folder.
                let skipped = name.starts_with('.')
                    || name == "node_modules"
                    || path.join("CACHEDIR.TAG").is_file();
                if !skipped {
                    folders.push(path);
                }
            } else if path.is_file() {
                found.extend(relative(root, &path).filter(|file| keep(file)));
            }
        }
    }
    found
}

/// What the stored document depends on besides files.
fn key(options: &Options) -> [(&'static str, Value); 3] {
    [
        ("version", json!(VERSION)),
        ("area", json!(options.area)),
        ("profiles", json!(options.profiles)),
    ]
}

/// The stored document, or why a full pass is needed.
pub fn stored(options: &Options) -> Result<Value, String> {
    let cache = options.cache.as_ref().ok_or("no cache folder")?;
    let inputs = read_json(&cache.join(INPUTS))?;
    for (name, value) in key(options) {
        if inputs[name] != value {
            return Err(format!("the builder's {name} changed"));
        }
    }
    let unreadable = || format!("`{INPUTS}` cannot be read");
    let files = inputs["files"].as_object().ok_or_else(unreadable)?;
    for folder in inputs["folders"].as_array().ok_or_else(unreadable)? {
        let folder = folder.as_str().ok_or_else(unreadable)?;
        if let Some(added) = sources_below(&options.root, folder)
            .into_iter()
            .find(|file| !files.contains_key(file))
        {
            return Err(format!("`{added}` was added"));
        }
    }
    let patterns: Vec<String> =
        serde_json::from_value(inputs["patterns"].clone()).map_err(|_| unreadable())?;
    if !patterns.is_empty() {
        let mounts = Mounts::read(options)?;
        if let Some(added) = matching(&options.root, &mounts, &patterns)
            .into_iter()
            .find(|file| !files.contains_key(file))
        {
            return Err(format!("`{added}` was added"));
        }
    }
    if let Some((file, _)) = files
        .iter()
        .find(|(file, known)| known.as_str() != digest(&options.root.join(file)).as_deref())
    {
        return Err(format!("`{file}` changed"));
    }
    let document = read_json(&cache.join(DOCUMENT))?;
    if document["format"] != "graph-1" {
        return Err(format!("`{DOCUMENT}` holds no graph-1 document"));
    }
    Ok(document)
}

fn read_json(file: &Path) -> Result<Value, String> {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let text = std::fs::read_to_string(file).map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => format!("no `{name}` is stored"),
        _ => format!("`{name}` cannot be read: {error}"),
    })?;
    serde_json::from_str(&text).map_err(|error| format!("`{name}` cannot be read: {error}"))
}

pub fn store(options: &Options, inputs: &Inputs, document: &Value) -> Result<(), String> {
    let Some(cache) = &options.cache else {
        return Ok(());
    };
    let failed = |error: std::io::Error| {
        format!("the cache `{}` cannot be written: {error}", cache.display())
    };
    let mut stored = json!({
        "folders": inputs.folders,
        "patterns": inputs.patterns,
        "files": inputs.files,
    });
    for (name, value) in key(options) {
        stored[name] = value;
    }
    std::fs::create_dir_all(cache).map_err(failed)?;
    // The inputs are what makes a document count, so they are gone while it is being written.
    match std::fs::remove_file(cache.join(INPUTS)) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(failed(error)),
        _ => {}
    }
    std::fs::write(cache.join(DOCUMENT), format!("{document:#}\n")).map_err(failed)?;
    std::fs::write(cache.join(INPUTS), format!("{stored:#}\n")).map_err(failed)
}
