//! The term registry, `docs/terms.toml`, and the vocabulary tables of the design that are
//! generated from it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::ops::Range;
use std::path::Path;

/// Set to `1`, it makes the comparing test write the tables instead.
pub const WRITE_VARIABLE: &str = "AZIMUTH_WRITE_TERMS";

const VOCABULARIES_HEADING: &str = "Three vocabularies";
const VOCABULARY_COLUMNS: [&str; 3] = ["Vocabulary", "Words", "Who defines it"];

#[derive(Debug, Clone)]
pub struct Registry {
    pub vocabularies: Vec<Vocabulary>,
    pub tables: Vec<Table>,
    pub terms: Vec<Term>,
}

#[derive(Debug, Clone)]
pub struct Vocabulary {
    pub name: String,
    pub words: String,
    pub defined_by: String,
}

#[derive(Debug, Clone)]
pub struct Table {
    pub heading: String,
    pub columns: Vec<String>,
    /// The key of a term that fills each column.
    pub keys: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Term {
    /// The heading of its table.
    pub table: String,
    pub word: String,
    pub meaning: String,
    pub vocabulary: Option<String>,
    pub example: Option<String>,
    /// The cells of the other columns of its table, by key.
    pub other_cells: BTreeMap<String, String>,
}

impl Term {
    fn cell(&self, key: &str) -> Option<&str> {
        match key {
            "word" => Some(&self.word),
            "meaning" => Some(&self.meaning),
            "example" => self.example.as_deref(),
            _ => self.other_cells.get(key).map(String::as_str),
        }
    }
}

/// Refuses a registry from which a cell or a whole entry would be lost without a word.
pub fn parse(toml_text: &str) -> Result<Registry, String> {
    let document = toml_text
        .parse::<toml::Table>()
        .map_err(|problem| problem.to_string())?;

    let vocabularies = entries(&document, "vocabulary")?
        .into_iter()
        .map(|entry| {
            Ok(Vocabulary {
                name: text(entry, "vocabulary", "name")?,
                words: text(entry, "vocabulary", "words")?,
                defined_by: text(entry, "vocabulary", "defined_by")?,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;

    let tables = entries(&document, "table")?
        .into_iter()
        .map(|entry| {
            let table = Table {
                heading: text(entry, "table", "heading")?,
                columns: texts(entry, "table", "columns")?,
                keys: texts(entry, "table", "keys")?,
            };
            if table.columns.len() != table.keys.len() {
                return Err(format!(
                    "table {:?} has {} columns and {} keys",
                    table.heading,
                    table.columns.len(),
                    table.keys.len()
                ));
            }
            Ok(table)
        })
        .collect::<Result<Vec<_>, String>>()?;

    let terms = entries(&document, "term")?
        .into_iter()
        .map(|entry| term(entry, &tables))
        .collect::<Result<Vec<_>, String>>()?;

    Ok(Registry {
        vocabularies,
        tables,
        terms,
    })
}

fn term(entry: &toml::Table, tables: &[Table]) -> Result<Term, String> {
    let word = text(entry, "term", "word")?;
    let heading = text(entry, "term", "table")?;
    let table = tables
        .iter()
        .find(|table| table.heading == heading)
        .ok_or_else(|| format!("term {word:?} names the undeclared table {heading:?}"))?;

    let mut cells = BTreeMap::new();
    for key in entry.keys() {
        if key == "table" || key == "vocabulary" {
            continue;
        }
        if !table.keys.contains(key) {
            return Err(format!(
                "term {word:?} has the key {key:?}, which no column of table {heading:?} takes"
            ));
        }
        cells.insert(key.clone(), text(entry, "term", key)?);
    }
    if let Some(key) = table.keys.iter().find(|key| !cells.contains_key(*key)) {
        return Err(format!("term {word:?} of table {heading:?} has no {key:?}"));
    }

    cells.remove("word");
    let meaning = cells
        .remove("meaning")
        .ok_or_else(|| format!("term {word:?} has no \"meaning\""))?;
    let vocabulary = match entry.contains_key("vocabulary") {
        true => Some(text(entry, "term", "vocabulary")?),
        false => None,
    };

    Ok(Term {
        table: heading,
        word,
        meaning,
        vocabulary,
        example: cells.remove("example"),
        other_cells: cells,
    })
}

fn entries<'a>(document: &'a toml::Table, name: &str) -> Result<Vec<&'a toml::Table>, String> {
    let Some(value) = document.get(name) else {
        return Ok(Vec::new());
    };
    value
        .as_array()
        .and_then(|items| items.iter().map(toml::Value::as_table).collect())
        .ok_or_else(|| format!("`{name}` is not an array of tables"))
}

fn text(entry: &toml::Table, kind: &str, key: &str) -> Result<String, String> {
    entry
        .get(key)
        .and_then(toml::Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| format!("a `{kind}` entry has no text {key:?}: {entry}"))
}

fn texts(entry: &toml::Table, kind: &str, key: &str) -> Result<Vec<String>, String> {
    entry
        .get(key)
        .and_then(toml::Value::as_array)
        .and_then(|items| {
            items
                .iter()
                .map(|item| item.as_str().map(str::to_string))
                .collect()
        })
        .ok_or_else(|| format!("a `{kind}` entry has no list of texts {key:?}: {entry}"))
}

/// One message for each way the vocabulary tables of the design differ from the registry.
pub fn differences(design: &str, registry: &Registry) -> Vec<String> {
    let lines: Vec<&str> = design.split('\n').collect();
    let (matched, mut found) = match_tables(&lines, registry);
    for table in matched {
        found.extend(table.differences(&lines[table.lines.clone()]));
    }
    found
}

/// The design with its vocabulary tables written from the registry. Fails, rather than erase or
/// drop rows, when the two do not have the same tables.
pub fn write_tables(design: &str, registry: &Registry) -> Result<String, String> {
    let mut lines: Vec<&str> = design.split('\n').collect();
    let (matched, unmatched) = match_tables(&lines, registry);
    if !unmatched.is_empty() {
        return Err(unmatched.join("\n"));
    }
    let rendered: Vec<(Range<usize>, Vec<String>)> = matched
        .iter()
        .map(|table| (table.lines.clone(), table.render()))
        .collect();
    // From the last table up, so that the line numbers of the tables before it stay true.
    for (range, table) in rendered.iter().rev() {
        lines.splice(range.clone(), table.iter().map(String::as_str));
    }
    Ok(lines.join("\n"))
}

/// Writes the tables of the design when `variable` is `1`, and otherwise fails on a difference.
pub fn compare_or_write(
    design: &Path,
    registry: &Path,
    variable: Option<&str>,
) -> Result<(), String> {
    let read = |path: &Path| {
        fs::read_to_string(path).map_err(|problem| format!("{}: {problem}", path.display()))
    };
    let design_text = read(design)?;
    let registry = parse(&read(registry)?)?;

    if variable == Some("1") {
        let written = write_tables(&design_text, &registry)?;
        return fs::write(design, written)
            .map_err(|problem| format!("{}: {problem}", design.display()));
    }

    let found = differences(&design_text, &registry);
    if found.is_empty() {
        return Ok(());
    }
    Err(format!(
        "the vocabulary tables of {} differ from the term registry:\n{}\nRun this test with {WRITE_VARIABLE}=1 to write the tables from the registry.",
        design.display(),
        found.join("\n")
    ))
}

/// A vocabulary table of the design, with what the registry says it holds.
struct MatchedTable {
    heading: String,
    /// The lines of the design that the table takes, from its header to its last row.
    lines: Range<usize>,
    columns: Vec<String>,
    /// The first cell of a row is its word.
    rows: Vec<Vec<String>>,
}

impl MatchedTable {
    fn render(&self) -> Vec<String> {
        let separator = vec!["---".to_string(); self.columns.len()];
        [&self.columns, &separator]
            .into_iter()
            .chain(&self.rows)
            .map(|cells| format!("| {} |", cells.join(" | ")))
            .collect()
    }

    fn differences(&self, design: &[&str]) -> Vec<String> {
        let rendered = self.render();
        if design == rendered {
            return Vec::new();
        }
        let heading = &self.heading;
        let mut found = Vec::new();
        if design.iter().take(2).ne(rendered.iter().take(2)) {
            found.push(format!("{heading}: the header differs"));
        }

        let design_rows = design.get(2..).unwrap_or_default();
        let registry_rows = &rendered[2..];
        for line in design_rows {
            let word = first_cell(line);
            match self.rows.iter().position(|cells| cells[0] == word) {
                None => found.push(format!("{heading}: the row {word:?} has no entry")),
                Some(index) if registry_rows[index] != *line => found.push(format!(
                    "{heading}: the row {word:?} differs from its entry"
                )),
                Some(_) => {}
            }
        }
        let design_words: BTreeSet<&str> =
            design_rows.iter().map(|line| first_cell(line)).collect();
        for cells in &self.rows {
            if !design_words.contains(cells[0].as_str()) {
                found.push(format!("{heading}: the entry {:?} has no row", cells[0]));
            }
        }

        if found.is_empty() {
            found.push(format!(
                "{heading}: the rows are not in the order of the registry"
            ));
        }
        found
    }
}

/// Pairs the vocabulary tables of the design with those of the registry. The messages name the
/// tables that only one of the two has.
fn match_tables(lines: &[&str], registry: &Registry) -> (Vec<MatchedTable>, Vec<String>) {
    let mut matched: Vec<MatchedTable> = Vec::new();
    let mut unmatched = Vec::new();
    let mut vocabularies_found = false;
    let mut headings_found = BTreeSet::new();

    for (heading, range) in design_tables(lines) {
        let first_column = first_cell(lines[range.start]);
        if first_column == VOCABULARY_COLUMNS[0] && heading == VOCABULARIES_HEADING {
            vocabularies_found = true;
            matched.push(MatchedTable {
                heading,
                lines: range,
                columns: VOCABULARY_COLUMNS.map(str::to_string).to_vec(),
                rows: registry
                    .vocabularies
                    .iter()
                    .map(|vocabulary| {
                        vec![
                            vocabulary.name.clone(),
                            vocabulary.words.clone(),
                            vocabulary.defined_by.clone(),
                        ]
                    })
                    .collect(),
            });
        } else if first_column == "Word" || first_column == "Role" {
            if !headings_found.insert(heading.clone()) {
                unmatched.push(format!(
                    "{heading}: the design has two term tables under this heading"
                ));
                continue;
            }
            let Some(table) = registry
                .tables
                .iter()
                .find(|table| table.heading == heading)
            else {
                unmatched.push(format!(
                    "{heading}: the registry does not declare this table"
                ));
                continue;
            };
            matched.push(MatchedTable {
                rows: registry
                    .terms
                    .iter()
                    .filter(|term| term.table == heading)
                    .map(|term| {
                        table
                            .keys
                            .iter()
                            .map(|key| term.cell(key).unwrap_or_default().to_string())
                            .collect()
                    })
                    .collect(),
                columns: table.columns.clone(),
                heading,
                lines: range,
            });
        }
    }

    for table in &registry.tables {
        if !headings_found.contains(&table.heading) {
            unmatched.push(format!("{}: the design has no such table", table.heading));
        }
    }
    if !vocabularies_found && !registry.vocabularies.is_empty() {
        unmatched.push(format!(
            "{VOCABULARIES_HEADING}: the design has no table of vocabularies"
        ));
    }
    (matched, unmatched)
}

/// Each table of the design outside fenced blocks: the heading above it and its lines.
fn design_tables(lines: &[&str]) -> Vec<(String, Range<usize>)> {
    let mut tables: Vec<(String, Range<usize>)> = Vec::new();
    let mut heading = String::new();
    let mut fenced = false;
    for (number, line) in lines.iter().enumerate() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        } else if fenced {
            continue;
        } else if line.starts_with('#') {
            heading = line.trim_start_matches('#').trim().to_string();
        } else if line.starts_with('|') {
            match tables.last_mut() {
                Some((_, range)) if range.end == number => range.end += 1,
                _ => tables.push((heading.clone(), number..number + 1)),
            }
        }
    }
    tables
}

fn first_cell(row: &str) -> &str {
    row.trim_start_matches('|')
        .split('|')
        .next()
        .unwrap_or_default()
        .trim()
}
