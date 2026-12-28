//! The `azimuth structure` commands. `guide` is what an agent reads before it writes code in an
//! area: it reads the structure profiles and starts no graph builder. `units` and `facts` print
//! what the graph builders report.

use std::collections::BTreeMap;

use serde_json::{json, Map, Value};

use crate::checkouts::CHECKOUTS_FILE;
use crate::graph::{self, Fault, Graph};
use crate::output::{self, status};
use crate::project::{Area, PROJECT_FILE};
use crate::reading::ReadingError;
use crate::repository::{self, REPOSITORY_FILE};
use crate::source::Disk;
use crate::structure::{self, Kind, StructureProfile, CORE_RULES, ROLES};
use crate::workspace::{Checkout, Workspace};

pub fn guide(names: &[String]) -> i32 {
    let workspace = match output::open_workspace(false) {
        Ok(workspace) => workspace,
        Err(status) => return status,
    };
    output::warn_on_other_version(&workspace);
    let mut areas = Vec::new();
    for name in names {
        let Some(area) = workspace.project.area(name) else {
            let declared: Vec<String> = workspace
                .project
                .areas
                .iter()
                .map(|area| format!("`{}`", area.name))
                .collect();
            return output::could_not(&format!(
                "`{name}` is no area of the project. The areas of {PROJECT_FILE} are {}",
                declared.join(", ")
            ));
        };
        areas.push(area);
    }
    let mut checkouts: Vec<&Checkout> = Vec::new();
    for area in areas
        .iter()
        .filter(|area| area.repository != workspace.repository.name)
    {
        let Some(checkout) = workspace
            .checkouts
            .iter()
            .find(|checkout| checkout.repository == area.repository)
        else {
            return output::could_not(&unread(area));
        };
        if !checkouts
            .iter()
            .any(|read| read.repository == checkout.repository)
        {
            checkouts.push(checkout);
        }
    }
    output::print_lines(&workspace.repository_lines(checkouts.iter().copied()));
    let profiles_of_checkouts = match read_checkouts(&workspace, &checkouts) {
        Ok(profiles) => profiles,
        Err(errors) => return output::reading_errors(&errors, false),
    };
    for (index, area) in areas.iter().enumerate() {
        if index > 0 {
            println!();
        }
        let profile = workspace
            .structure_profiles
            .iter()
            .chain(&profiles_of_checkouts)
            .find(|profile| profile.area == area.name);
        match profile {
            Some(profile) => print_profile(profile),
            None => println!("the area `{}` has no structure profile", area.name),
        }
    }
    status::FINE
}

fn unread(area: &Area) -> String {
    let repository = &area.repository;
    format!(
        "the area `{}` belongs to the repository `{repository}`, which is not read here. Add this line to {CHECKOUTS_FILE}:\n  {repository} = \"<the folder of a checkout of {repository}>\"",
        area.name
    )
}

fn read_checkouts(
    workspace: &Workspace,
    checkouts: &[&Checkout],
) -> Result<Vec<StructureProfile>, Vec<ReadingError>> {
    let mut profiles = Vec::new();
    let mut errors = Vec::new();
    for checkout in checkouts {
        let label = format!("{}/{REPOSITORY_FILE}", checkout.written);
        errors.extend(repository::check_against_project(
            &checkout.file,
            &workspace.project,
            &label,
        ));
        let (read, faults) = structure::read(
            &Disk {
                root: checkout.git.root(),
            },
            &checkout.file,
        );
        profiles.extend(read);
        errors.extend(faults.into_iter().map(|mut fault| {
            fault.file = format!("{}/{}", checkout.written, fault.file);
            fault
        }));
    }
    if errors.is_empty() {
        Ok(profiles)
    } else {
        Err(errors)
    }
}

fn print_profile(profile: &StructureProfile) {
    println!("# area `{}`", profile.area);
    if !profile.kinds.is_empty() {
        println!("\n## kinds\n");
        for kind in &profile.kinds {
            print_kind(kind);
        }
    }
    println!("\n## rules");
    for group in groups(profile) {
        println!("\n### {}", group.heading);
        for rule in group.rules {
            println!("\n{}: {}", rule.id, indented(rule.says));
            if let Some(author_guide) = rule.author_guide {
                println!("  {}", indented(author_guide));
            }
            if let Some(file) = rule.concern_file {
                println!("  from {file}");
            }
        }
    }
}

fn print_kind(kind: &Kind) {
    println!("kind `{}`: role {}", kind.name, kind.role);
    for pattern in &kind.path_patterns {
        println!("  path {pattern}");
    }
    if kind.matched_by_code {
        let also = if kind.path_patterns.is_empty() {
            ""
        } else {
            "also "
        };
        println!("  {also}matched by code");
    }
}

/// Keeps every further line of a text under its rule.
fn indented(text: &str) -> String {
    text.trim_end().replace('\n', "\n  ")
}

#[derive(Clone, Copy)]
struct GuidedRule<'p> {
    id: &'p str,
    says: &'p str,
    author_guide: Option<&'p str>,
    concern_file: Option<&'p str>,
}

/// The order in which the groups are printed.
#[derive(Clone, Copy, PartialEq, PartialOrd, Eq, Ord)]
enum Scope {
    Kind,
    Role,
    Folder,
    WholeArea,
}

struct Group<'p> {
    scope: Scope,
    heading: String,
    rules: Vec<GuidedRule<'p>>,
}

/// The groups that hold a rule. A rule stands in each group that it names.
fn groups(profile: &StructureProfile) -> Vec<Group<'_>> {
    let mut groups: Vec<Group> = Vec::new();
    for kind in &profile.kinds {
        groups.push(Group {
            scope: Scope::Kind,
            heading: format!("kind {}", kind.name),
            rules: Vec::new(),
        });
    }
    for role in ROLES {
        groups.push(Group {
            scope: Scope::Role,
            heading: format!("role {role}"),
            rules: Vec::new(),
        });
    }
    for core in &CORE_RULES {
        let rule = GuidedRule {
            id: core.id,
            says: core.says,
            author_guide: Some(core.author_guide),
            concern_file: None,
        };
        let roles = core
            .roles
            .iter()
            .map(|role| (Scope::Role, format!("role {role}")));
        place(&mut groups, rule, roles.collect());
    }
    for rule in &profile.rules {
        let guided = GuidedRule {
            id: &rule.id,
            says: &rule.says,
            author_guide: rule.author_guide.as_deref(),
            concern_file: profile
                .files
                .first()
                .filter(|own| **own != rule.file)
                .map(|_| rule.file.as_str()),
        };
        let applies_to = &rule.applies_to;
        let kinds = applies_to
            .kinds
            .iter()
            .map(|kind| (Scope::Kind, format!("kind {kind}")));
        let roles = applies_to
            .roles
            .iter()
            .map(|role| (Scope::Role, format!("role {role}")));
        let folders = applies_to.folders.iter().map(|folder| {
            (
                Scope::Folder,
                format!("folder {}", folder.trim_end_matches('/')),
            )
        });
        place(
            &mut groups,
            guided,
            kinds.chain(roles).chain(folders).collect(),
        );
    }
    groups.retain(|group| !group.rules.is_empty());
    groups.sort_by_key(|group| group.scope);
    groups
}

/// A rule that names nothing stands with the whole area.
fn place<'p>(groups: &mut Vec<Group<'p>>, rule: GuidedRule<'p>, mut named: Vec<(Scope, String)>) {
    if named.is_empty() {
        named.push((Scope::WholeArea, "whole area".to_string()));
    }
    named.sort();
    named.dedup();
    for (scope, heading) in named {
        match groups.iter_mut().find(|group| group.heading == heading) {
            Some(group) => group.rules.push(rule),
            None => groups.push(Group {
                scope,
                heading,
                rules: vec![rule],
            }),
        }
    }
}

pub fn units(json: bool) -> i32 {
    let (workspace, graphs) = match read_graphs(json) {
        Ok(read) => read,
        Err(status) => return status,
    };
    if json {
        output::document(&json!({
            "format": "structure-units-1",
            "units": printed(&graphs, "units", &["name", "kind", "role", "files"]),
            "unclaimed": unclaimed(&graphs),
        }));
    } else {
        print_areas(&workspace, &graphs, print_units);
    }
    status::FINE
}

pub fn facts(json: bool) -> i32 {
    let (workspace, graphs) = match read_graphs(json) {
        Ok(read) => read,
        Err(status) => return status,
    };
    if json {
        output::document(&json!({
            "format": "structure-facts-1",
            "references": references(&graphs),
            "implementations": printed(&graphs, "implementations", &["unit", "interface", "interface_type", "members", "file", "line"]),
            "needs": printed(&graphs, "needs", &["unit", "kind", "address", "file", "line"]),
            "offers": printed(&graphs, "offers", &["unit", "kind", "address", "file", "line"]),
            "facts": fact_rows(&graphs),
            "unreadable": printed(&graphs, "unreadable", &["file", "reason"]),
        }));
    } else {
        print_areas(&workspace, &graphs, print_facts);
    }
    status::FINE
}

fn read_graphs(json: bool) -> Result<(Workspace, Vec<Graph>), i32> {
    let workspace = output::open_workspace(json)?;
    output::warn_on_other_version(&workspace);
    output::print_lines(&workspace.model_lines());
    match graph::read(&workspace) {
        Ok(graphs) => Ok((workspace, graphs)),
        Err(Fault::Reading(errors)) => Err(output::reading_errors(&errors, json)),
        Err(Fault::Builder(message)) => Err(output::could_not(&message)),
    }
}

/// An entry of a printed list: its area and those of the fields that the builder gave.
fn entry_of(area: &str, entry: &Value, fields: &[&str]) -> Value {
    let mut printed = json!({ "area": area });
    for field in fields {
        output::set_present(
            &mut printed,
            field,
            entry.get(*field).filter(|value| !value.is_null()).cloned(),
        );
    }
    printed
}

fn printed(graphs: &[Graph], list: &str, fields: &[&str]) -> Vec<Value> {
    graphs
        .iter()
        .flat_map(|graph| {
            graph
                .entries(list)
                .iter()
                .map(|entry| entry_of(&graph.area, entry, fields))
        })
        .collect()
}

fn unclaimed(graphs: &[Graph]) -> Vec<Value> {
    graphs
        .iter()
        .flat_map(|graph| {
            graph
                .entries("unclaimed")
                .iter()
                .map(|file| json!({ "area": graph.area, "file": file }))
        })
        .collect()
}

fn references(graphs: &[Graph]) -> Vec<Value> {
    let mut references = Vec::new();
    for graph in graphs {
        for entry in graph.entries("references") {
            let mut reference = entry_of(
                &graph.area,
                entry,
                &["from", "to", "member", "file", "line"],
            );
            if registers(entry) {
                reference["registers"] = json!(true);
            }
            references.push(reference);
        }
    }
    references
}

fn registers(reference: &Value) -> bool {
    reference["registers"] == true
}

/// Each fact name with the rows of every builder that declares it.
fn fact_rows(graphs: &[Graph]) -> Value {
    let mut facts: BTreeMap<&str, Vec<Value>> = BTreeMap::new();
    for graph in graphs {
        for (name, rows) in graph.facts() {
            facts.entry(name).or_default().extend(
                rows.iter()
                    .map(|row| entry_of(&graph.area, row, &["unit", "file", "line", "columns"])),
            );
        }
    }
    Value::Object(
        facts
            .into_iter()
            .map(|(name, rows)| (name.to_string(), Value::Array(rows)))
            .collect::<Map<_, _>>(),
    )
}

/// One part for each area that has a structure profile.
fn print_areas(workspace: &Workspace, graphs: &[Graph], print: fn(&Graph)) {
    if workspace.structure_profiles.is_empty() {
        println!("no area of this repository has a structure profile");
    }
    for (index, profile) in workspace.structure_profiles.iter().enumerate() {
        if index > 0 {
            println!();
        }
        println!("# area `{}`", profile.area);
        match graphs.iter().find(|graph| graph.area == profile.area) {
            Some(graph) => print(graph),
            None => println!("its structure profile has no graph builder"),
        }
    }
}

fn print_units(graph: &Graph) {
    print_section("units", graph.entries("units"), |unit| {
        let mut lines = format!(
            "{}: kind {}, role {}",
            shown(&unit["name"]),
            shown(&unit["kind"]),
            shown(&unit["role"])
        );
        for file in unit["files"].as_array().into_iter().flatten() {
            lines.push_str(&format!(
                "\n  {}:{}-{}",
                shown(&file["file"]),
                shown(&file["first_line"]),
                shown(&file["last_line"])
            ));
        }
        lines
    });
    print_section("unclaimed", graph.entries("unclaimed"), shown);
}

fn print_facts(graph: &Graph) {
    print_section("references", graph.entries("references"), |reference| {
        let mut line = format!(
            "{} -> {}",
            shown(&reference["from"]),
            shown(&reference["to"])
        );
        if let Some(member) = reference["member"].as_str() {
            line.push_str(&format!(", member {member}"));
        }
        if registers(reference) {
            line.push_str(", registers an offer");
        }
        format!("{line}, at {}", written_at(reference))
    });
    print_section(
        "implementations",
        graph.entries("implementations"),
        |implementation| {
            let members: Vec<String> = implementation["members"]
                .as_array()
                .into_iter()
                .flatten()
                .map(shown)
                .collect();
            format!(
                "{} implements {} ({}): {}, at {}",
                shown(&implementation["unit"]),
                shown(&implementation["interface"]),
                shown(&implementation["interface_type"]),
                members.join(", "),
                written_at(implementation)
            )
        },
    );
    for (list, verb) in [("needs", "needed by"), ("offers", "offered by")] {
        print_section(list, graph.entries(list), |link| {
            format!(
                "{}: kind {}, {verb} {}, at {}",
                shown(&link["address"]),
                shown(&link["kind"]),
                shown(&link["unit"]),
                written_at(link)
            )
        });
    }
    for (name, rows) in graph.facts() {
        print_section(&format!("fact {name}"), rows, |row| {
            let columns: Vec<String> = row["columns"]
                .as_object()
                .into_iter()
                .flatten()
                .map(|(column, value)| format!("{column} = {}", shown(value)))
                .collect();
            let unit = row["unit"]
                .as_str()
                .map(|unit| format!(" in {unit}"))
                .unwrap_or_default();
            format!("{}{unit}, at {}", columns.join(", "), written_at(row))
        });
    }
    print_section("unreadable", graph.entries("unreadable"), |file| {
        format!("{}: {}", shown(&file["file"]), shown(&file["reason"]))
    });
}

/// A section with nothing to list is left out of the text.
fn print_section(heading: &str, entries: &[Value], line: impl Fn(&Value) -> String) {
    if entries.is_empty() {
        return;
    }
    println!("\n## {heading}\n");
    for entry in entries {
        println!("{}", line(entry));
    }
}

fn written_at(entry: &Value) -> String {
    format!("{}:{}", shown(&entry["file"]), shown(&entry["line"]))
}

/// A value of a document as text: a string stands without its quotes.
fn shown(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_string)
}
