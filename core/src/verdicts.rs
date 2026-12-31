//! What breaks the rules of a structure profile in the document of its graph builder: the core
//! rules about code and the `reference` and `fact` rules of the profile.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Map, Value as Json};
use toml::{Table, Value};

use crate::graph::Graph;
use crate::links::Link;
use crate::markers::Marker;
use crate::project::Component;
use crate::structure::{CoreRule, Effect, Form, Rule, Selector, StructureProfile, CORE_RULES};

mod inputs;
mod reach;

pub use inputs::{CodeParts, Inputs, Logged, TestPlace, UnitFacts};
pub use reach::{components_reaching, of_areas as reach_of_areas, Reached, Reaching};

/// The structure profile of one area with the document of its graph builder.
pub type Area<'w> = (&'w StructureProfile, &'w Graph);

const OPERATION_ROLE: &str = "operation";
const TEST_ROLE: &str = "test";
const APPARATUS_ROLE: &str = "apparatus";
const CODE_ROLES: [&str; 5] = [OPERATION_ROLE, "setup", "shared", "private", "global"];
const TEST_CODE_ROLES: [&str; 2] = [TEST_ROLE, APPARATUS_ROLE];
const ROLES_THAT_REFERENCE_OPERATIONS: [&str; 3] = ["test", "apparatus", "global"];
pub const UNDECLARED_SIDE_ID: &str = "a-library-link-end-has-a-declared-side";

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

/// The references into other areas, one for each unit that holds the named place. `others` are the
/// units of each of `areas`.
fn references_across<'u, 'g>(
    graph: &'g Graph,
    units: &'u [Unit<'g>],
    areas: &[Area<'g>],
    others: &'u [Vec<Unit<'g>>],
) -> Vec<Reference<'u, 'g>> {
    let named = by_name(units);
    let mut found = Vec::new();
    for reference in graph.entries("references") {
        let (Some(&from), Some((to_file, to_line))) = (
            reference["from"].as_str().and_then(|from| named.get(from)),
            place_in_another_area(reference),
        ) else {
            continue;
        };
        for (&(_, other), units) in areas.iter().zip(others) {
            let holding = other
                .entries("units")
                .iter()
                .zip(units)
                .filter(|(unit, _)| holds(unit, to_file, to_line));
            found.extend(holding.map(|(_, to)| Reference {
                from,
                to,
                file: reference["file"].as_str().unwrap_or_default(),
                line: reference["line"].as_u64(),
                registers: reference["registers"] == true,
            }));
        }
    }
    found
}

/// The place where code of another area is declared. A reference into another area names it in
/// place of `to`, because its builder cannot name the units there.
fn place_in_another_area(reference: &Json) -> Option<(&str, u64)> {
    if !reference["to"].is_null() {
        return None;
    }
    reference["to_file"]
        .as_str()
        .zip(reference["to_line"].as_u64())
}

/// Whether the line of the file is one of the lines of the unit.
fn holds(unit: &Json, file: &str, line: u64) -> bool {
    unit["files"].as_array().into_iter().flatten().any(|held| {
        held["file"] == file
            && held["first_line"]
                .as_u64()
                .zip(held["last_line"].as_u64())
                .is_some_and(|(first, last)| (first..=last).contains(&line))
    })
}

/// What breaks the core rules about code, but for the rule on markers. `areas` are all areas,
/// because a reference may reach from this one into another.
pub fn core_rules(
    profile: &StructureProfile,
    graph: &Graph,
    reached: &Reached,
    areas: &[Area],
) -> Vec<(&'static CoreRule, Broken)> {
    let [operations, mixed, unclaimed, unreached, apparatus, _, offers, across] = &CORE_RULES;
    let units = units(graph);
    let mut found = Vec::new();

    let mut all_references = references(graph, &units);
    let others: Vec<Vec<Unit>> = areas.iter().map(|&(_, other)| self::units(other)).collect();
    all_references.extend(references_across(graph, &units, areas, &others));
    for reference in all_references {
        if !reference.registers
            && reference.to.role == OPERATION_ROLE
            && !ROLES_THAT_REFERENCE_OPERATIONS.contains(&reference.from.role)
        {
            let what = format!(
                "`{}` references `{}`",
                reference.from.name, reference.to.name
            );
            found.push(breaks(operations, reference.file, reference.line, &what));
        }
    }

    for (file, roles) in roles_of_files(&units) {
        if roles.iter().any(|role| CODE_ROLES.contains(role))
            && roles.iter().any(|role| TEST_CODE_ROLES.contains(role))
        {
            let held: Vec<String> = roles.iter().map(|role| format!("`{role}`")).collect();
            let what = format!("it holds units of the roles {}", held.join(", "));
            found.push(breaks(mixed, file, None, &what));
        }
    }

    for file in graph.entries("unclaimed").iter().filter_map(Json::as_str) {
        if profile.manages(file) {
            found.push(breaks(unclaimed, file, None, "no kind claims it"));
        }
    }

    for (unit, &reached) in units.iter().zip(&reached.code) {
        if reached || !unreached.roles.contains(&unit.role) {
            continue;
        }
        if let Some(file) = unit.files.iter().find(|file| profile.manages(file)) {
            let what = format!(
                "nothing that is reached references `{}`, and no suite loads it",
                unit.name
            );
            found.push(breaks(unreached, file, None, &what));
        }
    }

    for (unit, &reached) in units.iter().zip(&reached.apparatus) {
        if reached || unit.role != APPARATUS_ROLE {
            continue;
        }
        let file = unit
            .files
            .iter()
            .find(|file| profile.manages(file))
            .or(unit.files.first());
        if let Some(file) = file {
            let what = format!("no test reaches `{}`, and no suite loads it", unit.name);
            found.push(breaks(apparatus, file, None, &what));
        }
    }

    for offer in &graph.library_offers {
        let what = format!(
            "`{}` of the area `{}` offers `{}`",
            offer["unit"].as_str().unwrap_or_default(),
            graph.area,
            offer["address"].as_str().unwrap_or_default()
        );
        let file = offer["file"].as_str().unwrap_or_default();
        found.push(breaks(offers, file, offer["line"].as_u64(), &what));
    }

    for ((file, line, from, area), reached) in into_other_components(graph, &units, areas, &others)
    {
        let reached: Vec<String> = reached.iter().map(|unit| format!("`{unit}`")).collect();
        let what = format!(
            "`{from}` of the area `{}` references {} of the area `{area}`",
            graph.area,
            reached.join(", ")
        );
        found.push(breaks(across, file, line, &what));
    }
    found
}

/// The file and line of a reference, the referencing unit and the referenced area.
type Crossing<'g> = (&'g str, Option<u64>, &'g str, &'g str);

/// The units that code of a code role references in an area of a component that is not its own.
/// A reference whose line two units hold names both.
fn into_other_components<'g>(
    graph: &'g Graph,
    units: &[Unit<'g>],
    areas: &[Area<'g>],
    others: &[Vec<Unit<'g>>],
) -> BTreeMap<Crossing<'g>, BTreeSet<&'g str>> {
    let mut found: BTreeMap<Crossing, BTreeSet<&str>> = BTreeMap::new();
    for (area, held) in areas.iter().zip(others) {
        let other = area.1;
        if other.component.is_none() || other.component == graph.component {
            continue;
        }
        let into = references_across(
            graph,
            units,
            std::slice::from_ref(area),
            std::slice::from_ref(held),
        );
        for reference in into {
            if !CODE_ROLES.contains(&reference.from.role) {
                continue;
            }
            found
                .entry((
                    reference.file,
                    reference.line,
                    reference.from.name,
                    other.area.as_str(),
                ))
                .or_default()
                .insert(reference.to.name);
        }
    }
    found
}

/// The markers that stand in no unit of the role test, in the files that the builder reads.
pub fn markers_outside_tests(
    graph: &Graph,
    markers: &[Marker],
) -> Vec<(&'static CoreRule, Broken)> {
    let [_, _, _, _, _, marked, ..] = &CORE_RULES;
    let units = units(graph);
    let read: BTreeSet<&str> = units
        .iter()
        .flat_map(|unit| unit.files.iter().copied())
        .chain(graph.entries("unclaimed").iter().filter_map(Json::as_str))
        .collect();
    let stands_in_test = |marker: &Marker| {
        graph
            .entries("units")
            .iter()
            .filter(|unit| unit["role"] == TEST_ROLE)
            .any(|unit| holds(unit, &marker.file, marker.line))
    };
    markers
        .iter()
        .filter(|marker| read.contains(marker.file.as_str()) && !stands_in_test(marker))
        .map(|marker| {
            let what = format!("the marker of the Check `{}`", marker.check);
            breaks(marked, &marker.file, Some(marker.line), &what)
        })
        .collect()
}

fn breaks(
    rule: &'static CoreRule,
    file: &str,
    line: Option<u64>,
    what: &str,
) -> (&'static CoreRule, Broken) {
    let broken = Broken {
        file: file.to_string(),
        line,
        message: message(rule.says, Some(rule.author_guide), what),
    };
    (rule, broken)
}

fn roles_of_files<'g>(units: &[Unit<'g>]) -> BTreeMap<&'g str, BTreeSet<&'g str>> {
    let mut files: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for unit in units {
        for file in &unit.files {
            files.entry(file).or_default().insert(unit.role);
        }
    }
    files
}

pub fn rule(profile: &StructureProfile, rule: &Rule, graph: &Graph, links: &[Row]) -> Vec<Broken> {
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
            let built;
            let rows = if name == "link" {
                links
            } else {
                built = rows(name, graph, &units);
                &built
            };
            for row in rows {
                if !in_roles.is_empty()
                    && !row
                        .roles
                        .iter()
                        .any(|role| in_roles.iter().any(|wanted| wanted == role))
                {
                    continue;
                }
                match verdict.effect {
                    Effect::Forbidden if picked(row) => {
                        found.push(broken(&row.file, row.line, row.described(name)));
                    }
                    Effect::Required if !picked(row) => {
                        found.push(broken(&row.file, row.line, row.described(name)));
                    }
                    Effect::Allowed if picked(row) => {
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

/// One row of a fact.
pub struct Row {
    file: String,
    line: Option<u64>,
    /// The roles of the units that the row is about, which `in_roles` reads.
    roles: BTreeSet<String>,
    columns: Map<String, Json>,
    /// The kind of the unit that has the need, in a row of `link`.
    need_kind: Option<String>,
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

/// The rows of the fact `link` whose need stands in the area at this position. A row stands at its
/// need, and `in_roles` reads the role of the unit that has the need. A need in a library area gives
/// one row for each component that reaches its unit.
pub fn link_rows(areas: &[Area], links: &[Link], reaching: &Reaching, area: usize) -> Vec<Row> {
    let end = |position: usize, unit: &Json| {
        let (profile, graph) = areas[position];
        let unit = units(graph).into_iter().find(|known| unit == known.name)?;
        let side = profile
            .kinds
            .iter()
            .find(|kind| kind.name == unit.kind)
            .and_then(|kind| kind.side.clone());
        Some((unit.role.to_string(), unit.kind.to_string(), side))
    };
    links
        .iter()
        .filter(|link| link.from == area)
        .flat_map(|link| {
            let from = end(link.from, &link.need["unit"]);
            let to = end(link.to, &link.offer["unit"]);
            let from_components: Vec<&str> = match &areas[link.from].1.component {
                Some(component) => vec![component],
                None => reaching.of(link.from, &link.need["unit"]),
            };
            let mut columns = Map::new();
            columns.insert("kind".to_string(), link.offer["kind"].clone());
            // The offer's address, so one route has one address whatever its callers write.
            columns.insert("address".to_string(), link.offer["address"].clone());
            columns.insert(
                "to_component".to_string(),
                json!(areas[link.to].1.component),
            );
            if let Some(side) = from.as_ref().and_then(|(.., side)| side.as_ref()) {
                columns.insert("from_side".to_string(), json!(side));
            }
            if let Some((.., Some(side))) = to {
                columns.insert("to_side".to_string(), json!(side));
            }
            from_components.into_iter().map(move |component| {
                let mut columns = columns.clone();
                columns.insert("from_component".to_string(), json!(component));
                Row {
                    file: link.need["file"].as_str().unwrap_or_default().to_string(),
                    line: link.need["line"].as_u64(),
                    roles: from.iter().map(|(role, ..)| role.clone()).collect(),
                    need_kind: from.as_ref().map(|(_, kind, _)| kind.clone()),
                    columns,
                }
            })
        })
        .collect()
}

/// The rows of `link` whose `from_component` does not declare their `from_side`. A library area
/// reads no component, so nothing else holds the sides of its kinds against one.
pub fn undeclared_sides(rows: &[Row], components: &[Component]) -> Vec<Broken> {
    rows.iter()
        .filter_map(|row| {
            let side = row.columns.get("from_side")?.as_str()?;
            let name = row.columns.get("from_component")?.as_str()?;
            let component = components.iter().find(|component| component.name == name)?;
            if component.sides.iter().any(|declared| declared == side) {
                return None;
            }
            Some(Broken {
                file: row.file.clone(),
                line: row.line,
                message: format!(
                    "the kind `{}` declares the side `{side}`, and the component `{name}`, which reaches this need, does not. Add the side to its `sides`, or do not reach this code from it",
                    row.need_kind.as_deref().unwrap_or_default()
                ),
            })
        })
        .collect()
}

/// The rows of a fact other than `link`. The core computes `file_units` from the units, and every
/// other fact is the builder's.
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
                need_kind: None,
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
                need_kind: None,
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
pub fn glob(pattern: &str, path: &str) -> bool {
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
