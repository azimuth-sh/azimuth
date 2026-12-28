//! The `azimuth structure` commands. `guide` is what an agent reads before it writes code in an
//! area: it reads the structure profiles and starts no graph builder. `units` and `facts` print
//! what the graph builders report, and `lint` judges it against the rules.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Map, Value};

use crate::checkouts::CHECKOUTS_FILE;
use crate::graph::{self, Fault, Graph};
use crate::markers::{self, Marker};
use crate::output::{self, status};
use crate::planted::{self, Case, Planted, Refusal};
use crate::project::{Area, Suite, PROJECT_FILE};
use crate::reading::ReadingError;
use crate::repository::{self, REPOSITORY_FILE};
use crate::source::Disk;
use crate::structure::{self, from_root, Kind, Level, Rule, StructureProfile, CORE_RULES, ROLES};
use crate::tree::Tree;
use crate::verdicts::{self, Broken};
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

/// One finding of structure lint. The order of the fields is the order of the output.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    file: String,
    line: Option<u64>,
    message: String,
    rule: String,
    pub stops_merge: bool,
}

/// The findings about the structure profile itself, under the ids of the core.
const CASES_MISSING: &str = "an-enforced-rule-has-planted-cases";
const CASE_UNREPORTED: &str = "a-planted-case-is-reported";
const CASE_UNWRITTEN: &str = "a-planted-case-is-written";

impl Finding {
    /// A finding about the structure profile itself stops the merge wherever the profile stands.
    fn about(rule: &Rule, id: &str, message: String) -> Finding {
        Finding {
            file: rule.file.clone(),
            line: Some(rule.line),
            message,
            rule: id.to_string(),
            stops_merge: true,
        }
    }

    pub fn to_text(&self) -> String {
        match self.line {
            Some(line) => format!("{}:{line}: {}", self.file, self.message),
            None => format!("{}: {}", self.file, self.message),
        }
    }

    pub fn to_json(&self) -> Value {
        let mut finding = json!({
            "rule": self.rule,
            "file": self.file,
            "message": self.message,
            "stops_merge": self.stops_merge,
        });
        output::set_present(&mut finding, "line", self.line);
        finding
    }
}

/// How many findings structure lint has, as one line.
pub fn summary(findings: &[Finding]) -> String {
    match findings.len() {
        0 => "structure lint: no finding".to_string(),
        1 => "structure lint: 1 finding".to_string(),
        count => format!("structure lint: {count} findings"),
    }
}

pub fn lint(json: bool) -> i32 {
    let (workspace, graphs) = match read_graphs(json) {
        Ok(read) => read,
        Err(status) => return status,
    };
    let findings = match judge(&workspace, &graphs) {
        Ok(findings) => findings,
        Err(Fault::Reading(errors)) => return output::reading_errors(&errors, json),
        Err(Fault::Builder(message)) => return output::could_not(&message),
    };

    if json {
        output::document(&json!({
            "format": "structure-lint-1",
            "findings": findings.iter().map(Finding::to_json).collect::<Vec<_>>(),
        }));
    } else {
        for finding in &findings {
            println!("{}", finding.to_text());
        }
        println!("{}", summary(&findings));
    }
    if findings.iter().any(|finding| finding.stops_merge) {
        status::NOT_FINE
    } else {
        status::FINE
    }
}

/// Runs the graph builders and judges what they report.
pub fn collect(workspace: &Workspace) -> Result<Vec<Finding>, Fault> {
    let graphs = graph::read(workspace)?;
    judge(workspace, &graphs)
}

fn judge(workspace: &Workspace, graphs: &[Graph]) -> Result<Vec<Finding>, Fault> {
    let mut findings = BTreeSet::new();
    let suites: Vec<&Suite> = workspace
        .project
        .suites_of(&workspace.repository.name)
        .collect();
    let markers = if graphs.is_empty() {
        Vec::new()
    } else {
        markers_of(workspace).map_err(Fault::Builder)?
    };
    for graph in graphs {
        let Some(profile) = workspace
            .structure_profiles
            .iter()
            .find(|profile| profile.area == graph.area)
        else {
            continue;
        };
        findings.extend(
            verdicts::core_rules(profile, graph, &suites)
                .into_iter()
                .chain(verdicts::markers_outside_tests(graph, &markers))
                .map(|(rule, broken)| in_code(profile, rule.id, Level::Enforced, broken)),
        );
        for rule in &profile.rules {
            findings.extend(
                verdicts::rule(profile, rule, graph)
                    .into_iter()
                    .map(|broken| in_code(profile, &rule.id, rule.level, broken)),
            );
        }
    }
    findings.extend(prove(workspace)?);
    Ok(findings.into_iter().collect())
}

fn in_code(profile: &StructureProfile, rule: &str, level: Level, broken: Broken) -> Finding {
    Finding {
        stops_merge: level == Level::Enforced && profile.manages(&broken.file),
        file: broken.file,
        line: broken.line,
        message: broken.message,
        rule: rule.to_string(),
    }
}

/// The markers of the suites of this repository.
fn markers_of(workspace: &Workspace) -> Result<Vec<Marker>, String> {
    let tree = Tree::current(&workspace.git)?;
    let disk = Disk {
        root: workspace.git.root(),
    };
    Ok(markers::scan(
        &disk,
        &workspace.project,
        &workspace.repository.name,
        &tree.files,
    ))
}

/// A rule with planted cases, with every structure profile that holds it: a concern file may be
/// included by several.
#[derive(Clone)]
struct Proven<'w> {
    rule: &'w Rule,
    profiles: Vec<&'w StructureProfile>,
}

fn rules_of<'w>(workspace: &'w Workspace) -> Vec<Proven<'w>> {
    let mut rules: Vec<Proven> = Vec::new();
    for profile in &workspace.structure_profiles {
        for rule in &profile.rules {
            match rules
                .iter_mut()
                .find(|known| known.rule.file == rule.file && known.rule.id == rule.id)
            {
                Some(known) => known.profiles.push(profile),
                None => rules.push(Proven {
                    rule,
                    profiles: vec![profile],
                }),
            }
        }
    }
    rules
}

/// Writes the planted cases of all rules, runs the graph builders once more over them, and removes
/// them. Returns what is wrong with the proof of a rule.
fn prove(workspace: &Workspace) -> Result<Vec<Finding>, Fault> {
    let root = workspace.git.root();
    let mut findings = Vec::new();
    let mut planted = Planted::new(root).map_err(Fault::Builder)?;
    let mut written: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut awaited: Vec<(Proven, Case, String)> = Vec::new();
    for proven in rules_of(workspace) {
        let rule = proven.rule;
        let cases = match &rule.planted {
            Some(folder) => planted::cases(root, folder).map_err(Fault::Builder)?,
            None => Vec::new(),
        };
        if cases.is_empty() && rule.level == Level::Enforced {
            findings.push(Finding::about(rule, CASES_MISSING, without_cases(rule)));
        }
        let run = proven
            .profiles
            .iter()
            .any(|profile| profile.builder.is_some());
        for case in cases {
            let refused = |why: String| {
                Finding::about(
                    rule,
                    CASE_UNWRITTEN,
                    format!(
                        "the planted case `{}` of the rule `{}` is not written: {why}",
                        case.source, rule.id
                    ),
                )
            };
            let Some(path) = case.path.clone() else {
                findings.push(refused("its first line names no path. Start it with a comment line that holds `azimuth-planted path=<path>`".to_string()));
                continue;
            };
            if !run {
                findings.push(Finding::about(rule, CASE_UNREPORTED, format!("the rule `{}` does not report its planted case `{}`: no structure profile that holds the rule has a `[builder]`, so nothing reads the case", rule.id, case.source)));
                continue;
            }
            match written.get(&path) {
                Some(text) if *text == case.text => {}
                Some(_) => {
                    findings.push(refused(format!(
                        "another planted case with another text is written at `{path}`"
                    )));
                    continue;
                }
                None => match planted.write(&path, &case.text).map_err(Fault::Builder)? {
                    Ok(()) => {
                        written.insert(path.clone(), case.text.clone());
                    }
                    Err(Refusal::LeavesRepository) => {
                        findings.push(refused(format!(
                            "`{path}` is not a path inside the repository"
                        )));
                        continue;
                    }
                    Err(Refusal::HoldsFile) => {
                        findings.push(refused(format!("`{path}` already holds a file")));
                        continue;
                    }
                },
            }
            awaited.push((proven.clone(), case, path));
        }
    }
    if planted.is_empty() {
        return Ok(findings);
    }

    let mut graphs = Vec::new();
    for profile in &workspace.structure_profiles {
        let holds_a_case = awaited.iter().any(|(proven, ..)| {
            proven
                .profiles
                .iter()
                .any(|holder| holder.area == profile.area)
        });
        if let Some(command) = profile.builder.as_ref().filter(|_| holds_a_case) {
            let graph = graph::read_planted(workspace, profile, command, &|| planted.remove())?;
            graphs.push(graph);
        }
    }
    drop(planted);

    for (proven, case, path) in awaited {
        let reported = proven.profiles.iter().any(|profile| {
            graphs
                .iter()
                .filter(|graph| graph.area == profile.area)
                .any(|graph| {
                    verdicts::rule(profile, proven.rule, graph)
                        .iter()
                        .any(|broken| broken.file == from_root(&path))
                })
        });
        if !reported {
            findings.push(Finding::about(
                proven.rule,
                CASE_UNREPORTED,
                format!(
                    "the rule `{}` does not report its planted case `{}`, written at `{path}`. Correct the rule, its facts or the case",
                    proven.rule.id, case.source
                ),
            ));
        }
    }
    Ok(findings)
}

fn without_cases(rule: &Rule) -> String {
    let missing = match &rule.planted {
        Some(folder) => format!("its folder `{folder}` holds no file"),
        None => "it has no `planted` key".to_string(),
    };
    format!(
        "the rule `{}` is enforced and has no planted case: {missing}. Add a file that breaks the rule to the folder that `planted` names, or declare the rule `level = \"warn\"`",
        rule.id
    )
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
