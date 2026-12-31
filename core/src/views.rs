//! The Requirement and Check views that the reading commands print, as a document and as text
//! with the same content.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use crate::clock;
use crate::fingerprint;
use crate::model::{prose, FolderKind, ModelFolder, Pattern, Requirement};
use crate::output;
use crate::result::EnrolledTest;
use crate::review::record::{Reviewer, Round};
use crate::review::standing;
use crate::state::{reason, Evaluation, State};
use crate::survey::Survey;

pub const APPROVAL_NOT_RECORDED: &str = "not recorded";
pub const PROVEN: &str = "proven";
pub const INCOMPLETE: &str = "incomplete";
pub const NOT_ASSESSED: &str = "not assessed";

pub fn requirement_state(survey: &Survey, requirement: &Requirement) -> &'static str {
    // Nothing was asked of such a Requirement and nothing was offered for it, so a team that only
    // writes Requirements sees no failure.
    let unassessed = !requirement.evidence.checks
        && requirement.evidence.reviewers.is_none()
        && requirement.scenarios.iter().all(|scenario| survey.workspace.model.checks_of(&requirement.id, &scenario.id).next().is_none());
    if unassessed {
        return NOT_ASSESSED;
    }
    let reviewed = requirement.evidence.reviewers.is_none() || survey.reviews.get(&requirement.id).is_some_and(|review| review.reason.is_none());
    let proven = reviewed
        && !requirement.scenarios.is_empty()
        && requirement.scenarios.iter().all(|scenario| {
            let mut checks = survey.workspace.model.checks_of(&requirement.id, &scenario.id).peekable();
            checks.peek().is_some() && checks.all(|check| survey.evaluations[&check.id].state == State::Kept)
        });
    if proven {
        PROVEN
    } else {
        INCOMPLETE
    }
}

/// The `review` object of one Requirement. A pattern's Requirement can have no round yet.
fn review(survey: &Survey, id: &str, declared: bool) -> Value {
    if !declared {
        return json!({ "state": "not reviewed" });
    }
    let Some(review) = survey.reviews.get(id) else {
        return json!({ "state": "owed", "reason": standing::NEVER_RECORDED });
    };
    let mut entry = json!({ "state": if review.reason.is_none() { "current" } else { "owed" } });
    output::set_present(&mut entry, "reason", review.reason);
    output::set_present(&mut entry, "detail", review.detail.clone());
    if !review.rounds.is_empty() {
        entry["independence"] = "not checked".into();
        entry["reviewers"] = reviewers(&review.rounds).into();
    }
    entry
}

/// One entry for each name, with the model and the effort of its newest round.
fn reviewers(rounds: &[Round]) -> Vec<Value> {
    let mut by_name: BTreeMap<&str, (usize, &Reviewer)> = BTreeMap::new();
    for round in rounds {
        let entry = by_name.entry(&round.reviewer.name).or_insert((0, &round.reviewer));
        *entry = (entry.0 + 1, &round.reviewer);
    }
    by_name
        .into_values()
        .map(|(rounds, reviewer)| {
            let mut entry = json!({ "name": reviewer.name, "rounds": rounds });
            output::set_present(&mut entry, "model", reviewer.model.clone());
            output::set_present(&mut entry, "effort", reviewer.effort.clone());
            entry
        })
        .collect()
}

fn review_text(survey: &Survey, id: &str, declared: bool) -> String {
    let review = review(survey, id, declared);
    let state = review["state"].as_str().unwrap_or_default();
    let mut text = state.to_string();
    if let Some(reason) = review["reason"].as_str() {
        text.push_str(&format!(": {reason}"));
    }
    if let Some(detail) = review["detail"].as_str() {
        text.push_str(&format!(" ({detail})"));
    }
    text
}

/// One line for each recorded round, the oldest first.
fn round_lines(survey: &Survey, id: &str) -> String {
    let rounds = survey.reviews.get(id).map_or(&[][..], |review| review.rounds.as_slice());
    rounds
        .iter()
        .map(|round| {
            let reviewer = &round.reviewer;
            let who = match &reviewer.model {
                Some(model) => format!("agent, model {model}, effort {}", reviewer.effort.as_deref().unwrap_or("not given")),
                None => "person".to_string(),
            };
            format!("    {}, {who}, round {}\n", reviewer.name, round.number)
        })
        .collect()
}

/// One Requirement entry of `status-2`, which is also the body of `requirement-2`.
pub fn requirement_entry(survey: &Survey, requirement: &Requirement) -> Value {
    let scenarios: Vec<Value> = requirement
        .scenarios
        .iter()
        .map(|scenario| {
            let checks: Vec<Value> = survey
                .workspace
                .model
                .checks_of(&requirement.id, &scenario.id)
                .map(|check| {
                    let evaluation = &survey.evaluations[&check.id];
                    let mut entry = json!({ "id": check.id, "state": evaluation.state.as_str(), "files_changed": evaluation.files_changed });
                    output::set_present(&mut entry, "reason", evaluation.reason);
                    output::set_present(&mut entry, "detail", evaluation.detail.clone());
                    output::set_present(&mut entry, "owed_by", owed_by(evaluation));
                    entry
                })
                .collect();
            json!({ "id": scenario.id, "checks": checks })
        })
        .collect();
    let mut entry = json!({
        "id": requirement.id,
        (requirement.folder.kind.field()): requirement.folder.path,
        "state": requirement_state(survey, requirement),
        "review": review(survey, &requirement.id, requirement.evidence.reviewers.is_some()),
        "approval": APPROVAL_NOT_RECORDED,
        "scenarios": scenarios,
        "reasons": requirement.reasons,
    });
    output::set_present(&mut entry, "pattern", requirement.pattern.as_ref().map(|used| used.name.clone()));
    entry
}

/// One pattern entry of `status-2`. A pattern has no evidence, so it has no Scenarios or Checks
/// here and no state that could read "proven".
pub fn pattern_entry(survey: &Survey, pattern: &Pattern) -> Value {
    json!({
        "name": pattern.name,
        "folder": pattern.folder,
        "requirement": pattern.requirement.id,
        "review": review(survey, &pattern.requirement.id, pattern.requirement.evidence.reviewers.is_some()),
        "uses": survey.workspace.model.uses_of(pattern).map(|requirement| requirement.id.clone()).collect::<Vec<_>>(),
    })
}

/// Why status names a pattern, or nothing when no reason stands.
pub fn pattern_reasons(survey: &Survey, pattern: &Pattern) -> Vec<String> {
    let mut reasons = Vec::new();
    if pattern.requirement.evidence.reviewers.is_some() {
        reasons.push(format!("review {}", review_text(survey, &pattern.requirement.id, true)));
    }
    if survey.workspace.model.uses_of(pattern).next().is_none() {
        reasons.push("used by nothing".to_string());
    }
    reasons
}

/// The pattern as written, its terms marked, then its uses with the state of each.
pub fn pattern_text(survey: &Survey, pattern: &Pattern) -> String {
    let requirement = &pattern.requirement;
    let mut text = format!("Pattern {} ({})\n  Requirement {}\n", pattern.name, pattern.folder, requirement.id);
    text.push_str(&format!("  review: {}\n", review_text(survey, &requirement.id, requirement.evidence.reviewers.is_some())));
    push_lines(&mut text, "  ", &prose(&requirement.text));
    push_reasons(&mut text, &requirement.reasons);
    for scenario in &requirement.scenarios {
        text.push_str(&format!("  Scenario {}\n", scenario.id));
        push_lines(&mut text, "    ", &prose(&scenario.text));
    }
    let mut uses = survey.workspace.model.uses_of(pattern).peekable();
    if uses.peek().is_none() {
        text.push_str("  used by nothing\n");
    }
    for used in uses {
        text.push_str(&format!("  used by {}: {}\n", used.id, requirement_state(survey, used)));
    }
    text
}

fn push_reasons(text: &mut String, reasons: &[String]) {
    for reason in reasons {
        text.push_str(&format!("  Reason: {reason}\n"));
    }
}

fn push_lines(text: &mut String, indent: &str, lines: &[String]) {
    for line in lines {
        if line.trim().is_empty() {
            text.push('\n');
        } else {
            text.push_str(&format!("{indent}{}\n", line.trim_end()));
        }
    }
}

/// What `azimuth requirement show` prints: for a use, the assembled Requirement; for any other,
/// what `requirement_text` prints.
pub fn requirement_show_text(survey: &Survey, requirement: &Requirement) -> String {
    render(survey, requirement, survey.workspace.model.pattern_used_by(requirement).is_some(), true)
}

pub fn requirement_text(survey: &Survey, requirement: &Requirement) -> String {
    render(survey, requirement, false, false)
}

/// A capability is named by its path alone, and a mechanism says what it is, so two folders with
/// one name read apart.
fn folder_text(folder: &ModelFolder) -> String {
    let path = if folder.path.is_empty() { "." } else { &folder.path };
    match folder.kind {
        FolderKind::Capability => path.to_string(),
        FolderKind::Mechanism => format!("mechanism {path}"),
    }
}

/// With `assembled`, the statement of the pattern and the text of each Scenario stand in the
/// output, each term followed by its filling, and the use's own prose stands after the pattern's
/// Scenarios and before its own.
fn render(survey: &Survey, requirement: &Requirement, assembled: bool, with_rounds: bool) -> String {
    let mut text = format!(
        "Requirement {} ({}): {}\n",
        requirement.id,
        folder_text(&requirement.folder),
        requirement_state(survey, requirement)
    );
    if assembled {
        if let Some(used) = &requirement.pattern {
            text.push_str(&format!("  pattern {}\n", used.name));
        }
        push_lines(&mut text, "  ", &requirement.statement);
    }
    push_reasons(&mut text, &requirement.reasons);
    if requirement.scenarios.is_empty() {
        text.push_str("  no Scenario\n");
    }
    let first_own = requirement.scenarios.iter().position(|scenario| !scenario.from_pattern).unwrap_or(requirement.scenarios.len());
    for (position, scenario) in requirement.scenarios.iter().enumerate() {
        if assembled && position == first_own {
            let own = prose(&requirement.text);
            if !own.is_empty() {
                text.push('\n');
                push_lines(&mut text, "  ", &own);
                text.push('\n');
            }
        }
        text.push_str(&format!("  Scenario {}\n", scenario.id));
        if assembled {
            push_lines(&mut text, "    ", &prose(&scenario.text));
        }
        let mut any = false;
        for check in survey.workspace.model.checks_of(&requirement.id, &scenario.id) {
            any = true;
            let evaluation = &survey.evaluations[&check.id];
            let line = state_line(evaluation, true);
            text.push_str(&format!("    {}  {line}\n", check.id));
        }
        if !any {
            text.push_str("    no Check proves this Scenario\n");
        }
    }
    if assembled && first_own == requirement.scenarios.len() {
        let own = prose(&requirement.text);
        if !own.is_empty() {
            text.push('\n');
            push_lines(&mut text, "  ", &own);
            text.push('\n');
        }
    }
    text.push_str(&format!("  review: {}\n", review_text(survey, &requirement.id, requirement.evidence.reviewers.is_some())));
    if with_rounds {
        text.push_str(&round_lines(survey, &requirement.id));
    }
    text.push_str(&format!("  approval: {APPROVAL_NOT_RECORDED}\n"));
    text
}

/// "owed: <reason> (<detail>)" or "kept".
fn state_line(evaluation: &Evaluation, count_files: bool) -> String {
    let mut line = evaluation.state.as_str().to_string();
    if let Some(reason) = evaluation.reason {
        line.push_str(&format!(": {reason}"));
    }
    if count_files && !evaluation.files_changed.is_empty() {
        let count = evaluation.files_changed.len();
        let noun = if count == 1 { "file" } else { "files" };
        if evaluation.parts_changed.iter().any(|part| part == fingerprint::FILES) {
            let parts: Vec<String> = evaluation.parts_changed.iter().map(|part| if part == fingerprint::FILES { format!("{count} {noun}") } else { part.clone() }).collect();
            line.push_str(&format!(" ({} changed)", parts.join(", ")));
        } else {
            line.push_str(&format!(" ({} changed: {count} {noun})", evaluation.parts_changed.join(", ")));
        }
    } else if !evaluation.files_changed.is_empty() {
        line.push_str(&format!(" ({} changed)", evaluation.parts_changed.join(", ")));
    } else if let Some(detail) = &evaluation.detail {
        line.push_str(&format!(" ({detail})"));
    }
    line
}

/// The entries of `owed_by`, or nothing for a Check that no changed file owes.
fn owed_by(evaluation: &Evaluation) -> Option<Vec<Value>> {
    let entries: Vec<Value> = evaluation
        .owed_by
        .iter()
        .map(|(why, entry)| {
            let units: Vec<Value> = entry.units.iter().map(|(area, name)| json!({ "area": area, "name": name })).collect();
            let mut written = json!({ "reason": why.as_str(), "files": entry.files, "units": units });
            output::set_present(&mut written, "would_owe_if_managed", entry.would_owe_if_managed);
            written
        })
        .collect();
    (!entries.is_empty()).then_some(entries)
}

/// The `check-1` document of one Check.
pub fn check_document(survey: &Survey, id: &str) -> Value {
    let check = survey.workspace.model.check(id).expect("the caller looked the Check up");
    let evaluation = &survey.evaluations[id];
    let markers: Vec<Value> = survey.markers.iter().filter(|marker| marker.check == id).map(|marker| json!({ "file": marker.file, "line": marker.line })).collect();
    let tests: Vec<Value> = evaluation.reference.iter().flat_map(|result| &result.tests).map(EnrolledTest::to_json).collect();
    let mut document = json!({
        "format": "check-1",
        "id": check.id,
        "requirement": check.requirement,
        "scenario": check.scenario,
        "claim": check.claim,
        "state": evaluation.state.as_str(),
        "parts_changed": evaluation.parts_changed,
        "files_changed": evaluation.files_changed,
        "markers": markers,
        "tests": tests,
        "failing_tests": evaluation.failing_tests,
    });
    output::set_present(&mut document, "suite", survey.suite_of(id));
    output::set_present(&mut document, "pattern", check.pattern.clone());
    output::set_present(&mut document, "reason", evaluation.reason);
    output::set_present(&mut document, "detail", evaluation.detail.clone());
    output::set_present(&mut document, "owed_by", owed_by(evaluation));
    let result = evaluation.reference.as_ref().map(|result| {
        // The count is of what the run saw, from its record, not of the tree as it is now.
        let mut entry = json!({ "where": result.where_, "edited_paths": result.edits.len(), "at": result.at });
        output::set_present(&mut entry, "commit", result.commit.clone());
        entry
    });
    output::set_present(&mut document, "result", result);
    if let Some(reference) = &evaluation.reference {
        document["condition"] = reference.condition.clone();
        document["components"] = reference.components.clone();
    }
    if let Some(reuse) = &check.reuse {
        document["reuse"] = json!({ "value": reuse.value.as_str(), "reason": reuse.reason });
    }
    document
}

pub fn check_text(survey: &Survey, id: &str) -> String {
    let check = survey.workspace.model.check(id).expect("the caller looked the Check up");
    let evaluation = &survey.evaluations[id];
    let mut text = format!("Check {}\n", check.id);
    text.push_str(&format!(
        "  Requirement {}, Scenario {}, suite {}\n",
        check.requirement,
        check.scenario,
        survey.suite_of(id).unwrap_or_default()
    ));
    if let Some(pattern) = &check.pattern {
        text.push_str(&format!("  the claim is the one of the pattern {pattern}\n"));
    }
    if let Some(about) = survey.suite_of(id).and_then(|name| survey.workspace.project.suite(name)).and_then(|suite| suite.about.as_deref()) {
        text.push_str(&format!("  {about}\n"));
    }
    for line in check.claim.lines() {
        text.push_str(&format!("  {line}\n"));
    }
    if let Some(reuse) = &check.reuse {
        text.push_str(&format!("  Reuse: {}, {}\n", reuse.value.as_str(), reuse.reason));
    }
    text.push_str(&format!("  {}\n", state_line(evaluation, false)));
    if !evaluation.parts_changed.is_empty() {
        for part in &evaluation.parts_changed {
            text.push_str(&format!("    {part}  changed\n"));
            for file in evaluation.files_by_part.get(part).into_iter().flatten() {
                text.push_str(&format!("      {file}\n"));
            }
        }
    }
    for (why, entry) in &evaluation.owed_by {
        let files: Vec<&str> = entry.files.iter().map(String::as_str).collect();
        text.push_str(&format!("    owed by {}: {}", why.as_str(), files.join(", ")));
        if let Some(would_owe) = entry.would_owe_if_managed {
            text.push_str(&format!(" (would owe if managed: {})", if would_owe { "yes" } else { "no" }));
        }
        text.push('\n');
    }
    text.push_str("  markers:\n");
    for marker in survey.markers.iter().filter(|marker| marker.check == id) {
        text.push_str(&format!("    {}:{}\n", marker.file, marker.line));
    }
    if let Some(result) = &evaluation.reference {
        let result_kind = if evaluation.state == State::Kept {
            "kept pass"
        } else if matches!(evaluation.reason, Some(reason::FAILED_ON_THESE_INPUTS | reason::CONTRADICTED)) {
            "fail on these inputs"
        } else {
            "newest result"
        };
        let age = clock::ago(&result.at);
        let commit = result.commit.as_deref().map(|commit| &commit[..commit.len().min(7)]).unwrap_or("none");
        let edited = if result.edits.is_empty() { "" } else { " with uncommitted edits" };
        text.push_str(&format!(
            "  result ({result_kind}): {} on {}, commit {commit}{edited}, {age}\n",
            result.outcome.as_str(),
            result.where_
        ));
        text.push_str(&format!("  tests of {result_kind}, {age}:\n"));
        for test in &result.tests {
            text.push_str(&format!("    {}  {}  {} ms\n", test.name, test.outcome, test.duration_ms));
        }
        text.push_str(&format!("  condition: {}\n", condition_line(&result.condition)));
        text.push_str(&reads_text(&result.components));
    } else {
        text.push_str("  tests: no result yet\n");
    }
    text
}

fn condition_line(condition: &Value) -> String {
    let pairs: Vec<String> = condition.as_object().into_iter().flatten().map(|(key, value)| format!("{key}={}", value.as_str().unwrap_or_default())).collect();
    if pairs.is_empty() { "none".to_string() } else { pairs.join(" ") }
}

/// The reads a result kept, each mapped key with its value, source and read time.
fn reads_text(components: &Value) -> String {
    let mut text = String::from("  components:\n");
    let list = components.as_array().map(Vec::as_slice).unwrap_or_default();
    if list.is_empty() {
        text.push_str("    no reads\n");
    }
    for component in list {
        text.push_str(&format!("    {}\n", component["name"].as_str().unwrap_or_default()));
        if let Some(error) = component["error"].as_str() {
            text.push_str(&format!("      {error}\n"));
        }
        for read in component["reads"].as_array().map(Vec::as_slice).unwrap_or_default() {
            let phase = read["phase"].as_str().unwrap_or_default();
            if let Some(error) = read["error"].as_str() {
                text.push_str(&format!("      {phase}: not read: {error}\n"));
                continue;
            }
            text.push_str(&format!("      {phase}:\n"));
            for (key, entry) in read["report"]["context"].as_object().into_iter().flatten() {
                let value = entry["value"].as_str().unwrap_or("absent");
                let source = entry["source"]["name"].as_str().unwrap_or("no source");
                let at = entry["read"].as_str().unwrap_or("no read time");
                text.push_str(&format!("        {key}={value}, source {source}, read {at}\n"));
            }
        }
    }
    text
}
