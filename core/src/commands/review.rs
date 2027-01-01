//! `azimuth review brief` prints what a round of a review reads and judges, and `azimuth review
//! record` records one. Neither starts a test.

use serde_json::{json, Value};

use crate::commands::sync;
use crate::lint::written_unit;
use crate::output::{self, status};
use crate::model::{LineWord, Requirement};
use crate::review::record::{self, Input, Reviewer};
use crate::review::{watch, Builds, Holds, Reading, Units, Watched};
use crate::store::Store;
use crate::workspace::Workspace;

/// The four questions of the code part, then the question of the Checks part.
const QUESTIONS: [&str; 5] = [
    "Are the roots complete?",
    "Does the code follow each choice?",
    "Does the code do anything the Requirement does not ask for?",
    "Does the code do what each Scenario says?",
    "Are the Checks, their controls and their Challenges adequate for the Requirement?",
];

/// No round is recorded yet, so each brief is of a first round, which reads all it watches.
const ROUND: u64 = 1;

const LABEL_COLUMN: usize = 36;

/// The Requirement of the id, or the status that ends a command which needs one with a review.
fn reviewed<'w>(workspace: &'w Workspace, id: &str, to: &str) -> Result<&'w Requirement, i32> {
    let Some(requirement) = workspace.model.requirement(id) else {
        if workspace.model.pattern_of_requirement(id).is_some() {
            return Err(output::could_not(&format!("`{id}` is the Requirement of a pattern, and each use of the pattern has its own review")));
        }
        return Err(output::could_not(&format!("no Requirement has the id `{id}`")));
    };
    if requirement.evidence.reviewers.is_none() {
        return Err(output::could_not(&format!("no review is required of `{id}`, so there is none to {to}. `Review: required` in its verification.md asks for one")));
    }
    Ok(requirement)
}

pub fn brief(id: &str, reviewer: Option<&str>, json: bool) -> i32 {
    let workspace = match output::open_workspace(json) {
        Ok(workspace) => workspace,
        Err(status) => return status,
    };
    output::warn_on_other_version(&workspace);
    let requirement = match reviewed(&workspace, id, "brief") {
        Ok(requirement) => requirement,
        Err(status) => return status,
    };
    let watched = match Reading::new(&workspace).watched(requirement, &mut Builds::default()) {
        Ok(watched) => watched,
        Err(stopped) => return output::fault(stopped.fault, json),
    };
    let focus = &requirement.evidence.focus;
    if json {
        let mut document = json!({
            "format": "review-brief-1",
            "requirement": id,
            "round": ROUND,
            "watches": parts(&watched),
            "read": watched.files().into_iter().map(|file| json!({ "file": file, "why": ["changed"] })).collect::<Vec<_>>(),
            "questions": QUESTIONS,
            "focus": focus,
            "rules": watched.rules.iter().map(|rule| json!({ "id": rule.id, "says": rule.says, "reviewer_guide": rule.reviewer_guide })).collect::<Vec<_>>(),
        });
        output::set_present(&mut document, "reviewer", reviewer);
        output::document(&document);
    } else {
        print!("{}", text(id, &watched, focus));
    }
    status::FINE
}

/// One entry for each part. A part with nothing in it holds only its name.
fn parts(watched: &Watched) -> Vec<Value> {
    let part = |name: &str, key: &str, items: Vec<Value>| {
        let mut entry = json!({ "part": name });
        if !items.is_empty() {
            entry[key] = items.into();
        }
        entry
    };
    let units_of = |units: &Units| units.iter().map(|((area, unit), files)| json!({ "area": area, "unit": unit, "files": files })).collect();
    watched
        .parts()
        .into_iter()
        .map(|(name, holds)| match holds {
            Holds::Sections(sections) => {
                let items = sections
                    .iter()
                    .map(|section| json!({ "file": section.file, "first_line": section.lines.first, "last_line": section.lines.last }))
                    .collect();
                part(name, "sections", items)
            }
            Holds::Owned(units, files) => {
                let mut owned = part(name, "units", units_of(units));
                if !files.is_empty() {
                    owned["files"] = json!(files);
                }
                owned
            }
            Holds::Membership(units) | Holds::Units(units) => part(name, "units", units_of(units)),
            Holds::Searches(searches) => {
                let items = searches.iter().map(|searched| json!({ "search": searched.search, "result": searched.result })).collect();
                part(name, "searches", items)
            }
            Holds::Files(files) => part(name, "files", files.iter().map(|file| json!(file)).collect()),
        })
        .collect()
}

fn text(id: &str, watched: &Watched, focus: &[String]) -> String {
    let mut text = format!("review of {id}, round {ROUND}\nwatches\n");
    let mut row = |name: &str, holds: &str| text.push_str(&format!("  {name:<LABEL_COLUMN$} {holds}\n"));
    for (sections, holds) in [
        (&watched.requirement, "the Requirement and its Scenarios"),
        (&watched.entry, "its entry"),
        (&watched.shared, "the shared part"),
        (&watched.verification, "its section"),
        (&watched.mechanisms, "a mechanism it names"),
        (&watched.pattern, "from its pattern"),
    ] {
        for section in sections {
            let file = section.file.strip_prefix("azimuth/").unwrap_or(&section.file);
            row(file.strip_prefix("capabilities/").unwrap_or(file), holds);
        }
    }
    let joined = |files: &std::collections::BTreeSet<String>| files.iter().map(String::as_str).collect::<Vec<_>>().join(", ");
    let files_of = |units: &Units| units.values().flatten().cloned().collect::<std::collections::BTreeSet<_>>();
    let owned: std::collections::BTreeSet<String> = files_of(&watched.owned_units).union(&watched.owned).cloned().collect();
    if !owned.is_empty() {
        row("owned code", &joined(&owned));
    }
    if !watched.resources.is_empty() {
        let found: Vec<String> = watched.resources.keys().map(|(area, unit)| format!("{unit}, in {area}")).collect();
        row("units of its resources", &found.join("; "));
    }
    if !watched.measuring.is_empty() {
        row("measuring apparatus", &joined(&files_of(&watched.measuring)));
    }
    if !watched.tests.is_empty() {
        row("marked tests", &joined(&watched.tests));
    }
    for searched in &watched.searches {
        text.push_str(&format!("  search {}\n", searched.search));
        for found in &searched.result {
            let found = found.as_str().map_or_else(|| found.to_string(), str::to_string);
            text.push_str(&format!("    {found}\n"));
        }
        if searched.result.is_empty() {
            text.push_str("    no match\n");
        }
    }
    text.push_str("questions\n");
    for question in QUESTIONS {
        text.push_str(&format!("  {question}\n"));
    }
    for question in focus {
        text.push_str(&format!("  Focus: {question}\n"));
    }
    if !watched.rules.is_empty() {
        text.push_str("rules over watched units\n");
        for rule in &watched.rules {
            text.push_str(&format!("  {}: {}\n", rule.id, rule.says.trim_end().replace('\n', "\n  ")));
            text.push_str(&format!("    {}\n", rule.reviewer_guide.trim_end().replace('\n', "\n    ")));
        }
    }
    text
}

/// Records one round of one reviewer, with its findings on standard input.
pub fn record(id: &str, reviewer: Reviewer) -> i32 {
    let workspace = match output::open_workspace(false) {
        Ok(workspace) => workspace,
        Err(status) => return status,
    };
    output::warn_on_other_version(&workspace);
    let requirement = match reviewed(&workspace, id, "record") {
        Ok(requirement) => requirement,
        Err(status) => return status,
    };
    let input = match std::io::read_to_string(std::io::stdin()).map_err(|error| format!("read standard input: {error}")).and_then(|text| Input::read(&text)) {
        Ok(input) => input,
        Err(message) => return output::could_not(&message),
    };
    let watched = match Reading::new(&workspace).watched(requirement, &mut Builds::default()) {
        Ok(watched) => watched,
        Err(stopped) => return output::fault(stopped.fault, false),
    };
    if let Err(message) = refuse(&workspace, requirement, &watched, &input) {
        return output::could_not(&message);
    }
    match write(&workspace, id, &reviewer, &watched, &input) {
        Ok(round) => {
            println!("round {round} of {id} by {}: {}", reviewer.name, input.outcome());
            status::FINE
        }
        Err(message) => output::could_not(&message),
    }
}

fn refuse(workspace: &Workspace, requirement: &Requirement, watched: &Watched, input: &Input) -> Result<(), String> {
    if !watched.uncommitted.is_empty() {
        let files: Vec<&str> = watched.uncommitted.iter().map(String::as_str).collect();
        return Err(format!("a round may be recorded only when no file in an area that it watches, and no model file that holds a section it watches, has an uncommitted change. Not committed: {}", files.join(", ")));
    }
    let unanswered: Vec<String> = requirement
        .evidence
        .focus
        .iter()
        .filter(|question| !input.answers.iter().any(|(asked, _)| asked == *question))
        .map(|question| format!("Focus: {question}"))
        .collect();
    if !unanswered.is_empty() {
        return Err(format!("every round answers every `Focus:` question, and the input holds no answer to:\n  {}", unanswered.join("\n  ")));
    }
    // The entry is committed, or the round was refused above.
    let entry: Vec<String> = watched.entry.iter().map(|section| String::from_utf8_lossy(&section.bytes).into_owned()).collect();
    for addition in &input.additions {
        let line = addition.trim();
        if !entry.iter().flat_map(|text| text.lines()).any(|held| held.trim() == line) {
            return Err(format!("the entry of `{}` does not hold the added line `{line}`", requirement.id));
        }
        if let Some(area) = profiled_file_unit(workspace, line) {
            return Err(format!("`{line}`: a structure profile reads the area `{area}`, so a reviewer may not add a `file` or `folder` unit of it"));
        }
    }
    Ok(())
}

/// The area of an added `Unit:` line that names a `file` or `folder` unit where a structure
/// profile reads the area.
fn profiled_file_unit<'l>(workspace: &Workspace, line: &'l str) -> Option<&'l str> {
    let value = line.strip_prefix(LineWord::Unit.as_str())?.strip_prefix(':')?;
    let ("file" | "folder", _, area) = written_unit(value.trim())? else {
        return None;
    };
    let repository = &workspace.project.area(area)?.repository;
    let mounts = if *repository == workspace.repository.name {
        &workspace.repository
    } else {
        &workspace.checkouts.iter().find(|checkout| checkout.repository == *repository)?.file
    };
    mounts.area(area)?.profile.as_ref().map(|_| area)
}

/// Writes the round to the outbox, moves it into the store where the session may, and returns
/// its number.
fn write(workspace: &Workspace, id: &str, reviewer: &Reviewer, watched: &Watched, input: &Input) -> Result<usize, String> {
    let git = &workspace.git;
    let store = Store::new(git.root(), &git.common_dir()?);
    let round = 1 + store.read().rounds.iter().filter(|round| round.requirement == id && round.reviewer.name == reviewer.name).count();
    let commit = git.head_commit();
    let record = record::new_record(id, reviewer, round, &watch::digests(watched), watched, commit.as_deref(), input);
    store.write_to_outbox(&record)?;
    sync::report_waiting(store.sync().waiting);
    Ok(round)
}
