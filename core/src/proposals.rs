//! The open changes and initiatives of the model repository, as far as lint reads them: the paths
//! the Sources part of a proposal names, the copies in `sources/`, and the rows of a map that
//! name a change or a child initiative.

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

/// A row of a map that lists a change.
pub struct ListingRow<'f> {
    /// The initiative folder, from the root of the repository.
    pub folder: &'f str,
    pub takes_from: String,
    pub after: String,
}

/// The rows that list the change, in the maps of the initiatives, open and finished.
pub fn rows_listing<'f>(
    source: &dyn Source,
    files: &'f BTreeMap<String, Entry>,
    change: &str,
) -> Vec<ListingRow<'f>> {
    let mut rows = Vec::new();
    for path in files.keys() {
        let Some(folder) = path.strip_suffix("/map.md") else {
            continue;
        };
        let Some(name) = initiative_name(folder) else {
            continue;
        };
        let is_initiative = match name.split_once('/') {
            Some((parent, name)) => parent == FINISHED && !name.contains('/'),
            None => true,
        };
        let Some(map) = is_initiative.then(|| source.read_text(path)).flatten() else {
            continue;
        };
        for line in map.lines().filter(|line| row_name(line) == Some(change)) {
            let mut cells = line.trim().split('|').skip(2).map(str::trim);
            rows.push(ListingRow {
                folder,
                takes_from: cells.next().unwrap_or_default().to_string(),
                after: cells.next().unwrap_or_default().to_string(),
            });
        }
    }
    rows
}

/// The initiative folders, open and finished, whose map has a row for the change.
pub fn initiatives_listing<'f>(
    source: &dyn Source,
    files: &'f BTreeMap<String, Entry>,
    change: &str,
) -> Vec<&'f str> {
    let mut folders: Vec<&str> = rows_listing(source, files, change)
        .into_iter()
        .map(|row| row.folder)
        .collect();
    folders.dedup();
    folders
}

/// The name of an initiative folder as it stands under the initiatives folder.
pub fn initiative_name(folder: &str) -> Option<&str> {
    folder.strip_prefix(INITIATIVES_FOLDER)?.strip_prefix('/')
}

/// The name and the text of the map of each open initiative.
fn open_maps<'a>(
    source: &'a dyn Source,
    files: &'a BTreeMap<String, Entry>,
) -> impl Iterator<Item = (&'a str, String)> {
    files.keys().filter_map(|path| {
        let name = initiative_name(path.strip_suffix("/map.md")?)?;
        if name.contains('/') || name == FINISHED {
            return None;
        }
        Some((name, source.read_text(path)?))
    })
}

/// For each change that rows in the maps of open initiatives list, those initiatives with the
/// line of the first row in each.
pub fn open_change_rows(
    source: &dyn Source,
    files: &BTreeMap<String, Entry>,
) -> BTreeMap<String, BTreeMap<String, u64>> {
    let mut changes: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
    for (initiative, map) in open_maps(source, files) {
        // Every map has the same header row, so only the rows below a separator list anything.
        let mut below_separator = false;
        for (index, line) in map.lines().enumerate() {
            let Some(name) = row_name(line) else {
                below_separator = false;
                continue;
            };
            if !name.is_empty() && name.chars().all(|c| c == '-' || c == ':') {
                below_separator = true;
                continue;
            }
            // A change name is one word, which a row `initiative <name>` is not.
            if below_separator && !name.is_empty() && !name.contains(char::is_whitespace) {
                changes
                    .entry(name.to_string())
                    .or_default()
                    .entry(initiative.to_string())
                    .or_insert(index as u64 + 1);
            }
        }
    }
    changes
}

/// For each open initiative whose map names a child initiative, the children with the line of the
/// first row that names each.
pub fn child_rows(
    source: &dyn Source,
    files: &BTreeMap<String, Entry>,
) -> BTreeMap<String, BTreeMap<String, u64>> {
    let mut parents = BTreeMap::new();
    for (parent, map) in open_maps(source, files) {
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

/// Every text in backticks that starts with `sources/` under the heading `Sources`. A route or an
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
        if index % 2 == 1 && index + 1 < parts.len() && part.starts_with("sources/") {
            paths.push(NamedPath {
                path: part.to_string(),
                line,
            });
        }
        line += part.matches('\n').count() as u64;
    }
}
