//! `.azimuth/checkouts.toml`: the folders of the local checkouts of the other repositories of
//! the project. It is untracked, because the folders differ on every machine, and the CLI never
//! guesses one.

use std::path::{Path, PathBuf};

use toml::Table;

use crate::reading::ReadingError;

pub const CHECKOUTS_FILE: &str = ".azimuth/checkouts.toml";

const KIND: &str = "checkouts file";

#[derive(Debug)]
pub struct Entry {
    pub repository: String,
    /// The folder as the file writes it, which is what a line for the repository shows.
    pub written: String,
}

impl Entry {
    /// An absolute folder as it is; a relative one is counted from the worktree's root.
    pub fn folder(&self, worktree_root: &Path) -> PathBuf {
        worktree_root.join(&self.written)
    }
}

pub fn read(worktree_root: &Path) -> Result<Vec<Entry>, Vec<ReadingError>> {
    let Ok(text) = std::fs::read_to_string(worktree_root.join(CHECKOUTS_FILE)) else {
        return Ok(Vec::new());
    };
    let error = |line: u64, message: String| vec![ReadingError::new(KIND, CHECKOUTS_FILE, line, message)];
    let table = match text.parse::<Table>() {
        Ok(table) => table,
        Err(failure) => {
            let line = failure.span().map(|span| text[..span.start.min(text.len())].matches('\n').count() as u64 + 1).unwrap_or(1);
            return Err(error(line, format!("{CHECKOUTS_FILE} is not valid TOML: {}", failure.message())));
        }
    };
    let mut entries = Vec::new();
    let mut errors = Vec::new();
    for (name, value) in &table {
        let line = text.lines().position(|line| line.trim_start().starts_with(name.as_str())).map_or(1, |index| index as u64 + 1);
        match value.as_str() {
            Some(folder) if !folder.is_empty() => entries.push(Entry { repository: name.clone(), written: folder.to_string() }),
            _ => errors.extend(error(
                line,
                format!("the entry `{name}` of {CHECKOUTS_FILE} must be the folder of a checkout of `{name}`, written as text that is not empty"),
            )),
        }
    }
    if errors.is_empty() {
        Ok(entries)
    } else {
        Err(errors)
    }
}
