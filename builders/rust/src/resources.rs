//! The edges between units and resources that the `[[resource]]` entries find, in code and in
//! files.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

use crate::cache::Inputs;
use crate::facts::{resource_name, selected};
use crate::profile::{FoundIn, Resource};
use crate::units::{Code, Units};

/// A name that a resource entry reads at a place, with the unit that holds it.
pub struct Row<'a> {
    file: String,
    line: usize,
    unit: Option<usize>,
    resource: &'a Resource,
    name: String,
}

#[derive(Default)]
pub struct Settings<'a> {
    pub rows: Vec<Row<'a>>,
    /// Each file whose keys cannot be read, with the reason.
    pub unreadable: Vec<(String, String)>,
}

pub struct Resources {
    pub rows: Vec<Value>,
    /// The calls that an entry picks out and whose name cannot be read.
    pub unread: Vec<Value>,
}

/// The keys of the files that the entries with `files` match. It claims those files, so it comes
/// before anything that lists the units.
pub fn read_files<'a>(
    code: &Code,
    units: &mut Units,
    resources: &'a [Resource],
    inputs: &mut Inputs,
) -> Settings<'a> {
    let entries: Vec<(&str, &Resource)> = resources
        .iter()
        .filter_map(|resource| match &resource.found_in {
            FoundIn::Files(pattern) => Some((pattern.as_str(), resource)),
            FoundIn::Code { .. } => None,
        })
        .collect();
    let patterns = entries
        .iter()
        .map(|(pattern, _)| pattern.to_string())
        .collect();
    let root = &code.mounts.root;
    let mut settings = Settings::default();
    for file in inputs.add_matching(root, code.mounts, patterns) {
        let bytes = std::fs::read(root.join(&file));
        // A source file is already in the units that its code gives.
        if !file.ends_with(".rs") {
            let lines = bytes
                .as_ref()
                .map_or(0, |bytes| String::from_utf8_lossy(bytes).lines().count());
            code.claim_file(units, &file, lines.max(1));
        }
        let keys = bytes
            .map_err(|error| format!("it cannot be read: {error}"))
            .and_then(|bytes| json_keys(&bytes));
        let keys = match keys {
            Ok(keys) => keys,
            Err(reason) => {
                settings.unreadable.push((file, reason));
                continue;
            }
        };
        let unit = units.of_file(&file);
        for (pattern, resource) in &entries {
            if crate::paths::matches(pattern, &file).is_none() {
                continue;
            }
            // `:` joins the names of a key for an entry that states no separator.
            let separator = resource.separators.first().map_or(":", String::as_str);
            for (names, line) in &keys {
                settings.rows.push(Row {
                    file: file.clone(),
                    line: *line,
                    unit,
                    resource,
                    name: written(&names.join(separator), &resource.separators),
                });
            }
        }
    }
    settings
}

/// The rows of the entries with `select`, joined with those of the files.
pub fn read<'a>(
    code: &Code,
    units: &Units,
    resources: &'a [Resource],
    mut rows: Vec<Row<'a>>,
) -> Resources {
    let mut unread = BTreeSet::new();
    for (file, source) in &code.sources.files {
        if !code.mounts.in_area(file) {
            continue;
        }
        for resource in resources {
            let FoundIn::Code { select, name } = &resource.found_in else {
                continue;
            };
            for selection in select {
                for (at, site) in selected(code, file, source, selection) {
                    if !source.reads(at) {
                        continue;
                    }
                    let unit = units.holding(file, at);
                    match resource_name(code, file, source, &site, name) {
                        Some(found) => rows.push(Row {
                            file: file.clone(),
                            line: at.0,
                            unit,
                            resource,
                            name: written(&found, &resource.separators),
                        }),
                        None => {
                            if let Some(unit) = unit {
                                unread.insert((file.clone(), at.0, unit));
                            }
                        }
                    }
                }
            }
        }
    }
    // Two entries that find the same edge give one row.
    let rows: BTreeMap<_, Value> = rows
        .into_iter()
        .map(|row| {
            let columns = json!({
                "kind": row.resource.kind,
                "name": row.name,
                "edge": row.resource.edge,
            });
            let mut json = json!({ "file": row.file, "line": row.line, "columns": columns });
            if let Some(unit) = row.unit {
                json["unit"] = json!(units.all[unit].name);
            }
            let key = (
                row.file,
                row.line,
                row.resource.kind.as_str(),
                row.name,
                row.resource.edge.as_str(),
            );
            (key, json)
        })
        .collect();
    Resources {
        rows: rows.into_values().collect(),
        unread: unread
            .into_iter()
            .map(|(file, line, unit)| {
                json!({
                    "unit": units.all[unit].name,
                    "file": file,
                    "line": line,
                    "reason": "the name cannot be read",
                })
            })
            .collect(),
    }
}

/// The name with each separator written as the first one, so that two spellings are one name.
fn written(name: &str, separators: &[String]) -> String {
    let Some(first) = separators.first() else {
        return name.to_string();
    };
    let mut found = String::new();
    let mut rest = name;
    while let Some(character) = rest.chars().next() {
        let separator = separators
            .iter()
            .find(|separator| !separator.is_empty() && rest.starts_with(separator.as_str()));
        match separator {
            Some(separator) => {
                found.push_str(first);
                rest = &rest[separator.len()..];
            }
            None => {
                found.push(character);
                rest = &rest[character.len_utf8()..];
            }
        }
    }
    found
}

/// Each key that holds a value, not an object, with the names from the top of the file to it and
/// its line.
fn json_keys(bytes: &[u8]) -> Result<Vec<(Vec<String>, usize)>, String> {
    let text = bytes.strip_prefix("\u{feff}".as_bytes()).unwrap_or(bytes);
    serde_json::from_slice::<Value>(text).map_err(|error| format!("no JSON: {error}"))?;
    let mut json = Json {
        text,
        at: 0,
        line: 1,
        names: Vec::new(),
        keys: Vec::new(),
    };
    if json.next() == Some(b'{') {
        json.object();
    }
    Ok(json.keys)
}

/// A walk over a text that is known to be JSON, for the lines of its keys, which a parsed value
/// does not keep.
struct Json<'a> {
    text: &'a [u8],
    at: usize,
    line: usize,
    names: Vec<String>,
    keys: Vec<(Vec<String>, usize)>,
}

impl Json<'_> {
    /// The next byte that is no white space, which stays where it is.
    fn next(&mut self) -> Option<u8> {
        while let Some(byte) = self.text.get(self.at) {
            if !byte.is_ascii_whitespace() {
                return Some(*byte);
            }
            self.line += usize::from(*byte == b'\n');
            self.at += 1;
        }
        None
    }

    fn object(&mut self) {
        self.at += 1;
        while self.next() == Some(b'"') {
            let line = self.line;
            let from = self.at;
            self.string();
            let name = serde_json::from_slice(&self.text[from..self.at]).unwrap_or_default();
            self.names.push(name);
            self.next();
            self.at += 1;
            if self.next() == Some(b'{') {
                self.object();
            } else {
                self.keys.push((self.names.clone(), line));
                self.value();
            }
            self.names.pop();
            if self.next() == Some(b',') {
                self.at += 1;
            }
        }
        self.at += 1;
    }

    fn string(&mut self) {
        self.at += 1;
        while let Some(byte) = self.text.get(self.at) {
            self.at += if *byte == b'\\' { 2 } else { 1 };
            if *byte == b'"' {
                return;
            }
        }
    }

    /// Passes over a value, up to the comma or the brace that follows it.
    fn value(&mut self) {
        let mut depth = 0;
        while let Some(byte) = self.next() {
            match byte {
                b'"' => {
                    self.string();
                    continue;
                }
                b'[' | b'{' => depth += 1,
                b']' | b'}' | b',' if depth == 0 => return,
                b']' | b'}' => depth -= 1,
                _ => {}
            }
            self.at += 1;
        }
    }
}
