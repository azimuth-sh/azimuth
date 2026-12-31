//! Lint findings: the model reads fine and disagrees with the code or with itself. Lint works
//! from source alone, so it runs no test, proves no facility and needs no build.

use std::collections::{BTreeMap, VecDeque};

use serde_json::{json, Value};

use std::collections::BTreeSet;

use crate::git::Entry;
use crate::markers::Marker;
use crate::project::{normalize_folder, Project, Suite, PROJECT_FILE};
use crate::proposals::{self, CHANGES_FOLDER, INITIATIVES_FOLDER};
use crate::repository::{covers, RepositoryFile};
use crate::source::Source;
use crate::model::{marks, Check, ContextLine, FolderKind, Home, Key, KeyType, LineWord, Literal, Model, RealizationLine, Requirement, Scenario, StrayPlace, KEY_FILE, MECHANISMS_FOLDER};
use unicode_normalization::UnicodeNormalization;
use crate::output;
use crate::store::WORKTREE_FOLDER;
use crate::structure::StructureProfile;
use crate::model::PATTERNS_FOLDER;

#[derive(Debug)]
pub struct Finding {
    /// The repository whose root `file` is counted from.
    pub repository: String,
    pub kind: &'static str,
    pub file: String,
    /// `None` for a finding about a whole file.
    pub line: Option<u64>,
    pub message: String,
    pub stops_merge: bool,
}

impl Finding {
    /// Under `--all` a finding names its repository.
    pub fn to_json(&self, under_all: bool) -> Value {
        let mut finding = json!({ "kind": self.kind, "file": self.file, "message": self.message, "stops_merge": self.stops_merge });
        output::set_present(&mut finding, "line", self.line);
        if under_all {
            finding["repository"] = json!(self.repository);
        }
        finding
    }

    /// Under `--all` the text names the repository before a finding of another repository.
    pub fn to_text(&self, own_repository: Option<&str>) -> String {
        let place = match self.line {
            Some(line) => format!("{}:{line}", self.file),
            None => self.file.clone(),
        };
        match own_repository {
            Some(own) if own != self.repository => format!("{}: {place}: {}", self.repository, self.message),
            _ => format!("{place}: {}", self.message),
        }
    }
}

/// What a lint reaches: which repositories it reads decides which findings it can state.
pub struct Reach<'a> {
    pub model_repository: &'a str,
    /// Whether the files of the model repository are linted, so findings about the model count.
    pub model_linted: bool,
    /// Whether every repository that declares a suite is read, so a Check that no marker names
    /// is known to have none.
    pub every_suite_read: bool,
    /// A `Unit:` line can be matched only against the files of a repository that is read.
    pub repositories: &'a [ReadRepository<'a>],
    /// The structure profiles of the areas of those repositories.
    pub structure_profiles: &'a [&'a StructureProfile],
}

pub struct ReadRepository<'a> {
    pub name: &'a str,
    pub mounts: &'a RepositoryFile,
    pub files: &'a BTreeMap<String, Entry>,
}

/// The findings about the model and about the markers in source.
pub fn findings(model: &Model, project: &Project, markers: &[Marker], reach: &Reach) -> Vec<Finding> {
    let mut findings = Vec::new();
    if reach.model_linted {
        model_findings(model, project, markers, reach, &mut findings);
    }
    side_findings(project, reach, &mut findings);
    loads_findings(project, reach, &mut findings);
    for marker in markers {
        if model.check(&marker.check).is_none() {
            findings.push(Finding {
                repository: marker.repository.clone(),
                kind: "unknown check",
                stops_merge: true,
                file: marker.file.clone(),
                line: Some(marker.line),
                message: format!(
                    "the marker names the Check `{}`, which no verification.md declares. Correct the id in the marker, or declare the Check under its Scenario",
                    marker.check
                ),
            });
        }
    }
    for finding in &mut findings {
        if finding.repository.is_empty() {
            finding.repository = reach.model_repository.to_string();
        }
    }
    findings
}

/// A suite is judged when the repository of its area is read.
fn loads_findings(project: &Project, reach: &Reach, findings: &mut Vec<Finding>) {
    for repository in reach.repositories {
        for suite in project.suites_of(repository.name) {
            for entry in suite.loads.iter().filter(|entry| {
                !repository
                    .files
                    .keys()
                    .any(|file| Suite::loads_entry_names(entry, file))
            }) {
                findings.push(Finding {
                    repository: String::new(),
                    kind: "suite loads no file",
                    stops_merge: true,
                    file: PROJECT_FILE.to_string(),
                    line: None,
                    message: format!(
                        "the suite `{}` names `{entry}` under `loads`, and no file of the repository `{}` matches it. Correct the entry, or remove it",
                        suite.name, repository.name
                    ),
                });
            }
        }
    }
}

/// Stated only when every area of the component is read, because a profile of an unread area may
/// publish the side.
fn side_findings(project: &Project, reach: &Reach, findings: &mut Vec<Finding>) {
    let is_read = |name: &String| project.area(name).is_some_and(|area| reach.repositories.iter().any(|repository| repository.name == area.repository));
    for component in project.components.iter().filter(|component| component.areas.iter().all(is_read)) {
        let reading: Vec<&&StructureProfile> = reach.structure_profiles.iter().filter(|profile| component.areas.contains(&profile.area)).collect();
        if reading.is_empty() {
            continue;
        }
        for side in component.sides.iter().filter(|side| !reading.iter().any(|profile| profile.sides.contains(*side))) {
            let files: Vec<String> = reading.iter().map(|profile| format!("`{}`", profile.files[0])).collect();
            findings.push(Finding {
                repository: String::new(),
                kind: "side no structure profile publishes",
                stops_merge: true,
                file: PROJECT_FILE.to_string(),
                line: None,
                message: format!(
                    "the component `{}` lists `{side}` in `sides`, and no kind of the structure profile that reads it, {}, declares `side = \"{side}\"`. Declare the side on a kind, or remove it from `sides`",
                    component.name,
                    files.join(" and ")
                ),
            });
        }
    }
}

fn model_findings(model: &Model, project: &Project, markers: &[Marker], reach: &Reach, findings: &mut Vec<Finding>) {
    for key in &model.keys {
        if key.components.is_empty() {
            findings.push(Finding {
                repository: String::new(),
                kind: "key without components",
                stops_merge: true,
                file: KEY_FILE.to_string(),
                line: None,
                message: format!("the key `{}` is listed for no component. List the components that must read it", key.name),
            });
        }
        for component in key.components.iter().filter(|component| project.component(component).is_none()) {
            findings.push(Finding {
                repository: String::new(),
                kind: "key lists undeclared component",
                stops_merge: true,
                file: KEY_FILE.to_string(),
                line: None,
                message: format!(
                    "the key `{}` is listed for the component `{component}`, which no [[component]] of {PROJECT_FILE} declares. Declare the component, or correct its name",
                    key.name
                ),
            });
        }
        let none_reports = key.components.iter().all(|name| project.component(name).is_some_and(|component| component.report.is_none()));
        if !key.components.is_empty() && none_reports {
            findings.push(Finding {
                repository: String::new(),
                kind: "key no component can apply",
                stops_merge: true,
                file: KEY_FILE.to_string(),
                line: None,
                message: format!(
                    "the key `{}` is listed only for components that declare no `report`, so no launch can apply it. List a component that declares a `report`, give one of these a `report` in {PROJECT_FILE}, or remove the key",
                    key.name
                ),
            });
        }
        let prefix = format!("{}.", key.name);
        for other in model.keys.iter().filter(|other| other.name.starts_with(&prefix)) {
            findings.push(Finding {
                repository: String::new(),
                kind: "key prefix",
                stops_merge: true,
                file: KEY_FILE.to_string(),
                line: None,
                message: format!("the key `{}` begins `{}` at a segment boundary. Rename one so neither key begins the other", key.name, other.name),
            });
        }
    }

    for suite in &project.suites {
        for component in suite.starts.iter().filter(|component| project.component(component).is_none()) {
            findings.push(Finding {
                repository: String::new(),
                kind: "suite starts undeclared component",
                stops_merge: true,
                file: PROJECT_FILE.to_string(),
                line: None,
                message: format!(
                    "the suite `{}` starts the component `{component}`, which no [[component]] declares. Declare the component, or correct its name",
                    suite.name
                ),
            });
        }
    }

    for marker in markers {
        let Some(declared) = model.check(&marker.check).and_then(|check| check.suite.as_ref()) else {
            continue;
        };
        if marker.suite != declared.name {
            findings.push(Finding {
                repository: marker.repository.clone(),
                kind: "marker in another suite",
                stops_merge: true,
                file: marker.file.clone(),
                line: Some(marker.line),
                message: format!(
                    "the marker names the Check `{}`, and the marker is in the suite `{}` while the Check declares `Suite: {}`. A Check belongs to the suite its `Suite:` names; move the test to that suite, or correct the `Suite:` line",
                    marker.check, marker.suite, declared.name
                ),
            });
        }
    }
    if reach.every_suite_read {
        for check in &model.checks {
            let Some(declared) = &check.suite else {
                continue;
            };
            if !markers.iter().any(|marker| marker.check == check.id && marker.suite == declared.name) {
                findings.push(Finding {
                    repository: String::new(),
                    kind: "no marked test",
                    stops_merge: true,
                    file: check.file.clone(),
                    line: Some(check.line),
                    message: format!(
                        "the Check `{}` has no marked test in its suite `{}`. Mark the test that proves it with the marker form of that suite, or remove the Check",
                        check.id, declared.name
                    ),
                });
            }
        }
    }

    for heading in &model.verification_headings {
        let Some(requirement) = model.requirement(&heading.requirement) else {
            if heading.scenario.is_none() {
                findings.push(Finding {
                    repository: String::new(),
                    kind: "unknown requirement",
                    stops_merge: true,
                    file: heading.file.clone(),
                    line: Some(heading.line),
                    message: format!(
                        "the heading names the Requirement `{}`, which no intent.md declares. Correct the id, or declare the Requirement in intent.md",
                        heading.requirement
                    ),
                });
            }
            continue;
        };
        if let Some(scenario) = &heading.scenario {
            if !requirement.has_scenario(scenario) {
                findings.push(Finding {
                    repository: String::new(),
                    kind: "unknown scenario",
                    stops_merge: true,
                    file: heading.file.clone(),
                    line: Some(heading.line),
                    message: format!(
                        "the heading names the Scenario `{scenario}`, which the Requirement `{}` does not declare in {}. Correct the id, or declare the Scenario there",
                        requirement.id, requirement.file
                    ),
                });
            }
        }
    }

    for requirement in model
        .requirements
        .iter()
        .filter(|requirement| requirement.evidence.checks)
    {
        for scenario in &requirement.scenarios {
            if model
                .checks_of(&requirement.id, &scenario.id)
                .next()
                .is_some()
            {
                continue;
            }
            findings.push(Finding {
                repository: String::new(),
                kind: "scenario without check",
                stops_merge: true,
                file: requirement.file.clone(),
                // The line of a pattern's Scenario is in another file, so the use's heading stands for it.
                line: Some(if scenario.from_pattern { requirement.line } else { scenario.line }),
                message: format!(
                    "the Scenario `{}` of the Requirement `{}` has no Check, and `Checks: required` applies to the Requirement. Declare a Check for the Scenario in verification.md",
                    scenario.id, requirement.id
                ),
            });
        }
    }

    reason_findings(model, findings);
    condition_findings(model, findings);
    unproved_condition_findings(model, project, findings);
    pattern_findings(model, project, findings);
    root_findings(model, findings);
    realization_findings(model, project, reach, findings);
    mechanism_cycle_findings(model, findings);
    named_unit_findings(model, findings);
    unreviewed_mechanism_findings(model, findings);

    for slip in &model.slips {
        findings.push(Finding {
            repository: String::new(),
            kind: "near declaration word",
            stops_merge: true,
            file: slip.file.clone(),
            line: Some(slip.line),
            message: format!(
                "`{}` is close to the declaration word `{}`, so this line is read as prose. Correct the word to declare it, or reword the line",
                slip.word, slip.declaration
            ),
        });
    }

}

fn reason_findings(model: &Model, findings: &mut Vec<Finding>) {
    // A use of an unknown pattern is not assembled, so whether it has a reason is not known yet.
    let assembled = model.requirements.iter().filter(|requirement| requirement.pattern.is_none() || model.pattern_used_by(requirement).is_some());
    let patterns = model.patterns.iter().map(|pattern| &pattern.requirement);
    for requirement in assembled.chain(patterns).filter(|requirement| requirement.reasons.is_empty()) {
        findings.push(line_finding(
            "requirement without reason",
            &requirement.file,
            requirement.line,
            format!(
                "the Requirement `{}` has no `Reason:` line. Write `Reason: <why the system must do this>` under its statement",
                requirement.id
            ),
        ));
    }
    for stray in &model.stray_reasons {
        let (kind, message) = match stray.place {
            StrayPlace::Scenario => (
                "reason under scenario",
                "a Scenario has no `Reason:` line, because a reason belongs to the whole Requirement. Move the line under the heading of its Requirement, above the first Scenario",
            ),
            StrayPlace::OutsideIntent => (
                "reason outside intent",
                "`Reason:` has a meaning only under a Requirement in intent.md. Move the line there, or reword it",
            ),
        };
        findings.push(line_finding(kind, &stray.file, stray.line, message.to_string()));
    }
}

/// A Check whose condition states a key that no component its suite starts is both listed for and
/// able to report. A Check with no marked test has no suite, and lint already names it for that.
fn unproved_condition_findings(model: &Model, project: &Project, findings: &mut Vec<Finding>) {
    for check in &model.checks {
        let Some(suite) = check.suite.as_ref().and_then(|declared| project.suite(&declared.name)) else {
            continue;
        };
        for key_name in model.condition_of(check).values.keys() {
            let Some(key) = model.keys.iter().find(|key| key.name == *key_name) else {
                continue;
            };
            if !suite.starts.iter().any(|started| key.components.contains(started) && project.reporting_component(started).is_some()) {
                findings.push(Finding {
                    repository: String::new(),
                    kind: "condition no started component serves",
                    stops_merge: true,
                    file: check.file.clone(),
                    line: Some(check.line),
                    message: format!(
                        "the Check `{}` is promised under the key `{key_name}`, and the suite `{}` starts no component with a `report` that {KEY_FILE} lists for it. Add such a component to `starts` of the suite in {PROJECT_FILE}, or move the Check to a suite that starts one",
                        check.id, suite.name
                    ),
                });
            }
        }
    }
}

fn condition_findings(model: &Model, findings: &mut Vec<Finding>) {
    for requirement in &model.requirements {
        heading_findings(model, requirement, &requirement.context, "Requirement", &requirement.id, findings);
        for scenario in &requirement.scenarios {
            heading_findings(model, requirement, &scenario.context, "Scenario", &scenario.id, findings);
            for line in &scenario.context {
                findings.extend(override_finding(requirement, scenario, line));
            }
        }
    }
}

/// What makes the condition of a Check faulty, as lint words it. A Check whose condition is
/// faulty is not run under it, because no launch can be said to apply it.
pub fn condition_faults(model: &Model, check: &Check) -> Vec<String> {
    let Some(requirement) = model.requirement(&check.requirement) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    heading_findings(model, requirement, &requirement.context, "Requirement", &requirement.id, &mut found);
    if let Some(scenario) = requirement.scenarios.iter().find(|scenario| scenario.id == check.scenario) {
        heading_findings(model, requirement, &scenario.context, "Scenario", &scenario.id, &mut found);
        for line in &scenario.context {
            found.extend(override_finding(requirement, scenario, line));
        }
    }
    found.into_iter().map(|finding| finding.message).collect()
}

fn override_finding(requirement: &Requirement, scenario: &Scenario, line: &ContextLine) -> Option<Finding> {
    let inherited = requirement.context.iter().find(|inherited| inherited.key == line.key)?;
    if inherited.value.normalized() == line.value.normalized() {
        return None;
    }
    Some(condition_finding(
        "condition overrides inherited key",
        requirement,
        line,
        format!(
            "the Scenario `{}` gives `{}` the value {}, and its Requirement `{}` states {} on line {}. A Scenario keeps an inherited key's value; give the behavior its own Scenario under a Requirement that does not state the key",
            scenario.id,
            line.key,
            line.value.normalized(),
            requirement.id,
            inherited.value.normalized(),
            inherited.line
        ),
    ))
}

/// The lines of one heading against the key declarations and against each other.
fn heading_findings(model: &Model, requirement: &Requirement, lines: &[ContextLine], word: &str, id: &str, findings: &mut Vec<Finding>) {
    for (index, line) in lines.iter().enumerate() {
        match model.keys.iter().find(|key| key.name == line.key) {
            None => findings.push(condition_finding(
                "condition on undeclared key",
                requirement,
                line,
                format!("the {word} `{id}` states the key `{}`, which {} does not declare. Declare the key there, or correct its name", line.key, KEY_FILE),
            )),
            Some(key) => {
                if let Some(message) = disagreement_with(key, &line.value) {
                    let kind = if matches!(&key.kind, KeyType::OneOf(_)) && matches!(line.value, Literal::Text(_)) {
                        "condition value not listed"
                    } else {
                        "condition of the wrong type"
                    };
                    findings.push(condition_finding(kind, requirement, line, format!("the {word} `{id}` states `{}`: {message}", line.key)));
                }
            }
        }
        if let Some(first) = lines[..index].iter().find(|first| first.key == line.key && first.value.normalized() != line.value.normalized()) {
            findings.push(condition_finding(
                "contradicting conditions",
                requirement,
                line,
                format!(
                    "the {word} `{id}` states `{}` as {} here and as {} on line {}. One heading states one value of a key; keep the one that holds",
                    line.key,
                    line.value.normalized(),
                    first.value.normalized(),
                    first.line
                ),
            ));
        }
    }
}

fn disagreement_with(key: &Key, value: &Literal) -> Option<String> {
    let declared = match &key.kind {
        KeyType::Boolean => "a boolean",
        KeyType::Number => "a number",
        KeyType::OneOf(_) => "a one-of value",
    };
    let fits = matches!((&key.kind, value), (KeyType::Boolean, Literal::Boolean(_)) | (KeyType::Number, Literal::Number(_)) | (KeyType::OneOf(_), Literal::Text(_)));
    if !fits {
        return Some(format!("the key is {declared}, and {} is not. Write the value as the key's type", value.normalized()));
    }
    if let (KeyType::OneOf(values), Literal::Text(text)) = (&key.kind, value) {
        if !values.iter().any(|listed| listed.nfc().eq(text.chars())) {
            return Some(format!("{} is not one of the values {KEY_FILE} lists for the key. Write a listed value, or list this one", value.normalized()));
        }
    }
    None
}

fn condition_finding(kind: &'static str, requirement: &Requirement, line: &ContextLine, message: String) -> Finding {
    Finding { repository: String::new(), kind, file: requirement.file.clone(), line: Some(line.line), message, stops_merge: true }
}

/// Files under `.azimuth/` are written by a machine for itself, so none may be tracked.
pub fn tracked_findings(repository: &str, tracked_in_worktree_folder: &[String]) -> Vec<Finding> {
    tracked_in_worktree_folder
        .iter()
        .map(|path| Finding {
            repository: repository.to_string(),
            kind: "tracked under .azimuth",
            stops_merge: true,
            file: path.clone(),
            line: None,
            message: format!(
                "the file is tracked by git, and everything under {WORKTREE_FOLDER}/ is written by a machine for itself. Remove it from git with `git rm --cached {path}`"
            ),
        })
        .collect()
}

/// A copy in the sources of an open change or child initiative that differs from its origin, and
/// a path in the Sources part of an open proposal that names no file.
pub fn proposal_findings(
    repository: &str,
    source: &dyn Source,
    files: &BTreeMap<String, Entry>,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    for change in proposals::open_changes(files) {
        let folder = format!("{CHANGES_FOLDER}/{change}");
        let proposal_file = format!("{folder}/proposal.md");
        if let Some(proposal) = source.read_text(&proposal_file) {
            for named in proposals::named_paths(&proposal)
                .into_iter()
                .filter(|named| source.read(&format!("{folder}/{}", named.path)).is_none())
            {
                findings.push(Finding {
                    repository: repository.to_string(),
                    kind: "proposal source names no file",
                    stops_merge: true,
                    file: proposal_file.clone(),
                    line: Some(named.line),
                    message: format!(
                        "the Sources part names `{}`, and {folder}/ holds no such file. Copy the file there, or correct the path, which is read from the change folder",
                        named.path
                    ),
                });
            }
        }
        let initiatives = proposals::initiatives_listing(source, files, change);
        copy_findings(repository, source, files, &folder, &initiatives, &mut findings);
    }
    let mut parents_of: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (parent, children) in proposals::child_rows(source, files) {
        for child in children.into_keys() {
            let folder = format!("{INITIATIVES_FOLDER}/{parent}");
            parents_of.entry(child).or_default().push(folder);
        }
    }
    for (child, parents) in &parents_of {
        let folder = format!("{INITIATIVES_FOLDER}/{child}");
        let parents: Vec<&str> = parents.iter().map(String::as_str).collect();
        copy_findings(repository, source, files, &folder, &parents, &mut findings);
    }
    findings
}

/// The copies in a folder's sources that differ from the file under the same path in every one
/// of the initiatives that holds it.
fn copy_findings(
    repository: &str,
    source: &dyn Source,
    files: &BTreeMap<String, Entry>,
    folder: &str,
    initiatives: &[&str],
    findings: &mut Vec<Finding>,
) {
    let sources = format!("{folder}/sources/");
    // The initiative changes after a change starts, so the change's copy of it is a record and has
    // no origin. A child keeps no such copy.
    let initiative_copy = folder
        .starts_with(CHANGES_FOLDER)
        .then(|| format!("{sources}initiative.md"));
    for copy in files
        .keys()
        .filter(|path| path.starts_with(&sources) && Some(*path) != initiative_copy.as_ref())
    {
        let path = &copy[folder.len() + 1..];
        let origins: Vec<(String, Vec<u8>)> = initiatives
            .iter()
            .filter_map(|initiative| {
                let origin = format!("{initiative}/{path}");
                source.read(&origin).map(|bytes| (origin, bytes))
            })
            .collect();
        // A snapshot that no initiative holds has no origin.
        let Some((origin, _)) = origins.first() else {
            continue;
        };
        let held = source.read(copy);
        if origins
            .iter()
            .any(|(_, bytes)| Some(bytes) == held.as_ref())
        {
            continue;
        }
        findings.push(Finding {
            repository: repository.to_string(),
            kind: "copy differs from its origin",
            stops_merge: true,
            file: copy.clone(),
            line: None,
            message: format!(
                "the copy differs from its origin {origin}. A copy is the whole file, unchanged: copy the origin again, or give a changed snapshot a name of its own"
            ),
        });
    }
}

/// A cycle of open initiatives through the rows of their maps, and a child initiative or a change
/// that rows in two of those maps name. Each is at the row in the map of the initiative whose name
/// sorts first.
pub fn initiative_findings(
    repository: &str,
    source: &dyn Source,
    files: &BTreeMap<String, Entry>,
) -> Vec<Finding> {
    let rows = proposals::child_rows(source, files);
    let map_of = |initiative: &str| format!("{INITIATIVES_FOLDER}/{initiative}/map.md");
    let finding = |kind, initiative: &str, line, message| Finding {
        repository: repository.to_string(),
        ..line_finding(kind, &map_of(initiative), line, message)
    };
    let mut findings = Vec::new();
    for start in rows.keys() {
        for cycle in cycles_from(&rows, start) {
            let next = cycle.get(1).unwrap_or(&cycle[0]);
            findings.push(finding(
                "initiative cycle",
                start,
                rows[start][*next],
                format!(
                    "rows `initiative <name>` of maps form a cycle: {} → {start}. Remove one of these rows",
                    cycle.join(" → ")
                ),
            ));
        }
    }
    let mut parents_of: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (parent, children) in &rows {
        for child in children.keys() {
            parents_of.entry(child).or_default().push(parent);
        }
    }
    for (child, parents) in parents_of.into_iter().filter(|(_, parents)| parents.len() > 1) {
        let maps: Vec<String> = parents.iter().map(|parent| map_of(parent)).collect();
        findings.push(finding(
            "child in two maps",
            parents[0],
            rows[parents[0]][child],
            format!(
                "rows of {} name the child initiative `{child}`, and a child has one parent. Keep one of these rows",
                maps.join(", ")
            ),
        ));
    }
    for (change, initiatives) in proposals::open_change_rows(source, files) {
        let Some((first, line)) = initiatives.first_key_value().filter(|_| initiatives.len() > 1) else {
            continue;
        };
        let maps: Vec<String> = initiatives.keys().map(|initiative| map_of(initiative)).collect();
        findings.push(finding(
            "change in two maps",
            first,
            *line,
            format!(
                "rows of {} list the change `{change}`, and a change copies from one initiative. Keep one of these rows",
                maps.join(", ")
            ),
        ));
    }
    findings
}

/// The cycles whose first name by sort is `start`, each as its initiatives from `start` in the
/// order of the rows. Only names after `start` are walked, so each cycle is found once.
fn cycles_from<'m>(rows: &'m BTreeMap<String, BTreeMap<String, u64>>, start: &'m str) -> Vec<Vec<&'m str>> {
    let mut cycles = Vec::new();
    let mut ways = vec![vec![start]];
    while let Some(way) = ways.pop() {
        for child in rows.get(way[way.len() - 1]).into_iter().flat_map(BTreeMap::keys) {
            if child == start {
                cycles.push(way.clone());
            } else if child.as_str() > start && !way.contains(&child.as_str()) {
                let mut longer = way.clone();
                longer.push(child);
                ways.push(longer);
            }
        }
    }
    cycles
}

/// A file of the repository under no mount, and a mount that matches no file. A folder in which
/// no file is placed is one finding, so a new folder is named once.
pub fn placement_findings(repository: &str, files: &BTreeMap<String, Entry>, mounts: &RepositoryFile) -> Vec<Finding> {
    let mut findings = Vec::new();
    // For every folder: how many files lie under it and how many of those are placed.
    let mut folders: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let mut unplaced: Vec<&str> = Vec::new();
    for path in files.keys() {
        let placed = mounts.mount_of(path).is_some();
        if !placed {
            unplaced.push(path);
        }
        for (index, _) in path.match_indices('/') {
            let counts = folders.entry(&path[..index]).or_default();
            counts.0 += 1;
            counts.1 += usize::from(placed);
        }
    }
    let mut reported: BTreeSet<&str> = BTreeSet::new();
    for path in unplaced {
        let top = path
            .match_indices('/')
            .map(|(index, _)| &path[..index])
            .find(|folder| folders[folder].1 == 0)
            .unwrap_or(path);
        if reported.insert(top) {
            let noun = if top == path { "file" } else { "folder" };
            let shown = if top == path { top.to_string() } else { format!("{top}/") };
            findings.push(Finding {
                repository: repository.to_string(),
                kind: "file in no area",
                stops_merge: true,
                file: top.to_string(),
                line: None,
                message: format!(
                    "the {noun} `{shown}` is in no area of {repository}. Add it to the mounts of an area in azimuth/repository.toml"
                ),
            });
        }
    }
    for area in &mounts.areas {
        for mount in &area.mounts {
            if !files.keys().any(|path| covers(mount, path)) {
                findings.push(Finding {
                    repository: repository.to_string(),
                    kind: "mount matches no file",
                    stops_merge: true,
                    file: mount.clone(),
                    line: Some(area.line),
                    message: format!(
                        "the area `{}` mounts `{mount}`, which matches no file in {repository}. Remove the mount from azimuth/repository.toml, or add the files",
                        area.name
                    ),
                });
            }
        }
    }
    findings
}

/// A Requirement whose review is required and that has no root. A pattern's roots do not reach
/// its uses, and its own Requirement needs one in the pattern's folder.
fn root_findings(model: &Model, findings: &mut Vec<Finding>) {
    let requirements = model.requirements.iter().map(|requirement| (requirement, Home::Folder(requirement.folder.clone())));
    let patterns = model.patterns.iter().map(|pattern| (&pattern.requirement, Home::Pattern(pattern.folder.clone())));
    for (requirement, home) in requirements.chain(patterns) {
        if requirement.evidence.reviewers.is_none() || model.has_root(&home, &requirement.id) {
            continue;
        }
        if holds_only_mechanism_lines(model, &home, &requirement.id) {
            findings.push(Finding {
                repository: String::new(),
                kind: "only mechanism lines",
                stops_merge: true,
                file: requirement.file.clone(),
                line: Some(requirement.line),
                message: format!(
                    "the entry of the Requirement `{}` holds only `Mechanism:` lines, and `Review: required` applies to it. A `Mechanism:` line is no root: the mechanism is reviewed on its own, so this reviewer has no place to start. Add a `Unit:` line under the heading for the code that relies on the mechanism",
                    requirement.id
                ),
            });
            continue;
        }
        let (folder, shared) = match &home {
            Home::Folder(folder) if folder.kind == FolderKind::Mechanism => (folder.location(), ", or in its shared part"),
            Home::Folder(folder) => (folder.location(), ""),
            Home::Pattern(folder) => (folder.clone(), ""),
        };
        findings.push(Finding {
            repository: String::new(),
            kind: "no root",
            stops_merge: true,
            file: requirement.file.clone(),
            line: Some(requirement.line),
            message: format!(
                "the Requirement `{}` has no root, and `Review: required` applies to it, so its reviewer has no place to start. Add a `Unit:` line under its heading in {folder}/realization.md{shared}",
                requirement.id
            ),
        });
    }
}

fn realization_findings(model: &Model, project: &Project, reach: &Reach, findings: &mut Vec<Finding>) {
    for realization in &model.realizations {
        let file = realization.file.as_str();
        let only_choices = matches!(&realization.home, Home::Folder(folder) if folder.kind == FolderKind::Capability);
        for line in &realization.shared {
            if only_choices {
                findings.push(line_finding(
                    "line in a shared part",
                    file,
                    line.line,
                    format!(
                        "the `{}:` line stands in the shared part of a capability's realization.md, which holds only choices. Move it under the heading of each Requirement it belongs to, or make a mechanism of the code they share",
                        line.word.as_str()
                    ),
                ));
            } else {
                findings.extend(code_line_finding(project, reach, file, line));
                findings.extend(named_findings(model, project, file, line));
            }
        }
        for entry in &realization.entries {
            if model.requirement(&entry.requirement).is_none() && model.pattern_of_requirement(&entry.requirement).is_none() {
                findings.push(line_finding(
                    "unknown requirement",
                    file,
                    entry.line,
                    format!(
                        "the heading names the Requirement `{}`, which no intent.md declares. Correct the id, or declare the Requirement in intent.md",
                        entry.requirement
                    ),
                ));
            }
            for line in &entry.lines {
                findings.extend(code_line_finding(project, reach, file, line));
                findings.extend(named_findings(model, project, file, line));
            }
        }
    }
}

/// What is wrong with a `Unit:` or `Kind:` line. No line is matched against the units of a
/// structure profile, so a line can name files and folders only.
fn code_line_finding(project: &Project, reach: &Reach, file: &str, line: &RealizationLine) -> Option<Finding> {
    let kind_without_profile = || {
        let message = "this line names a kind, and the area has no structure profile. Use a `file` or `folder` unit.";
        line_finding("kind without a structure profile", file, line.line, message.to_string())
    };
    match line.word {
        LineWord::Unit => {}
        LineWord::Kind => return Some(kind_without_profile()),
        _ => return None,
    }
    let unmatched = |message: String| Some(line_finding("unit matches nothing", file, line.line, message));
    let Some((kind, name, area)) = written_unit(&line.value) else {
        return unmatched(format!("`Unit: {}` names no unit of an area. Write `Unit: <kind> <name>, in <area>`", line.value));
    };
    if kind != "file" && kind != "folder" {
        return Some(kind_without_profile());
    }
    let Some(declared) = project.area(area) else {
        return unmatched(format!("`Unit: {kind} {name}` names the area `{area}`, which no [[area]] of {PROJECT_FILE} declares. Correct the area, or declare it"));
    };
    let repository = reach.repositories.iter().find(|repository| repository.name == declared.repository)?;
    let path = normalize_folder(name);
    let mounts = repository.mounts.area(area).map_or(&[][..], |mounted| mounted.mounts.as_slice());
    let in_area = mounts.iter().any(|mount| covers(mount, &path));
    let exists = if kind == "file" {
        repository.files.contains_key(&path)
    } else {
        repository.files.keys().any(|held| *held != path && covers(&path, held))
    };
    if in_area && exists {
        return None;
    }
    unmatched(format!(
        "`Unit: {kind} {name}` matches no {kind} of the area `{area}`. Write the path from the root of the repository {}, inside a mount of the area",
        repository.name
    ))
}

/// The kind, name and area of the value of a `Unit:` line.
pub(crate) fn written_unit(value: &str) -> Option<(&str, &str, &str)> {
    let (unit, area) = value.rsplit_once(", in ")?;
    let (kind, name) = unit.trim().split_once([' ', '\t'])?;
    Some((kind, name.trim(), area.trim()))
}

/// What a `Mechanism:` or `Link:` line names that the model or the project file does not hold.
/// Whether code bears a line out takes the facts of a graph builder, which lint does not start.
fn named_findings(model: &Model, project: &Project, file: &str, line: &RealizationLine) -> Vec<Finding> {
    match line.word {
        LineWord::Mechanism if !model.mechanisms.contains(&line.value) => vec![line_finding(
            "unknown mechanism",
            file,
            line.line,
            format!(
                "`Mechanism: {}` names no mechanism. Write the path of its folder under {MECHANISMS_FOLDER}/, or add the mechanism there",
                line.value
            ),
        )],
        LineWord::Link => link_end_findings(project, file, line),
        _ => Vec::new(),
    }
}

/// The ends follow the last comma, because the address has the form of its link kind.
fn link_end_findings(project: &Project, file: &str, line: &RealizationLine) -> Vec<Finding> {
    let Some((from, to)) = line.value.rsplit_once(',').and_then(|(_, ends)| ends.split_once(" to ")) else {
        return Vec::new();
    };
    let finding = |end: &str| {
        let end = end.trim();
        let (name, side) = match end.strip_suffix(')').and_then(|end| end.split_once('(')) {
            Some((name, side)) => (name.trim(), Some(side.trim())),
            None => (end, None),
        };
        let Some(component) = project.component(name) else {
            return Some(line_finding(
                "link end names no component",
                file,
                line.line,
                format!(
                    "this `Link:` line has an end in the component `{name}`, which no [[component]] of {PROJECT_FILE} declares. Declare the component, or correct its name"
                ),
            ));
        };
        let side = side.filter(|side| !component.sides.iter().any(|declared| declared == side))?;
        Some(line_finding(
            "link end names no side",
            file,
            line.line,
            format!(
                "this `Link:` line names the side `{side}` of the component `{name}`, which its `sides` in {PROJECT_FILE} does not list. Correct the side, or list it"
            ),
        ))
    };
    [from, to].into_iter().filter_map(finding).collect()
}

/// The lines of the Requirement's entry in the `realization.md` of its own folder.
fn entry_lines<'m>(model: &'m Model, home: &'m Home, requirement: &'m str) -> impl Iterator<Item = (&'m str, &'m RealizationLine)> {
    model.realizations.iter().filter(move |realization| realization.home == *home).flat_map(move |realization| {
        let entries = realization.entries.iter().filter(move |entry| entry.requirement == requirement);
        entries.flat_map(|entry| &entry.lines).map(|line| (realization.file.as_str(), line))
    })
}

fn holds_only_mechanism_lines(model: &Model, home: &Home, requirement: &str) -> bool {
    let mut lines = entry_lines(model, home, requirement).peekable();
    lines.peek().is_some() && lines.all(|(_, line)| line.word == LineWord::Mechanism)
}

/// The lines of a mechanism's `realization.md`, its shared part first.
fn mechanism_lines<'m>(model: &'m Model, mechanism: &'m str) -> impl Iterator<Item = (&'m str, &'m RealizationLine)> {
    model
        .realizations
        .iter()
        .filter(move |realization| {
            matches!(&realization.home, Home::Folder(folder) if folder.kind == FolderKind::Mechanism && folder.path == mechanism)
        })
        .flat_map(|realization| {
            let entries = realization.entries.iter().flat_map(|entry| &entry.lines);
            realization.shared.iter().chain(entries).map(|line| (realization.file.as_str(), line))
        })
}

/// One finding per cycle, at the line by which its first mechanism in path order enters it. A
/// mechanism of a reported cycle starts no search, so overlapping cycles show one at a time.
fn mechanism_cycle_findings(model: &Model, findings: &mut Vec<Finding>) {
    let mut reported: BTreeSet<&str> = BTreeSet::new();
    for start in &model.mechanisms {
        if reported.contains(start.as_str()) {
            continue;
        }
        let Some((file, line, cycle)) = shortest_cycle(model, start) else {
            continue;
        };
        findings.push(line_finding(
            "mechanism cycle",
            file,
            line,
            format!("`Mechanism:` lines form a cycle: {} → {start}. Remove one of these lines", cycle.join(" → ")),
        ));
        reported.extend(cycle);
    }
}

/// The mechanisms of a shortest way from `start` back to itself, with the file and line of its
/// first step.
fn shortest_cycle<'m>(model: &'m Model, start: &'m str) -> Option<(&'m str, u64, Vec<&'m str>)> {
    let named = |mechanism: &'m str| {
        mechanism_lines(model, mechanism).filter(|(_, line)| line.word == LineWord::Mechanism)
    };
    let mut ways: VecDeque<(&str, u64, Vec<&str>)> =
        named(start).map(|(file, line)| (file, line.line, vec![start, line.value.as_str()])).collect();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    while let Some((file, first, mut way)) = ways.pop_front() {
        let last = way[way.len() - 1];
        if last == start {
            way.pop();
            return Some((file, first, way));
        }
        if !seen.insert(last) {
            continue;
        }
        for (_, line) in named(last) {
            let mut longer = way.clone();
            longer.push(line.value.as_str());
            ways.push_back((file, first, longer));
        }
    }
    None
}

/// A `Unit:` line of an entry that a mechanism of the same entry already names, which would watch
/// the unit twice and have it reviewed twice.
fn named_unit_findings(model: &Model, findings: &mut Vec<Finding>) {
    let unit = |line: &RealizationLine| {
        let (kind, name, area) = written_unit(&line.value).filter(|_| line.word == LineWord::Unit)?;
        Some((kind.to_string(), normalize_folder(name), area.to_string()))
    };
    for realization in &model.realizations {
        for entry in &realization.entries {
            for mechanism in entry.lines.iter().filter(|line| line.word == LineWord::Mechanism) {
                for line in &entry.lines {
                    let Some(own) = unit(line) else {
                        continue;
                    };
                    if mechanism_lines(model, &mechanism.value).any(|(_, theirs)| unit(theirs).as_ref() == Some(&own)) {
                        findings.push(line_finding(
                            "unit a mechanism names",
                            &realization.file,
                            line.line,
                            format!(
                                "the mechanism `{}`, which this entry names, already names `Unit: {}`. Remove this line: the unit is watched and reviewed at the mechanism",
                                mechanism.value, line.value
                            ),
                        ));
                    }
                }
            }
        }
    }
}

/// A reviewed Requirement that relies on a mechanism none of whose Requirements is reviewed. The
/// shared part of a mechanism names mechanisms for each of its Requirements.
fn unreviewed_mechanism_findings(model: &Model, findings: &mut Vec<Finding>) {
    let reviewed = |mechanism: &str| {
        model.requirements.iter().any(|requirement| {
            requirement.folder.kind == FolderKind::Mechanism
                && requirement.folder.path == mechanism
                && requirement.evidence.reviewers.is_some()
        })
    };
    let requirements = model.requirements.iter().map(|requirement| (requirement, Home::Folder(requirement.folder.clone())));
    let patterns = model.patterns.iter().map(|pattern| (&pattern.requirement, Home::Pattern(pattern.folder.clone())));
    for (requirement, home) in requirements.chain(patterns) {
        if requirement.evidence.reviewers.is_none() {
            continue;
        }
        let shared = model
            .realizations
            .iter()
            .filter(|realization| {
                realization.home == home && matches!(&home, Home::Folder(folder) if folder.kind == FolderKind::Mechanism)
            })
            .flat_map(|realization| realization.shared.iter().map(|line| (realization.file.as_str(), line)));
        let mut checked: BTreeSet<&str> = BTreeSet::new();
        for (file, line) in shared.chain(entry_lines(model, &home, &requirement.id)) {
            let name = line.value.as_str();
            let unreviewed = line.word == LineWord::Mechanism
                && checked.insert(name)
                && model.mechanisms.iter().any(|mechanism| mechanism == name)
                && !reviewed(name);
            if unreviewed {
                findings.push(line_finding(
                    "mechanism without review",
                    file,
                    line.line,
                    format!(
                        "`Review: required` applies to the Requirement `{}`, which names the mechanism `{name}`, and no Requirement of that mechanism requires a review. Add `Review: required` to {MECHANISMS_FOLDER}/{name}/verification.md",
                        requirement.id
                    ),
                ));
            }
        }
    }
}

fn line_finding(kind: &'static str, file: &str, line: u64, message: String) -> Finding {
    Finding { repository: String::new(), kind, file: file.to_string(), line: Some(line), message, stops_merge: true }
}

/// A use against its pattern, and a pattern's text against its own terms.
fn pattern_findings(model: &Model, project: &Project, findings: &mut Vec<Finding>) {
    for requirement in &model.requirements {
        let Some(used) = &requirement.pattern else {
            continue;
        };
        let Some(pattern) = model.pattern_used_by(requirement) else {
            findings.push(line_finding(
                "unknown pattern",
                &requirement.file,
                used.line,
                format!(
                    "the Requirement `{}` names the pattern `{}`, which is no folder with an intent.md under {PATTERNS_FOLDER}/. A pattern is named by its last folder name; correct the name, or add the pattern",
                    requirement.id, used.name
                ),
            ));
            continue;
        };
        if let (Some(own), Some(asked)) = (&requirement.own_review, pattern.requirement.evidence.reviewers) {
            if own.reviewers < asked {
                let noun = if own.reviewers == 1 { "reviewer" } else { "reviewers" };
                findings.push(line_finding(
                    "declaration below its pattern",
                    &own.file,
                    own.line,
                    format!(
                        "the `Review:` line of the Requirement `{}` asks for {} {noun}, and its pattern `{}` asks for {asked}. A use may raise what its pattern declares and may not lower it, so the review still asks for {asked} reviewers. Write `Review: required, {asked} reviewers`, or remove the line",
                        requirement.id, own.reviewers, pattern.name
                    ),
                ));
            }
        }
        for term in pattern.terms.iter().filter(|term| !requirement.fills.iter().any(|fill| fill.term == term.name)) {
            findings.push(line_finding(
                "term unfilled",
                &requirement.file,
                used.line,
                format!(
                    "the Requirement `{}` uses the pattern `{}` and leaves its term `{}` unfilled. Write `Fill: {}. <what it is here>` under the heading",
                    requirement.id, pattern.name, term.name, term.name
                ),
            ));
        }
        for fill in requirement.fills.iter().filter(|fill| !pattern.terms.iter().any(|term| term.name == fill.term)) {
            findings.push(line_finding(
                "filling for no term",
                &requirement.file,
                fill.line,
                format!(
                    "the Requirement `{}` fills `{}`, and the pattern `{}` has no such term. Remove the line, or correct the term to one of the pattern's `Term:` lines",
                    requirement.id, fill.term, pattern.name
                ),
            ));
        }
    }

    for check in model.checks.iter().filter(|check| check.pattern.is_some()) {
        let Some(suite) = check.suite.as_ref().and_then(|declared| project.suite(&declared.name)) else {
            continue;
        };
        if suite.about.as_deref().is_none_or(|about| about.trim().is_empty()) {
            findings.push(line_finding(
                "no door said",
                &check.file,
                check.line,
                format!(
                    "the Check `{}` has no prose and takes the claim of its pattern, which names no door, and its suite `{}` has no `about` to say one. Add `about` to the suite in {PROJECT_FILE}, or write the claim of the Check",
                    check.id, suite.name
                ),
            ));
        }
    }

    for (index, pattern) in model.patterns.iter().enumerate() {
        if let Some(first) = model.patterns[..index].iter().find(|first| first.name == pattern.name) {
            findings.push(line_finding(
                "two patterns with one name",
                &pattern.file,
                1,
                format!("the pattern `{}` is also the folder {}. A pattern's name is its last folder name and is unique in the project; rename one folder", pattern.name, first.folder),
            ));
        }
        let requirement = &pattern.requirement;
        let mut marked_in_text: BTreeSet<String> = BTreeSet::new();
        let mut marked_anywhere: BTreeSet<String> = BTreeSet::new();
        let mut blocks: Vec<(&str, u64, &[String], bool)> = vec![(pattern.file.as_str(), requirement.line, requirement.text.as_slice(), true)];
        blocks.extend(requirement.scenarios.iter().map(|scenario| (pattern.file.as_str(), scenario.line, scenario.text.as_slice(), true)));
        blocks.extend(pattern.claims.iter().map(|claim| (claim.file.as_str(), claim.line, claim.lines.as_slice(), false)));
        for (file, heading, lines, in_text) in blocks {
            for (offset, text) in lines.iter().enumerate() {
                for mark in marks(text) {
                    marked_anywhere.insert(mark.word.clone());
                    if in_text {
                        marked_in_text.insert(mark.word.clone());
                    }
                    if !pattern.terms.iter().any(|term| term.name == mark.word) {
                        findings.push(line_finding(
                            "mark names no term",
                            file,
                            heading + 1 + offset as u64,
                            format!(
                                "the word `{}` is marked in italics, and the pattern `{}` has no term of that spelling. A marked word must match a term exactly: add `Term: {}. <definition>`, or remove the asterisks",
                                mark.word, pattern.name, mark.word
                            ),
                        ));
                    }
                }
            }
        }
        for term in pattern.terms.iter().filter(|term| !marked_in_text.contains(&term.name)) {
            let only_claims = marked_anywhere.contains(&term.name);
            let reason = if only_claims { "only its claims mark it, and a claim is not the promise" } else { "nothing marks it" };
            findings.push(line_finding(
                "term never marked",
                &pattern.file,
                term.line,
                format!(
                    "the term `{}` of the pattern `{}` is never marked in its statement or Scenarios: {reason}. Mark it as `*{}*` where the promise uses it, or remove the term",
                    term.name, pattern.name, term.name
                ),
            ));
        }
    }
}
