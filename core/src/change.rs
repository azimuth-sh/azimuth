//! What a change did to the model, and its class, computed from what differs between two trees:
//! the common ancestor with the target, and the working tree. The preview builds nothing, so it
//! knows declarations and marker lines and never test names.

use std::collections::{BTreeMap, BTreeSet};

use crate::git::Entry;
use crate::markers::Marker;
use crate::model::{Model, Pattern, CAPABILITIES_FOLDER, KEY_FILE, MECHANISMS_FOLDER, PATTERNS_FOLDER};
use crate::project::{Project, PROJECT_FILE};
use crate::repository::REPOSITORY_FILE;
use crate::skills;
use crate::structure::StructureProfile;

/// One side of the comparison.
pub struct Side<'a> {
    /// The repository whose files these are, so only its suites hold a path of them.
    pub repository: &'a str,
    pub files: &'a BTreeMap<String, Entry>,
    /// `None` when the project file of that tree cannot be read.
    pub project: Option<&'a Project>,
    pub model: &'a Model,
    pub markers: &'a [Marker],
    pub structure_profiles: &'a [StructureProfile],
}

#[derive(Default)]
pub struct Lists {
    pub added: Vec<String>,
    pub changed: Vec<String>,
    pub removed: Vec<String>,
}

pub struct Change {
    pub class: char,
    pub class_reasons: Vec<String>,
    pub requirements: Lists,
    pub scenarios: Lists,
    pub checks: Lists,
    pub markers_removed: usize,
    pub not_compared: Vec<String>,
    pub rigor_lowered: Vec<Lowered>,
    pub suites_moved: Vec<SuiteMoved>,
    pub patterns: Lists,
    /// The uses a changed pattern reaches.
    pub uses_reached: Vec<Reached>,
    /// The Checks with prose of their own under a Scenario whose claim the pattern changed.
    pub checks_with_own_claim: Vec<String>,
}

/// A use that a changed pattern reaches.
pub struct Reached {
    pub pattern: String,
    pub requirement: String,
}

/// A Check that kept its id and named another suite. The core cannot rank suites, so it is not
/// rigor lowered; the review or a person judges it.
pub struct SuiteMoved {
    pub check: String,
    pub from: String,
    pub to: String,
}

/// One rigor declaration that the change removed from a Requirement or a Check it kept.
pub struct Lowered {
    /// `reuse`, `checks`, `review`, `reviewers` or `focus`.
    pub kind: &'static str,
    /// `check` or `requirement`.
    pub subject: &'static str,
    pub id: String,
}

/// `judged_by_code` says which files the graph builders make part of the judge.
pub fn compare(before: &Side, after: &Side, judged_by_code: &dyn Fn(&str) -> bool) -> Change {
    let differing = crate::tree::differing_paths(before.files, after.files);
    let marked_files: BTreeSet<&str> = before.markers.iter().chain(after.markers).map(|marker| marker.file.as_str()).collect();

    let requirements = requirement_lists(before.model, after.model);
    let scenarios = scenario_lists(before.model, after.model);
    let checks = check_lists(before.model, after.model);
    let markers_removed = markers_removed(before, after);
    let rigor_lowered = rigor_lowered(before.model, after.model);
    let suites_moved = suites_moved(before.model, after.model);
    let patterns = pattern_lists(before, after);
    let uses_reached = uses_reached(after.model, &patterns.changed);
    let checks_with_own_claim = checks_with_own_claim(before.model, after.model, &patterns.changed);

    let mut class = differing
        .iter()
        .map(|path| {
            let class = file_class(path, &marked_files, before, after);
            if judged_by_code(path) { class.max('C') } else { class }
        })
        .max()
        .unwrap_or('A');
    // Removing proof and loosening rigor are changes of intent, whatever file they sit in.
    if !checks.removed.is_empty() || markers_removed > 0 || !rigor_lowered.is_empty() {
        class = 'D';
    }

    let not_compared = differing.iter().filter(|path| before.files.contains_key(*path) && marked_files.contains(path.as_str())).cloned().collect();
    let class_reasons = differing
        .iter()
        .filter(|path| path.as_str() == KEY_FILE || path.as_str() == REPOSITORY_FILE || (path.as_str() == PROJECT_FILE && topology_changed(before.project, after.project)))
        .cloned()
        .collect();
    Change {
        class,
        class_reasons,
        requirements,
        scenarios,
        checks,
        markers_removed,
        not_compared,
        rigor_lowered,
        suites_moved,
        patterns,
        uses_reached,
        checks_with_own_claim,
    }
}

/// Whether the components or the `starts` of the suites differ. A project that cannot be read
/// counts as one with none.
fn topology_changed(before: Option<&Project>, after: Option<&Project>) -> bool {
    type Topology<'p> = (Vec<(&'p String, &'p Vec<String>, &'p Option<String>, &'p Vec<String>)>, BTreeMap<&'p String, &'p Vec<String>>);
    fn topology(project: Option<&Project>) -> Topology<'_> {
        let Some(project) = project else {
            return Default::default();
        };
        let components = project.components.iter().map(|component| (&component.name, &component.areas, &component.report, &component.sides)).collect();
        let starts = project.suites.iter().map(|suite| (&suite.name, &suite.starts)).collect();
        (components, starts)
    }
    topology(before) != topology(after)
}

/// The declarations that Requirements and Checks present on both sides lost. A Requirement or a
/// Check removed whole is on its removed list instead. What a Requirement requires is compared
/// from every level, so a declaration that moved and still applies lowers nothing. A pattern's
/// Requirement counts too: its declarations stand in a file that is not class D by its path.
fn rigor_lowered(before: &Model, after: &Model) -> Vec<Lowered> {
    let mut lowered = Vec::new();
    let requirements = after
        .requirements
        .iter()
        .filter_map(|requirement| Some((before.requirement(&requirement.id)?, requirement)));
    let patterns = after.patterns.iter().filter_map(|pattern| {
        Some((
            &before
                .pattern_of_requirement(&pattern.requirement.id)?
                .requirement,
            &pattern.requirement,
        ))
    });
    for (old, requirement) in requirements.chain(patterns) {
        let (had, has) = (&old.evidence, &requirement.evidence);
        let review = match (had.reviewers, has.reviewers) {
            (Some(_), None) => Some("review"),
            (Some(had), Some(has)) if has < had => Some("reviewers"),
            _ => None,
        };
        // A question has no id, so only the count tells a removed one from a reworded one.
        let focus = (has.focus.len() < had.focus.len()).then_some("focus");
        for kind in (had.checks && !has.checks)
            .then_some("checks")
            .into_iter()
            .chain(review)
            .chain(focus)
        {
            lowered.push(Lowered {
                kind,
                subject: "requirement",
                id: requirement.id.clone(),
            });
        }
    }
    for check in &after.checks {
        if check.reuse.is_none() && before.check(&check.id).is_some_and(|old| old.reuse.is_some()) {
            lowered.push(Lowered { kind: "reuse", subject: "check", id: check.id.clone() });
        }
    }
    lowered
}

fn suites_moved(before: &Model, after: &Model) -> Vec<SuiteMoved> {
    let mut moved = Vec::new();
    for check in &after.checks {
        let (Some(new), Some(old)) = (&check.suite, before.check(&check.id).and_then(|old| old.suite.as_ref())) else {
            continue;
        };
        if old.name != new.name {
            moved.push(SuiteMoved { check: check.id.clone(), from: old.name.clone(), to: new.name.clone() });
        }
    }
    moved
}

/// The class of one changed file comes from where it is, and a doubt counts as the judge.
fn file_class(path: &str, marked_files: &BTreeSet<&str>, before: &Side, after: &Side) -> char {
    let in_model = [CAPABILITIES_FOLDER, MECHANISMS_FOLDER, PATTERNS_FOLDER].into_iter().any(|root| path.strip_prefix(root).is_some_and(|rest| rest.starts_with('/')));
    let name = path.rsplit('/').next().unwrap_or(path);
    if path == PROJECT_FILE || path == REPOSITORY_FILE || path == KEY_FILE || (in_model && name == "intent.md") || skills::is_installed_path(path) {
        return 'D';
    }
    let in_a_suite = [before, after]
        .into_iter()
        .filter_map(|side| side.project.map(|project| (project, side.repository)))
        .any(|(project, repository)| project.suites_of(repository).any(|suite| suite.contains(path)));
    let judges_structure = [before, after].into_iter().flat_map(|side| side.structure_profiles).any(|profile| profile.judges(path));
    if (in_model && name == "verification.md") || marked_files.contains(path) || in_a_suite || judges_structure {
        return 'C';
    }
    if in_model && name == "realization.md" {
        return 'B';
    }
    'A'
}

/// Text compared without the blank lines at its ends, which carry no meaning.
fn content(lines: &[String]) -> &[String] {
    let start = lines.iter().position(|line| !line.trim().is_empty()).unwrap_or(lines.len());
    let end = lines.iter().rposition(|line| !line.trim().is_empty()).map_or(start, |end| end + 1);
    &lines[start..end]
}

pub fn requirement_lists(before: &Model, after: &Model) -> Lists {
    let mut lists = Lists::default();
    for requirement in &after.requirements {
        match before.requirement(&requirement.id) {
            None => lists.added.push(requirement.id.clone()),
            Some(old) => {
                let same = content(&old.text) == content(&requirement.text)
                    && old.folder == requirement.folder
                    && old.evidence == requirement.evidence;
                if !same {
                    lists.changed.push(requirement.id.clone());
                }
            }
        }
    }
    for requirement in &before.requirements {
        if after.requirement(&requirement.id).is_none() {
            lists.removed.push(requirement.id.clone());
        }
    }
    lists
}

fn scenarios_of(model: &Model) -> BTreeMap<String, &[String]> {
    let mut scenarios = BTreeMap::new();
    for requirement in &model.requirements {
        for scenario in requirement.scenarios.iter().filter(|scenario| !scenario.from_pattern) {
            scenarios.insert(format!("{}/{}", requirement.id, scenario.id), content(&scenario.text));
        }
    }
    scenarios
}

pub fn scenario_lists(before: &Model, after: &Model) -> Lists {
    let (old, new) = (scenarios_of(before), scenarios_of(after));
    let mut lists = Lists::default();
    for (id, text) in &new {
        match old.get(id) {
            None => lists.added.push(id.clone()),
            Some(old_text) if old_text != text => lists.changed.push(id.clone()),
            Some(_) => {}
        }
    }
    lists.removed = old.keys().filter(|id| !new.contains_key(*id)).cloned().collect();
    lists
}

fn check_lists(before: &Model, after: &Model) -> Lists {
    let mut lists = Lists::default();
    for check in &after.checks {
        match before.check(&check.id) {
            None => lists.added.push(check.id.clone()),
            Some(old) => {
                let same = old.claim == check.claim
                    && old.requirement == check.requirement
                    && old.scenario == check.scenario
                    && old.suite.as_ref().map(|suite| &suite.name) == check.suite.as_ref().map(|suite| &suite.name)
                    && old.reuse.as_ref().map(|reuse| (reuse.value, &reuse.reason)) == check.reuse.as_ref().map(|reuse| (reuse.value, &reuse.reason));
                if !same {
                    lists.changed.push(check.id.clone());
                }
            }
        }
    }
    lists.removed = before.checks.iter().filter(|check| after.check(&check.id).is_none()).map(|check| check.id.clone()).collect();
    lists
}

/// The marker lines that the Checks still declared lost against the target. A removed Check is
/// listed as removed instead.
fn markers_removed(before: &Side, after: &Side) -> usize {
    let count = |markers: &[Marker], id: &str| markers.iter().filter(|marker| marker.check == id).count();
    after
        .model
        .checks
        .iter()
        .map(|check| count(before.markers, &check.id).saturating_sub(count(after.markers, &check.id)))
        .sum()
}

/// A pattern's files by their place in its folder, so that moving the folder changes nothing.
fn files_of(side: &Side, pattern: &Pattern) -> BTreeMap<String, String> {
    let prefix = format!("{}/", pattern.folder);
    side.files.iter().filter_map(|(path, entry)| path.strip_prefix(&prefix).map(|rest| (rest.to_string(), entry.id.clone()))).collect()
}

/// Patterns by name. A pattern is changed when any file of its folder differs, so an edit of
/// two of its files names it once.
pub fn pattern_lists(before: &Side, after: &Side) -> Lists {
    let mut lists = Lists::default();
    for pattern in &after.model.patterns {
        match before.model.pattern(&pattern.name) {
            None => lists.added.push(pattern.name.clone()),
            Some(old) if files_of(before, old) != files_of(after, pattern) => lists.changed.push(pattern.name.clone()),
            Some(_) => {}
        }
    }
    lists.removed = before.model.patterns.iter().filter(|pattern| after.model.pattern(&pattern.name).is_none()).map(|pattern| pattern.name.clone()).collect();
    lists
}

fn uses_reached(after: &Model, changed: &[String]) -> Vec<Reached> {
    after
        .requirements
        .iter()
        .filter_map(|requirement| {
            let pattern = after.pattern_used_by(requirement).filter(|pattern| changed.contains(&pattern.name))?;
            Some(Reached { pattern: pattern.name.clone(), requirement: requirement.id.clone() })
        })
        .collect()
}

fn claim_of(pattern: &Pattern, scenario: &str) -> Option<String> {
    pattern.claims.iter().find(|claim| claim.scenario == scenario).map(|claim| claim.text()).filter(|text| !text.is_empty())
}

/// The Checks with prose of their own under a Scenario of a changed pattern whose claim changed.
/// Their own claim did not change, so only this list says that the promise under them did.
fn checks_with_own_claim(before: &Model, after: &Model, changed: &[String]) -> Vec<String> {
    let mut own = Vec::new();
    for name in changed {
        let (Some(old), Some(new)) = (before.pattern(name), after.pattern(name)) else {
            continue;
        };
        let moved: Vec<&str> = new
            .requirement
            .scenarios
            .iter()
            .filter(|scenario| claim_of(old, &scenario.id) != claim_of(new, &scenario.id))
            .map(|scenario| scenario.id.as_str())
            .collect();
        for used in after.uses_of(new) {
            for check in after.checks.iter().filter(|check| check.requirement == used.id && check.pattern.is_none() && !check.claim.is_empty()) {
                if moved.contains(&check.scenario.as_str()) && used.scenarios.iter().any(|scenario| scenario.from_pattern && scenario.id == check.scenario) {
                    own.push(check.id.clone());
                }
            }
        }
    }
    own
}
