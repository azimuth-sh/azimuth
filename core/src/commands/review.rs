//! `azimuth review brief`: what a round of a review reads and judges. It starts no test.

use serde_json::{json, Value};

use crate::output::{self, status};
use crate::review::{self, Section, Watched};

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

pub fn brief(id: &str, reviewer: Option<&str>, json: bool) -> i32 {
    let workspace = match output::open_workspace(json) {
        Ok(workspace) => workspace,
        Err(status) => return status,
    };
    output::warn_on_other_version(&workspace);
    let Some(requirement) = workspace.model.requirement(id) else {
        if workspace.model.pattern_of_requirement(id).is_some() {
            return output::could_not(&format!("`{id}` is the Requirement of a pattern, and each use of the pattern has its own review"));
        }
        return output::could_not(&format!("no Requirement has the id `{id}`"));
    };
    if requirement.evidence.reviewers.is_none() {
        return output::could_not(&format!("no review is required of `{id}`, so there is none to brief. `Review: required` in its verification.md asks for one"));
    }
    let watched = match review::watched(&workspace, requirement) {
        Ok(watched) => watched,
        Err(message) => return output::could_not(&message),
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
            "rules": [],
        });
        output::set_present(&mut document, "reviewer", reviewer);
        output::document(&document);
    } else {
        print!("{}", text(id, &watched, focus));
    }
    status::FINE
}

/// One entry for each part. A part with nothing in it holds only its name, and only a use has
/// the part of a pattern.
fn parts(watched: &Watched) -> Vec<Value> {
    let part = |name: &str, key: &str, items: Vec<Value>| {
        let mut entry = json!({ "part": name });
        if !items.is_empty() {
            entry[key] = items.into();
        }
        entry
    };
    let sections = |name: &str, sections: &[Section]| {
        let items = sections
            .iter()
            .map(|section| json!({ "file": section.file, "first_line": section.lines.first, "last_line": section.lines.last }))
            .collect();
        part(name, "sections", items)
    };
    let files = |name: &str, files: &std::collections::BTreeSet<String>| part(name, "files", files.iter().map(|file| json!(file)).collect());
    let searches = watched.searches.iter().map(|searched| json!({ "search": searched.search, "result": searched.result })).collect();
    let mut parts = vec![
        sections("requirement", &watched.requirement),
        sections("entry", &watched.entry),
        sections("shared", &watched.shared),
        files("owned", &watched.owned),
        sections("mechanisms", &watched.mechanisms),
        json!({ "part": "resources" }),
        part("searches", "searches", searches),
        files("tests", &watched.tests),
        json!({ "part": "measuring" }),
        sections("verification", &watched.verification),
    ];
    if !watched.pattern.is_empty() {
        parts.push(sections("pattern", &watched.pattern));
    }
    parts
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
    if !watched.owned.is_empty() {
        row("owned code", &joined(&watched.owned));
    }
    if !watched.tests.is_empty() {
        row("marked tests", &joined(&watched.tests));
    }
    for searched in &watched.searches {
        text.push_str(&format!("  search {}\n", searched.search));
        for found in &searched.result {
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
    text
}
