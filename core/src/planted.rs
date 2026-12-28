//! Planted cases: files that break a rule on purpose. Structure lint writes them into the tree for
//! one run of the graph builders, and the tree ends as it started.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use crate::structure::{from_root, leaves_repository};

const PATH_MARK: &str = "azimuth-planted path=";

/// One file of a `planted` folder.
pub struct Case {
    /// The file of the folder, from the root of the repository.
    pub source: String,
    /// Where its first line says to write it, and `None` when the line names no path.
    pub path: Option<String>,
    pub text: Vec<u8>,
}

/// The cases of a folder in the order of their names. An absent folder holds none.
pub fn cases(root: &Path, folder: &str) -> Result<Vec<Case>, String> {
    let mut sources = Vec::new();
    collect(root, folder, &mut sources)?;
    sources.sort();
    sources
        .into_iter()
        .map(|source| {
            let text = fs::read(root.join(&source))
                .map_err(|error| format!("read the planted case {source}: {error}"))?;
            let path = named_path(&text);
            Ok(Case { source, path, text })
        })
        .collect()
}

fn collect(root: &Path, folder: &str, files: &mut Vec<String>) -> Result<(), String> {
    let fault = |error: std::io::Error| format!("read the planted cases in {folder}: {error}");
    let entries = match fs::read_dir(root.join(folder)) {
        Ok(entries) => entries,
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            return Ok(())
        }
        Err(error) => return Err(fault(error)),
    };
    for entry in entries {
        let entry = entry.map_err(fault)?;
        let path = format!("{folder}/{}", entry.file_name().to_string_lossy());
        if entry.file_type().map_err(fault)?.is_dir() {
            collect(root, &path, files)?;
        } else {
            files.push(path);
        }
    }
    Ok(())
}

fn named_path(text: &[u8]) -> Option<String> {
    let first = text.split(|byte| *byte == b'\n').next()?;
    let first = std::str::from_utf8(first).ok()?;
    let (_, after) = first.split_once(PATH_MARK)?;
    after.split_whitespace().next().map(str::to_string)
}

pub enum Refusal {
    LeavesRepository,
    HoldsFile,
}

/// The planted files and the folders made for them. Dropping it removes them.
pub struct Planted {
    root: PathBuf,
    files: Vec<PathBuf>,
    /// Each after the folder that holds it.
    folders: Vec<PathBuf>,
}

impl Planted {
    pub fn new(root: &Path) -> Result<Planted, String> {
        let root = root
            .canonicalize()
            .map_err(|error| format!("read {}: {error}", root.display()))?;
        Ok(Planted {
            root,
            files: Vec::new(),
            folders: Vec::new(),
        })
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// Writes one case where nothing stands. A link on the way must not lead out of the repository.
    pub fn write(&mut self, path: &str, text: &[u8]) -> Result<Result<(), Refusal>, String> {
        if leaves_repository(path) {
            return Ok(Err(Refusal::LeavesRepository));
        }
        let fault = |error: std::io::Error| format!("write the planted case at {path}: {error}");
        let path_from_root = from_root(path);
        let mut parts: Vec<&str> = path_from_root.split('/').collect();
        let name = parts.pop().unwrap_or_default();
        let mut folder = self.root.clone();
        for part in parts {
            folder.push(part);
            match fs::create_dir(&folder) {
                Ok(()) => self.folders.push(folder.clone()),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                    match folder.canonicalize() {
                        Ok(real) if !real.starts_with(&self.root) => {
                            return Ok(Err(Refusal::LeavesRepository))
                        }
                        Ok(real) if real.is_dir() => {}
                        _ => return Ok(Err(Refusal::HoldsFile)),
                    }
                }
                Err(error) => return Err(fault(error)),
            }
        }
        let file = folder.join(name);
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&file)
        {
            Ok(mut open) => {
                self.files.push(file);
                open.write_all(text).map_err(fault)?;
                Ok(Ok(()))
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(Err(Refusal::HoldsFile)),
            Err(error) => Err(fault(error)),
        }
    }

    /// Also called before a stopped command exits, which drops nothing.
    pub fn remove(&self) {
        for file in &self.files {
            if let Err(error) = fs::remove_file(file) {
                if error.kind() != ErrorKind::NotFound {
                    eprintln!(
                        "azimuth: remove the planted file {}: {error}",
                        file.display()
                    );
                }
            }
        }
        // A folder that something else has put a file into meanwhile stays.
        for folder in self.folders.iter().rev() {
            let _ = fs::remove_dir(folder);
        }
    }
}

impl Drop for Planted {
    fn drop(&mut self) {
        self.remove();
    }
}
