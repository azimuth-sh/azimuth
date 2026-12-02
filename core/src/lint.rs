//! Lint findings: the model reads fine and disagrees with the code or with itself. Lint works
//! from source alone, so it runs no test, proves no facility and needs no build.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use std::collections::BTreeSet;

use crate::git::Entry;
use crate::markers::Marker;
use crate::project::{Project, PROJECT_FILE};
use crate::repository::{covers, RepositoryFile};
use crate::model::{Check, ContextLine, Key, KeyType, Literal, Model, Requirement, Scenario, KEY_FILE};
use unicode_normalization::UnicodeNormalization;
use crate::output;
use crate::store::WORKTREE_FOLDER;

#[derive(Debug)]
pub struct Finding {
    /// The repository whose root `file` is counted from.
    pub repository: String,
    pub kind: &'static str,
    pub file: String,
    /// `None` for a finding about a whole file.
    pub line: Option<u64>,
    pub message: String,
}

impl Finding {
    /// Under `--all` a finding names its repository.
    pub fn to_json(&self, under_all: bool) -> Value {
        let mut finding = json!({ "kind": self.kind, "file": self.file, "message": self.message });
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
}

/// The findings about the model and about the markers in source.
pub fn findings(model: &Model, project: &Project, markers: &[Marker], reach: &Reach) -> Vec<Finding> {
    let mut findings = Vec::new();
    if reach.model_linted {
        model_findings(model, project, markers, reach, &mut findings);
    }
    for marker in markers {
        if model.check(&marker.check).is_none() {
            findings.push(Finding {
                repository: marker.repository.clone(),
                kind: "unknown check",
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

fn model_findings(model: &Model, project: &Project, markers: &[Marker], reach: &Reach, findings: &mut Vec<Finding>) {
    for key in &model.keys {
        if key.components.is_empty() {
            findings.push(Finding {
                repository: String::new(),
                kind: "key without components",
                file: KEY_FILE.to_string(),
                line: None,
                message: format!("the key `{}` is listed for no component. List the components that must read it", key.name),
            });
        }
        for component in key.components.iter().filter(|component| project.component(component).is_none()) {
            findings.push(Finding {
                repository: String::new(),
                kind: "key lists undeclared component",
                file: KEY_FILE.to_string(),
                line: None,
                message: format!(
                    "the key `{}` is listed for the component `{component}`, which no [[component]] of {PROJECT_FILE} declares. Declare the component, or correct its name",
                    key.name
                ),
            });
        }
        let prefix = format!("{}.", key.name);
        for other in model.keys.iter().filter(|other| other.name.starts_with(&prefix)) {
            findings.push(Finding {
                repository: String::new(),
                kind: "key prefix",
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
                    file: heading.file.clone(),
                    line: Some(heading.line),
                    message: format!(
                        "the heading names the Requirement `{}`, which no specification.md declares. Correct the id, or declare the Requirement in specification.md",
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

    condition_findings(model, findings);
    unproved_condition_findings(model, project, findings);

    for slip in &model.slips {
        findings.push(Finding {
            repository: String::new(),
            kind: "near declaration word",
            file: slip.file.clone(),
            line: Some(slip.line),
            message: format!(
                "`{}` is close to the declaration word `{}`, so this line is read as prose. Correct the word to declare it, or reword the line",
                slip.word, slip.declaration
            ),
        });
    }

}

/// A Check whose condition states a key that none of the components its suite starts is listed
/// for. A Check with no marked test has no suite, and lint already names it for that.
fn unproved_condition_findings(model: &Model, project: &Project, findings: &mut Vec<Finding>) {
    for check in &model.checks {
        let Some(suite) = check.suite.as_ref().and_then(|declared| project.suite(&declared.name)) else {
            continue;
        };
        for key_name in model.condition_of(check).values.keys() {
            let Some(key) = model.keys.iter().find(|key| key.name == *key_name) else {
                continue;
            };
            if !suite.starts.iter().any(|started| key.components.contains(started)) {
                findings.push(Finding {
                    repository: String::new(),
                    kind: "condition no started component serves",
                    file: check.file.clone(),
                    line: Some(check.line),
                    message: format!(
                        "the Check `{}` is promised under the key `{key_name}`, and the suite `{}` starts no component that {KEY_FILE} lists for it. Add such a component to `starts` of the suite in {PROJECT_FILE}, or move the Check to a suite that starts one",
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
    Finding { repository: String::new(), kind, file: requirement.file.clone(), line: Some(line.line), message }
}

/// Files under `.azimuth/` are written by a machine for itself, so none may be tracked.
pub fn tracked_findings(repository: &str, tracked_in_worktree_folder: &[String]) -> Vec<Finding> {
    tracked_in_worktree_folder
        .iter()
        .map(|path| Finding {
            repository: repository.to_string(),
            kind: "tracked under .azimuth",
            file: path.clone(),
            line: None,
            message: format!(
                "the file is tracked by git, and everything under {WORKTREE_FOLDER}/ is written by a machine for itself. Remove it from git with `git rm --cached {path}`"
            ),
        })
        .collect()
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
