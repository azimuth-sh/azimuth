//! The open changes and initiatives of the model repository, as far as lint reads them: the paths
//! the Sources part of a proposal names, the copies in `snapshots/`, and the rows of a map that
//! name a child initiative.

use std::collections::{BTreeMap, BTreeSet};

use crate::git::Entry;
use crate::source::Source;

pub const CHANGES_FOLDER: &str = "azimuth/changes";
pub const INITIATIVES_FOLDER: &str = "azimuth/initiatives";
/// The folder of finished changes, and of finished initiatives.
const FINISHED: &str = "finished";

pub struct NamedPath {
    /// As written, from the change folder.
    pub path: String,
    pub line: u64,
}

/// The name of the open change that holds a file. A finished change is not read again.
pub fn open_change_of(path: &str) -> Option<&str> {
    let (name, _) = path
        .strip_prefix(CHANGES_FOLDER)?
        .strip_prefix('/')?
        .split_once('/')?;
    (name != FINISHED).then_some(name)
}

pub fn open_changes(files: &BTreeMap<String, Entry>) -> BTreeSet<&str> {
    files
        .keys()
        .filter_map(|path| open_change_of(path))
        .collect()
}

/// The initiative folders, open and finished, whose map has a row for the change.
pub fn initiatives_listing<'f>(
    source: &dyn Source,
    files: &'f BTreeMap<String, Entry>,
    change: &str,
) -> Vec<&'f str> {
    files
        .keys()
        .filter_map(|path| {
            let folder = path.strip_suffix("/map.md")?;
            let name = folder.strip_prefix(INITIATIVES_FOLDER)?.strip_prefix('/')?;
            let is_initiative = match name.split_once('/') {
                Some((parent, name)) => parent == FINISHED && !name.contains('/'),
                None => true,
            };
            let map = source.read_text(path)?;
            (is_initiative && map.lines().any(|line| row_name(line) == Some(change)))
                .then_some(folder)
        })
        .collect()
}

/// For each open initiative whose map names a child initiative, the children with the line of the
/// first row that names each.
pub fn child_rows(
    source: &dyn Source,
    files: &BTreeMap<String, Entry>,
) -> BTreeMap<String, BTreeMap<String, u64>> {
    let mut parents = BTreeMap::new();
    for path in files.keys() {
        let Some(parent) = path
            .strip_prefix(INITIATIVES_FOLDER)
            .and_then(|rest| rest.strip_prefix('/')?.strip_suffix("/map.md"))
            .filter(|name| !name.contains('/'))
        else {
            continue;
        };
        let Some(map) = source.read_text(path) else {
            continue;
        };
        let mut children = BTreeMap::new();
        for (index, line) in map.lines().enumerate() {
            let child = row_name(line)
                .and_then(|name| name.strip_prefix("initiative "))
                .map(|name| name.trim().trim_matches('`'));
            // A name with a `/` would reach into a finished initiative.
            if let Some(child) = child.filter(|name| !name.is_empty() && !name.contains('/')) {
                children
                    .entry(child.to_string())
                    .or_insert(index as u64 + 1);
            }
        }
        if !children.is_empty() {
            parents.insert(parent.to_string(), children);
        }
    }
    parents
}

/// The first cell of a table row of a map.
fn row_name(line: &str) -> Option<&str> {
    let (first, _) = line.trim().strip_prefix('|')?.split_once('|')?;
    Some(first.trim().trim_matches('`'))
}

/// Every text in backticks that starts with `snapshots/` under the heading `Sources`. A route or an
/// address also holds a `/` and is no path.
pub fn named_paths(proposal: &str) -> Vec<NamedPath> {
    let mut paths = Vec::new();
    // The level of the `Sources` heading while the lines below it are read.
    let mut sources_level = None;
    let mut fenced = false;
    // Backticks pair within a paragraph, so a code span may wrap and a stray one stays local.
    let mut paragraph = String::new();
    let mut paragraph_line = 0;
    for (index, line) in proposal.lines().enumerate() {
        let text = line.trim_start();
        let fence = text.starts_with("```") || text.starts_with("~~~");
        let heading = if fenced || fence { None } else { heading(text) };
        if fence || fenced || heading.is_some() || text.is_empty() {
            read_spans(&paragraph, paragraph_line, &mut paths);
            paragraph.clear();
            fenced ^= fence;
            if let Some((level, title)) = heading {
                if sources_level.is_some_and(|sources| level <= sources) {
                    sources_level = None;
                }
                if title == "Sources" {
                    sources_level = Some(level);
                }
            }
        } else if sources_level.is_some() {
            if paragraph.is_empty() {
                paragraph_line = index as u64 + 1;
            }
            paragraph.push_str(line);
            paragraph.push('\n');
        }
    }
    read_spans(&paragraph, paragraph_line, &mut paths);
    paths
}

fn heading(text: &str) -> Option<(usize, &str)> {
    let level = text.chars().take_while(|c| *c == '#').count();
    let rest = &text[level..];
    (level > 0 && level <= 6 && rest.starts_with([' ', '\t'])).then(|| (level, rest.trim()))
}

fn read_spans(paragraph: &str, first_line: u64, paths: &mut Vec<NamedPath>) {
    let parts: Vec<&str> = paragraph.split('`').collect();
    let mut line = first_line;
    for (index, part) in parts.iter().enumerate() {
        // An odd part with no part after it follows a backtick that nothing closes.
        if index % 2 == 1 && index + 1 < parts.len() && part.starts_with("snapshots/") {
            paths.push(NamedPath {
                path: part.to_string(),
                line,
            });
        }
        line += part.matches('\n').count() as u64;
    }
}
