//! What breaks the rules of a structure profile in the document of its graph builder: the core rule
//! on references to operations and the `reference` and `fact` rules of the profile.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Map, Value as Json};
use toml::{Table, Value};

use crate::graph::Graph;
use crate::structure::{Effect, Form, Rule, Selector, StructureProfile, CORE_RULES};

const OPERATION_ROLE: &str = "operation";
const ROLES_THAT_REFERENCE_OPERATIONS: [&str; 3] = ["test", "apparatus", "global"];

/// A place in the code that breaks a rule.
pub struct Broken {
    pub file: String,
    /// `None` for a finding about a whole unit or file.
    pub line: Option<u64>,
    pub message: String,
}

struct Unit<'g> {
    name: &'g str,
    kind: &'g str,
    role: &'g str,
    files: Vec<&'g str>,
}

/// A reference between two different units of the repository.
struct Reference<'u, 'g> {
    from: &'u Unit<'g>,
    to: &'u Unit<'g>,
    file: &'g str,
    line: Option<u64>,
    registers: bool,
}

fn units(graph: &Graph) -> Vec<Unit<'_>> {
    graph
        .entries("units")
        .iter()
        .map(|unit| Unit {
            name: unit["name"].as_str().unwrap_or_default(),
            kind: unit["kind"].as_str().unwrap_or_default(),
            role: unit["role"].as_str().unwrap_or_default(),
            files: unit["files"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|file| file["file"].as_str())
                .collect(),
        })
        .collect()
}

fn by_name<'u, 'g>(units: &'u [Unit<'g>]) -> BTreeMap<&'g str, &'u Unit<'g>> {
    units.iter().map(|unit| (unit.name, unit)).collect()
}

/// A reference whose end names no unit reaches code outside the repository, which no rule judges.
fn references<'u, 'g>(graph: &'g Graph, units: &'u [Unit<'g>]) -> Vec<Reference<'u, 'g>> {
    let named = by_name(units);
    graph
        .entries("references")
        .iter()
        .filter_map(|reference| {
            let from = *named.get(reference["from"].as_str()?)?;
            let to = *named.get(reference["to"].as_str()?)?;
            (from.name != to.name).then(|| Reference {
                from,
                to,
                file: reference["file"].as_str().unwrap_or_default(),
                line: reference["line"].as_u64(),
                registers: reference["registers"] == true,
            })
        })
        .collect()
}

pub fn core_rule(graph: &Graph) -> Vec<Broken> {
    let rule = &CORE_RULES[0];
    let units = units(graph);
    references(graph, &units)
        .into_iter()
        .filter(|reference| {
            !reference.registers
                && reference.to.role == OPERATION_ROLE
                && !ROLES_THAT_REFERENCE_OPERATIONS.contains(&reference.from.role)
        })
        .map(|reference| Broken {
            file: reference.file.to_string(),
            line: reference.line,
            message: message(
                rule.says,
                Some(rule.author_guide),
                &format!(
                    "`{}` references `{}`",
                    reference.from.name, reference.to.name
                ),
            ),
        })
        .collect()
}

pub fn rule(profile: &StructureProfile, rule: &Rule, graph: &Graph) -> Vec<Broken> {
    let Some(verdict) = &rule.verdict else {
        return Vec::new();
    };
    let broken = |file: &str, line: Option<u64>, what: String| Broken {
        file: file.to_string(),
        line,
        message: message(&rule.says, rule.author_guide.as_deref(), &what),
    };
    let units = units(graph);
    match &verdict.form {
        Form::Reference { from, to } => {
            let references = references(graph, &units);
            if let Effect::Required = verdict.effect {
                return units
                    .iter()
                    .filter(|unit| any_selects(from, unit))
                    .filter(|unit| {
                        !references.iter().any(|reference| {
                            reference.from.name == unit.name && any_selects(to, reference.to)
                        })
                    })
                    .map(|unit| {
                        broken(
                            unit.files.first().copied().unwrap_or_default(),
                            None,
                            format!("`{}` references no unit that the rule asks for", unit.name),
                        )
                    })
                    .collect();
            }
            let wanted = matches!(verdict.effect, Effect::Forbidden);
            references
                .iter()
                .filter(|reference| {
                    any_selects(from, reference.from) && any_selects(to, reference.to) == wanted
                })
                .map(|reference| {
                    broken(
                        reference.file,
                        reference.line,
                        format!(
                            "`{}` references `{}`",
                            reference.from.name, reference.to.name
                        ),
                    )
                })
                .collect()
        }
        Form::Fact {
            name,
            in_roles,
            conditions,
            column,
            values,
        } => {
            let picked = |row: &Row| {
                conditions.is_empty()
                    || conditions
                        .iter()
                        .any(|condition| meets(condition, row, &profile.lists))
            };
            let mut found = Vec::new();
            for row in rows(name, graph, &units) {
                if !in_roles.is_empty()
                    && !row
                        .roles
                        .iter()
                        .any(|role| in_roles.iter().any(|wanted| wanted == role))
                {
                    continue;
                }
                match verdict.effect {
                    Effect::Forbidden if picked(&row) => {
                        found.push(broken(&row.file, row.line, row.described(name)));
                    }
                    Effect::Required if !picked(&row) => {
                        found.push(broken(&row.file, row.line, row.described(name)));
                    }
                    Effect::Allowed if picked(&row) => {
                        let column = column.as_deref().unwrap_or_default();
                        for cell in cells(row.columns.get(column)) {
                            let held = text_of_cell(cell);
                            if !values.contains(&held) {
                                let what = format!("`{column}` is `{held}` in the fact `{name}`");
                                found.push(broken(&row.file, row.line, what));
                            }
                        }
                    }
                    _ => {}
                }
            }
            found
        }
    }
}

/// One line, because the text output holds one finding on each line.
fn message(says: &str, author_guide: Option<&str>, what: &str) -> String {
    let texts: Vec<&str> = [Some(says), author_guide]
        .into_iter()
        .flatten()
        .flat_map(str::lines)
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    format!("{} ({what})", texts.join(" "))
}

fn any_selects(selectors: &[Selector], unit: &Unit) -> bool {
    selectors.iter().any(|selector| {
        selector.kind.as_ref().is_none_or(|kind| kind == unit.kind)
            && selector.role.as_ref().is_none_or(|role| role == unit.role)
            && selector
                .path
                .as_ref()
                .is_none_or(|pattern| unit.files.iter().any(|file| glob(pattern, file)))
    })
}

struct Row {
    file: String,
    line: Option<u64>,
    /// The roles of the units that the row is about, which `in_roles` reads.
    roles: BTreeSet<String>,
    columns: Map<String, Json>,
}

impl Row {
    fn described(&self, fact: &str) -> String {
        let columns: Vec<String> = self
            .columns
            .iter()
            .map(|(column, value)| {
                let held: Vec<String> = cells(Some(value)).into_iter().map(text_of_cell).collect();
                format!("{column} = {}", held.join(", "))
            })
            .collect();
        format!("fact `{fact}`: {}", columns.join("; "))
    }
}

/// The rows of a fact. The core computes `file_units` from the units, and every other fact is the
/// builder's.
fn rows(name: &str, graph: &Graph, units: &[Unit]) -> Vec<Row> {
    if name == "file_units" {
        return file_units(units);
    }
    let named = by_name(units);
    graph
        .facts()
        .filter(|(fact, _)| *fact == name)
        .flat_map(|(_, rows)| rows)
        .map(|row| {
            let file = row["file"].as_str().unwrap_or_default().to_string();
            let unit = row["unit"].as_str();
            let mut columns = row["columns"].as_object().cloned().unwrap_or_default();
            // A package row is about no unit, and `unit` and `file` are no columns of it.
            if name != "package" {
                columns.entry("file").or_insert_with(|| json!(file));
                if let Some(unit) = unit {
                    columns.entry("unit").or_insert_with(|| json!(unit));
                }
            }
            Row {
                line: row["line"].as_u64(),
                roles: unit
                    .and_then(|unit| named.get(unit))
                    .map(|unit| unit.role.to_string())
                    .into_iter()
                    .collect(),
                file,
                columns,
            }
        })
        .collect()
}

fn file_units(units: &[Unit]) -> Vec<Row> {
    let mut files: BTreeMap<&str, (BTreeSet<usize>, BTreeSet<String>)> = BTreeMap::new();
    for (index, unit) in units.iter().enumerate() {
        for file in &unit.files {
            let (held, roles) = files.entry(file).or_default();
            held.insert(index);
            roles.insert(unit.role.to_string());
        }
    }
    files
        .into_iter()
        .map(|(file, (held, roles))| {
            let mut columns = Map::new();
            columns.insert("file".to_string(), json!(file));
            columns.insert("units".to_string(), json!(held.len()));
            columns.insert("roles".to_string(), json!(roles));
            Row {
                file: file.to_string(),
                line: None,
                roles,
                columns,
            }
        })
        .collect()
}

/// The values that a column holds: none, one, or the items of a list such as `roles`.
fn cells(cell: Option<&Json>) -> Vec<&Json> {
    match cell {
        None | Some(Json::Null) => Vec::new(),
        Some(Json::Array(items)) => items.iter().collect(),
        Some(value) => vec![value],
    }
}

fn text_of_cell(cell: &Json) -> String {
    cell.as_str()
        .map_or_else(|| cell.to_string(), str::to_string)
}

/// Whether the row meets every test of one table of `where`. A column that the row does not hold
/// meets no test.
fn meets(condition: &Table, row: &Row, lists: &BTreeMap<String, Vec<String>>) -> bool {
    condition.iter().all(|(column, test)| {
        let cells = cells(row.columns.get(column));
        match test {
            Value::Table(test) => test.iter().all(|(key, wanted)| match key.as_str() {
                "glob" => cells.iter().any(|cell| {
                    wanted
                        .as_str()
                        .zip(cell.as_str())
                        .is_some_and(|(pattern, path)| glob(pattern, path))
                }),
                "in" => cells.iter().any(|cell| is_listed(cell, wanted, lists)),
                "not_in" => {
                    !cells.is_empty() && !cells.iter().any(|cell| is_listed(cell, wanted, lists))
                }
                "above" | "below" => cells.iter().any(|cell| {
                    let number = wanted.as_float().or(wanted.as_integer().map(|n| n as f64));
                    cell.as_f64().zip(number).is_some_and(|(held, bound)| {
                        if key == "above" {
                            held > bound
                        } else {
                            held < bound
                        }
                    })
                }),
                "outside_folder_of_file" => cells.iter().any(|cell| {
                    cell.as_str().is_some_and(|path| {
                        Some(is_outside_folder_of(path, &row.file)) == wanted.as_bool()
                    })
                }),
                _ => false,
            }),
            Value::Array(_) => cells.iter().any(|cell| is_listed(cell, test, lists)),
            value => cells.iter().any(|cell| equals(cell, value)),
        }
    })
}

/// A text in the place of a list names a list of the top level of the structure profile.
fn is_listed(cell: &Json, wanted: &Value, lists: &BTreeMap<String, Vec<String>>) -> bool {
    match wanted {
        Value::Array(items) => items.iter().any(|item| equals(cell, item)),
        Value::String(name) => lists.get(name).is_some_and(|list| {
            cell.as_str()
                .is_some_and(|text| list.iter().any(|item| item == text))
        }),
        _ => false,
    }
}

fn equals(cell: &Json, value: &Value) -> bool {
    match value {
        Value::String(text) => cell.as_str() == Some(text),
        Value::Integer(number) => cell.as_i64() == Some(*number),
        Value::Float(number) => cell.as_f64() == Some(*number),
        Value::Boolean(flag) => cell.as_bool() == Some(*flag),
        _ => false,
    }
}

/// A builder writes `outside` for what is declared outside the repository, which is in no folder of
/// it, also not in the root.
fn is_outside_folder_of(path: &str, file: &str) -> bool {
    path == "outside"
        || file
            .rsplit_once('/')
            .is_some_and(|(folder, _)| !path.starts_with(&format!("{folder}/")))
}

/// `*` and `?` match within a folder or file name, and `**` matches any number of folders.
fn glob(pattern: &str, path: &str) -> bool {
    fn name(pattern: &[char], text: &[char]) -> bool {
        match pattern.split_first() {
            None => text.is_empty(),
            Some(('*', rest)) => (0..=text.len()).any(|skipped| name(rest, &text[skipped..])),
            Some(('?', rest)) => !text.is_empty() && name(rest, &text[1..]),
            Some((letter, rest)) => text.first() == Some(letter) && name(rest, &text[1..]),
        }
    }
    fn folders(pattern: &[&str], path: &[&str]) -> bool {
        match pattern.split_first() {
            None => path.is_empty(),
            Some((&"**", rest)) => (0..=path.len()).any(|skipped| folders(rest, &path[skipped..])),
            Some((part, rest)) => path.split_first().is_some_and(|(first, others)| {
                name(
                    &part.chars().collect::<Vec<_>>(),
                    &first.chars().collect::<Vec<_>>(),
                ) && folders(rest, others)
            }),
        }
    }
    folders(
        &pattern.split('/').collect::<Vec<_>>(),
        &path.split('/').collect::<Vec<_>>(),
    )
}
