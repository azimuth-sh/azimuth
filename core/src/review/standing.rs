//! Whether each required review is current, and why it is owed.

use std::collections::{BTreeMap, BTreeSet};

use super::record::Round;
use super::watch;
use super::{Builds, Holds, Reading, Stopped, Watched};
use crate::digest::file_digest;
use crate::model::Requirement;
use crate::result::Outcome;
use crate::survey::Survey;

pub const NEVER_RECORDED: &str = "never recorded";
const BUILDER_FAILED: &str = "builder failed";
const NOT_READ_HERE: &str = "not read here";
const STALE_CHECKS_FAILING: &str = "stale, Checks failing";
const STALE: &str = "stale";

pub struct Review {
    /// Why the review is owed, `None` when it is current.
    pub reason: Option<&'static str>,
    pub detail: Option<String>,
    /// The oldest first.
    pub rounds: Vec<Round>,
}

/// The review of each Requirement that requires one, with what the builders started for it did
/// wrong.
pub fn judge(survey: &Survey) -> Result<(BTreeMap<String, Review>, Vec<String>), crate::graph::Fault> {
    let workspace = survey.workspace;
    let mut builds = Builds::default();
    builds.give(&workspace.repository.name, &survey.code);
    for (repository, read) in &survey.checkout_code {
        builds.give(repository, read);
    }
    let mut reading = Reading::new(workspace);
    let mut reviews = BTreeMap::new();
    for requirement in workspace.model.requirements.iter().filter(|requirement| requirement.evidence.reviewers.is_some()) {
        let rounds = rounds_of(survey, &requirement.id);
        // Computing what a review watches takes builders, and without a round nothing is compared.
        let (reason, detail) = match rounds.last() {
            None => (Some(NEVER_RECORDED), None),
            Some(newest) => match reading.watched(requirement, &mut builds) {
                Ok(watched) => compare(survey, requirement, &watched, &rounds, newest),
                Err(Stopped { failed_area: Some(area), .. }) => (Some(BUILDER_FAILED), Some(format!("the graph builder of {area} failed"))),
                Err(Stopped { unread: Some(repository), fault: crate::graph::Fault::Builder(_), .. }) => (Some(NOT_READ_HERE), Some(format!("{repository} is not read here"))),
                Err(stopped) => return Err(stopped.fault),
            },
        };
        reviews.insert(requirement.id.clone(), Review { reason, detail, rounds });
    }
    let faults = builds.faults().cloned().collect();
    Ok((reviews, faults))
}

/// The rounds in the records of every repository read, the oldest first.
fn rounds_of(survey: &Survey, requirement: &str) -> Vec<Round> {
    let mut seen = BTreeSet::new();
    let mut rounds: Vec<Round> = survey
        .homes
        .iter()
        .flat_map(|home| &home.records.rounds)
        .filter(|round| round.requirement == requirement && seen.insert(round.file_name.as_str()))
        .cloned()
        .collect();
    rounds.sort_by(|a, b| (&a.at, &a.file_name).cmp(&(&b.at, &b.file_name)));
    rounds
}

fn compare(survey: &Survey, requirement: &Requirement, watched: &Watched, rounds: &[Round], newest: &Round) -> (Option<&'static str>, Option<String>) {
    let digests = watch::digests(watched);
    let current = watch::combined(&digests);
    // Equal digests mean current, whichever round saw them, so a revert needs no new round.
    if rounds.iter().any(|round| round.digest == current) {
        return (None, None);
    }
    let reason = if checks_failing(survey, requirement) { STALE_CHECKS_FAILING } else { STALE };
    (Some(reason), Some(changes(watched, &digests, newest)))
}

/// Whether a fail of a Check of the Requirement is stored on its current inputs.
fn checks_failing(survey: &Survey, requirement: &Requirement) -> bool {
    survey.workspace.model.checks.iter().filter(|check| check.requirement == requirement.id).any(|check| {
        let (Some(fingerprint), Some(home)) = (survey.fingerprints.get(&check.id), survey.repository_of(&check.id).and_then(|repository| survey.home(repository))) else {
            return false;
        };
        home.records.of_check(&check.id).any(|result| result.outcome == Outcome::Failed && result.fingerprint == fingerprint.value)
    })
}

/// The changed parts, then the changed files, as they differ from the newest round.
fn changes(watched: &Watched, digests: &[(&str, String)], newest: &Round) -> String {
    let parts: Vec<&str> = digests
        .iter()
        .filter(|(part, digest)| newest.parts.get(*part) != Some(digest))
        .map(|(part, _)| *part)
        .collect();
    let differs = |file: &str| newest.read.get(file) != watched.ids.get(file).map(|id| file_digest(id)).as_ref();
    let mut files: BTreeSet<&str> = BTreeSet::new();
    for (name, holds) in watched.parts() {
        if !parts.contains(&name) {
            continue;
        }
        match holds {
            Holds::Sections(sections) => files.extend(sections.iter().map(|section| section.file.as_str())),
            Holds::Owned(units, loose) => files.extend(units.values().flatten().chain(loose).map(String::as_str)),
            Holds::Units(units) => files.extend(units.values().flatten().map(String::as_str)),
            Holds::Files(held) => files.extend(held.iter().map(String::as_str)),
            // A search and a resource watch what is found, and not what a file holds.
            Holds::Searches(_) | Holds::Membership(_) => {}
        }
    }
    files.retain(|file| differs(file));
    files.extend(newest.read.keys().map(String::as_str).filter(|file| !watched.ids.contains_key(*file)));
    if files.is_empty() {
        parts.join(", ")
    } else {
        format!("{}: {}", parts.join(", "), files.into_iter().collect::<Vec<_>>().join(", "))
    }
}
