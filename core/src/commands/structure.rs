//! The `azimuth structure` commands. `guide` is what an agent reads before it writes code in an
//! area: it reads the structure profiles and starts no graph builder. `units` and `facts` print
//! what the graph builders report, and `lint` judges it against the rules.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Map, Value};

use crate::checkouts::CHECKOUTS_FILE;
use crate::git::Entry;
use crate::graph::{self, Fault, Graph};
use crate::harness::SuiteLog;
use crate::links;
use crate::markers::{self, Marker};
use crate::output::{self, status};
use crate::planted::{self, Case, Planted, Refusal};
use crate::project::{Area, Suite, PROJECT_FILE};
use crate::reading::ReadingError;
use crate::repository::{self, REPOSITORY_FILE};
use crate::source::{Disk, Source};
use crate::store::Store;
use crate::structure::{
    self, from_root, Kind, Level, Reads, Rule, StructureProfile, CORE_RULES, ROLES,
};
use crate::tree::Tree;
use crate::verdicts::{self, Broken, CodeParts};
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
            Some(profile) => {
                let library = !workspace
                    .project
                    .components
                    .iter()
                    .any(|component| component.areas.contains(&area.name));
                print_profile(profile, library);
            }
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

fn print_profile(profile: &StructureProfile, library: bool) {
    println!("# area `{}`", profile.area);
    if !profile.kinds.is_empty() {
        println!("\n## kinds\n");
        for kind in &profile.kinds {
            print_kind(kind);
        }
    }
    println!("\n## rules");
    for group in groups(profile, library) {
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
fn groups(profile: &StructureProfile, library: bool) -> Vec<Group<'_>> {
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
    for core in CORE_RULES
        .iter()
        .filter(|core| library || !core.only_library_areas)
    {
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
            "implementations": printed(&graphs, "implementations", &["unit", "interface", "interface_file", "interface_line", "interface_type", "members", "file", "line"]),
            "needs": printed(&graphs, "needs", &["unit", "kind", "address", "finder", "file", "line"]),
            "offers": printed(&graphs, "offers", &["unit", "kind", "address", "file", "line"]),
            "tests": printed(&graphs, "tests", &["unit", "file", "first_line", "last_line", "references", "needs", "unread"]),
            "facts": fact_rows(&graphs),
            "unreadable": printed(&graphs, "unreadable", &["file", "reason"]),
            "unread": printed(&graphs, "unread", &["unit", "finder", "file", "line", "reason"]),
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
const PATTERN_WITHOUT_FILE: &str = "a-reads-pattern-matches-a-file";
const READER_NO_UNIT: &str = "a-reader-is-a-unit";
const UNREAD_LINK: &str = "a-link-is-read-by-a-need-finder";
const STARTED_LIBRARY: &str = "a-started-project-lies-in-an-area-of-a-component";

impl Finding {
    fn about(rule: &Rule, id: &str, message: String) -> Finding {
        Finding::at_entry(&rule.file, rule.line, id, message)
    }

    /// A finding about the structure profile itself stops the merge wherever the profile stands.
    fn at_entry(file: &str, line: u64, id: &str, message: String) -> Finding {
        Finding {
            file: file.to_string(),
            line: Some(line),
            message,
            rule: id.to_string(),
            stops_merge: true,
        }
    }

    pub fn to_text(&self) -> String {
        let warns = if self.stops_merge {
            ""
        } else {
            " (warns only)"
        };
        match self.line {
            Some(line) => format!("{}:{line}: {}{warns}", self.file, self.message),
            None => format!("{}: {}{warns}", self.file, self.message),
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

/// How many findings structure lint has, and how many of them stop the merge, as one line.
pub fn summary(findings: &[Finding]) -> String {
    let count = findings.len();
    if count == 0 {
        return "structure lint: no finding".to_string();
    }
    let noun = if count == 1 { "finding" } else { "findings" };
    let stopping = findings
        .iter()
        .filter(|finding| finding.stops_merge)
        .count();
    let verb = if stopping == 1 { "stops" } else { "stop" };
    format!("structure lint: {count} {noun}, {stopping} {verb} the merge")
}

pub fn lint(json: bool) -> i32 {
    let (workspace, graphs) = match read_graphs(json) {
        Ok(read) => read,
        Err(status) => return status,
    };
    let Judged { findings, notes } = match judge(&workspace, &graphs) {
        Ok(judged) => judged,
        Err(Fault::Reading(errors)) => return output::reading_errors(&errors, json),
        Err(Fault::Builder(message)) => return output::could_not(&message),
    };

    if json {
        output::document(&json!({
            "format": "structure-lint-1",
            "findings": findings.iter().map(Finding::to_json).collect::<Vec<_>>(),
        }));
        for note in &notes {
            eprintln!("{note}");
        }
    } else {
        for finding in &findings {
            println!("{}", finding.to_text());
        }
        for note in &notes {
            println!("{note}");
        }
        println!("{}", summary(&findings));
    }
    if findings.iter().any(|finding| finding.stops_merge) {
        status::NOT_FINE
    } else {
        status::FINE
    }
}

/// What structure lint says: its findings, and what it could not compare, which is no finding.
pub struct Judged {
    pub findings: Vec<Finding>,
    pub notes: Vec<String>,
}

pub fn judge(workspace: &Workspace, graphs: &[Graph]) -> Result<Judged, Fault> {
    let mut findings = BTreeSet::new();
    let suites: Vec<&Suite> = workspace
        .project
        .suites_of(&workspace.repository.name)
        .collect();
    let has_reads = workspace
        .structure_profiles
        .iter()
        .any(|profile| !profile.reads.is_empty());
    let tree = if graphs.is_empty() && !has_reads {
        None
    } else {
        Some(Tree::current(&workspace.git).map_err(Fault::Builder)?)
    };
    let no_files = BTreeMap::new();
    let files = tree.as_ref().map_or(&no_files, |tree| &tree.files);
    let markers = if graphs.is_empty() {
        Vec::new()
    } else {
        markers_of(workspace, files)
    };
    let graphs: Vec<&Graph> = graphs.iter().collect();
    let areas = areas_of(&workspace.structure_profiles, &graphs);
    let links = links::between(&graphs);
    let reached = verdicts::reach_of_areas(&areas, &links, &suites);
    let components = &workspace.project.components;
    let reaching = verdicts::components_reaching(&areas, components);
    for (position, (&(profile, graph), reached)) in areas.iter().zip(&reached).enumerate() {
        findings.extend(
            verdicts::core_rules(profile, graph, reached, &areas)
                .into_iter()
                .chain(verdicts::markers_outside_tests(graph, &markers))
                .map(|(rule, broken)| in_code(profile, rule.id, Level::Enforced, broken)),
        );
        let link_rows = verdicts::link_rows(&areas, &links, &reaching, position);
        if graph.component.is_none() {
            findings.extend(
                verdicts::undeclared_sides(&link_rows, components)
                    .into_iter()
                    .map(|broken| {
                        in_code(
                            profile,
                            verdicts::UNDECLARED_SIDE_ID,
                            Level::Enforced,
                            broken,
                        )
                    }),
            );
        }
        for rule in &profile.rules {
            findings.extend(
                verdicts::rule(profile, rule, graph, &link_rows)
                    .into_iter()
                    .map(|broken| in_code(profile, &rule.id, rule.level, broken)),
            );
        }
    }
    findings.extend(graphs.iter().flat_map(|graph| started_libraries(graph)));
    findings.extend(judge_reads(workspace, &graphs, files));
    let (unread, notes) = judge_harness_log(workspace, &areas, &suites, &markers)?;
    findings.extend(unread);
    findings.extend(prove(workspace, &graphs)?);
    Ok(Judged {
        findings: findings.into_iter().collect(),
        notes,
    })
}

/// The links of the harness log that no need finder read, and one note for each suite that gave no
/// log.
fn judge_harness_log(
    workspace: &Workspace,
    areas: &[verdicts::Area],
    suites: &[&Suite],
    markers: &[Marker],
) -> Result<(Vec<Finding>, Vec<String>), Fault> {
    let mut findings = Vec::new();
    let mut notes = Vec::new();
    if areas.is_empty() {
        return Ok((findings, notes));
    }
    let common = workspace.git.common_dir().map_err(Fault::Builder)?;
    let records = Store::new(workspace.git.root(), &common).read();
    // A failed builder ends structure lint before this, so no area has failed here.
    let read = graph::Read::default();
    let parts = CodeParts::new(
        &workspace.project,
        &workspace.repository,
        &workspace.structure_profiles,
        &read,
        areas,
    );
    let disk = Disk {
        root: workspace.git.root(),
    };
    for &suite in suites.iter().filter(|suite| parts.reads(suite)) {
        let log = SuiteLog::of(suite, &workspace.model.checks, markers, &records);
        if log.is_missing() {
            notes.push(format!(
                "suite `{}`: no harness log arrived, so the links that its tests reach are not compared with the needs",
                suite.name
            ));
        }
        let unread = parts.unread_links(suite, &log.checks, &|path| disk.read_text(path));
        findings.extend(unread.into_iter().map(|unread| {
            let kind = &unread.link.kind;
            let has_finder = workspace
                .structure_profiles
                .iter()
                .any(|profile| profile.needs.iter().any(|need| need.link_kind == *kind));
            let remedy = if has_finder {
                "Make a `[[need]]` entry read the call".to_string()
            } else {
                format!("No `[[need]]` entry has the kind `{kind}`, so add a need finder of that kind")
            };
            Finding {
                stops_merge: parts.is_managed(&unread.at),
                message: format!(
                    "the test `{}` reached the {kind} link `{}`, which no need finder read from the test or the code it reaches, so its Checks do not narrow. {remedy}",
                    unread.test, unread.link.address
                ),
                line: Some(unread.at.2),
                file: unread.at.1,
                rule: UNREAD_LINK.to_string(),
            }
        }));
    }
    Ok((findings, notes))
}

/// The projects that the wiring starts from a library area. Several builders may read one AppHost,
/// so the message names nothing of the area whose graph reports the project.
fn started_libraries(graph: &Graph) -> impl Iterator<Item = Finding> + '_ {
    graph.entries("library_projects").iter().map(|entry| {
        let folder = entry["folder"]
            .as_str()
            .map(|folder| format!(" in the folder `{folder}`"))
            .unwrap_or_default();
        let message = format!(
            "the AppHost starts the project `{}`{folder}, which lies in a library area. A project that runs is a component: list its area in the `areas` of a component, or do not start it",
            entry["project"].as_str().unwrap_or_default()
        );
        Finding::at_entry(
            entry["file"].as_str().unwrap_or_default(),
            entry["line"].as_u64().unwrap_or(1),
            STARTED_LIBRARY,
            message,
        )
    })
}

/// Each graph with the structure profile of its area.
pub fn areas_of<'w>(profiles: &'w [StructureProfile], graphs: &[&'w Graph]) -> Vec<verdicts::Area<'w>> {
    graphs
        .iter()
        .map(|&graph| {
            let profile = profiles
                .iter()
                .find(|profile| profile.area == graph.area)
                .expect("a graph is read for a structure profile");
            (profile, graph)
        })
        .collect()
}

/// A concern file may be included by several structure profiles, so a reader of one of its entries
/// may be a unit of any of them. With no graph builder, nothing names the units.
fn judge_reads(
    workspace: &Workspace,
    graphs: &[&Graph],
    files: &BTreeMap<String, Entry>,
) -> Vec<Finding> {
    let mut entries: BTreeMap<(&str, u64), (&Reads, Vec<&StructureProfile>)> = BTreeMap::new();
    for profile in &workspace.structure_profiles {
        for reads in &profile.reads {
            entries
                .entry((&reads.file, reads.line))
                .or_insert_with(|| (reads, Vec::new()))
                .1
                .push(profile);
        }
    }
    let mut findings = Vec::new();
    for (reads, profiles) in entries.into_values() {
        if !files.keys().any(|file| verdicts::glob(&reads.files, file)) {
            let message = format!(
                "the `[[reads]]` pattern `{}` matches no file of the repository. Write the pattern from the root of the repository, or remove the entry",
                reads.files
            );
            findings.push(Finding::at_entry(
                &reads.file,
                reads.line,
                PATTERN_WITHOUT_FILE,
                message,
            ));
        }
        let mut read = graphs
            .iter()
            .filter(|graph| profiles.iter().any(|profile| profile.area == graph.area))
            .peekable();
        let named = |graph: &&Graph| {
            graph
                .entries("units")
                .iter()
                .any(|unit| unit["name"] == reads.by.as_str())
        };
        if read.peek().is_some() && !read.any(named) {
            let message = format!(
                "the `[[reads]]` reader `{}` is no unit. Write under `by` the name of a unit as `azimuth structure units` prints it, or remove the entry",
                reads.by
            );
            findings.push(Finding::at_entry(
                &reads.file,
                reads.line,
                READER_NO_UNIT,
                message,
            ));
        }
    }
    findings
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
fn markers_of(workspace: &Workspace, files: &BTreeMap<String, Entry>) -> Vec<Marker> {
    let disk = Disk {
        root: workspace.git.root(),
    };
    markers::scan(&disk, &workspace.project, &workspace.repository.name, files)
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
/// them. Returns what is wrong with the proof of a rule. `graphs` are those of the tree without the
/// cases.
fn prove(workspace: &Workspace, graphs: &[&Graph]) -> Result<Vec<Finding>, Fault> {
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

    let mut planted_graphs = Vec::new();
    for profile in &workspace.structure_profiles {
        let holds_a_case = awaited.iter().any(|(proven, ..)| {
            proven
                .profiles
                .iter()
                .any(|holder| holder.area == profile.area)
        });
        if let Some(command) = profile.builder.as_ref().filter(|_| holds_a_case) {
            let graph = graph::read_planted(workspace, profile, command, &|| planted.remove())?;
            planted_graphs.push(graph);
        }
    }
    drop(planted);

    // A link rule also needs the offers of the areas that hold no case.
    let with_cases: Vec<&Graph> = graphs
        .iter()
        .map(|&graph| {
            planted_graphs
                .iter()
                .find(|planted| planted.area == graph.area)
                .unwrap_or(graph)
        })
        .collect();
    let areas = areas_of(&workspace.structure_profiles, &with_cases);
    let links = links::between(&with_cases);
    let reaching = verdicts::components_reaching(&areas, &workspace.project.components);

    for (proven, case, path) in awaited {
        let reported = proven.profiles.iter().any(|profile| {
            areas
                .iter()
                .enumerate()
                .filter(|(_, (_, graph))| graph.area == profile.area)
                .any(|(position, &(_, graph))| {
                    let link_rows = verdicts::link_rows(&areas, &links, &reaching, position);
                    verdicts::rule(profile, proven.rule, graph, &link_rows)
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
                &[
                    "from",
                    "to",
                    "to_file",
                    "to_line",
                    "member",
                    "in_property",
                    "file",
                    "line",
                ],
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
        let mut line = format!("{} -> {}", shown(&reference["from"]), referred(reference));
        if registers(reference) {
            line.push_str(", registers an offer");
        }
        if let Some(property) = reference["in_property"].as_str() {
            line.push_str(&format!(", in property {property}"));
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
            let interface_type = shown(&implementation["interface_type"]);
            let interface = match implementation["interface_file"].as_str() {
                Some(file) if implementation["interface"].is_null() => {
                    let line = shown(&implementation["interface_line"]);
                    format!("{file}:{line} ({interface_type})")
                }
                // An interface outside the repository is known by its type alone.
                _ if implementation["interface"].is_null() => interface_type,
                _ => format!("{} ({interface_type})", shown(&implementation["interface"])),
            };
            format!(
                "{} implements {interface}: {}, at {}",
                shown(&implementation["unit"]),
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
    print_section("tests", graph.entries("tests"), |test| {
        let mut lines = format!(
            "{}: {}:{}-{}",
            shown(&test["unit"]),
            shown(&test["file"]),
            shown(&test["first_line"]),
            shown(&test["last_line"])
        );
        for reference in test["references"].as_array().into_iter().flatten() {
            lines.push_str(&format!("\n  {}", referred(reference)));
        }
        lines
    });
    print_section("unreadable", graph.entries("unreadable"), |file| {
        format!("{}: {}", shown(&file["file"]), shown(&file["reason"]))
    });
    print_section("unread", graph.entries("unread"), |call| {
        let finder = call["finder"]
            .as_str()
            .map(|finder| format!(", picked out by {finder}"))
            .unwrap_or_default();
        format!(
            "{}: {}, in {}{finder}",
            written_at(call),
            shown(&call["reason"]),
            shown(&call["unit"])
        )
    });
}

/// The unit or the place that a reference leads to, with its member.
fn referred(reference: &Value) -> String {
    let to = match reference["to_file"].as_str() {
        Some(file) if reference["to"].is_null() => {
            format!("{file}:{}", shown(&reference["to_line"]))
        }
        _ => shown(&reference["to"]),
    };
    match reference["member"].as_str() {
        Some(member) => format!("{to}, member {member}"),
        None => to,
    }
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
