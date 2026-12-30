//! The state of one Check on the current tree, from the results stored for it. A result is valid
//! when it is a verified pass with a fingerprint equal to the current one.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::digest::{self, FINGERPRINT_SCHEMES};
use crate::fingerprint::{self, Fingerprint, PART_NAMES};
use crate::git::{Entry, Git};
use crate::model::Check;
use crate::result::{Outcome, StoredResult};
use crate::tree::{self, Tree};

/// The reasons for owed, as the design names them. A `reason` field holds exactly one of them.
pub mod reason {
    pub const INPUT_CHANGED: &str = "an input changed";
    pub const NEVER_RUN: &str = "never run";
    pub const CANNOT_RUN_HERE: &str = "cannot run here";
    pub const FAILED_ON_THESE_INPUTS: &str = "failed on these inputs";
    pub const CONTRADICTED: &str = "contradicted";
    pub const NO_RESULT: &str = "no result";
    pub const CONTEXT_NOT_APPLIED: &str = "context not applied";
    pub const RUNS_IN_CI: &str = "runs in CI";
}

/// Why a Check is owed for one changed file, in the order of the design's table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Why {
    Global,
    Reached,
    Test,
    Schema,
    Setup,
    Fallback,
    Floor,
    Loaded,
    ReadBy,
    UnreadRoute,
    NoOffer,
    BuilderFailed,
    UnreadTest,
    UnseenCall,
    NoBuilder,
}

impl Why {
    pub fn as_str(&self) -> &'static str {
        match self {
            Why::Global => "global",
            Why::Reached => "reached",
            Why::Test => "test",
            Why::Schema => "schema",
            Why::Setup => "setup",
            Why::Fallback => "fallback",
            Why::Floor => "floor",
            Why::Loaded => "loaded",
            Why::ReadBy => "read by",
            Why::UnreadRoute => "unnarrowed, unread route",
            Why::NoOffer => "unnarrowed, no offer",
            Why::BuilderFailed => "unnarrowed, builder failed",
            Why::UnreadTest => "unnarrowed, unread test",
            Why::UnseenCall => "unnarrowed, unseen call",
            Why::NoBuilder => "no builder reads this suite",
        }
    }
}

/// One entry of `owed_by`: a reason, with the changed files that give it and their units.
#[derive(Clone, Debug, Default)]
pub struct OwedBy {
    pub files: BTreeSet<String>,
    /// The area and the name of each unit.
    pub units: BTreeSet<(String, String)>,
    /// Only under `Why::Fallback`.
    pub would_owe_if_managed: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Kept,
    Owed,
    /// The Check's suite is in a repository whose checkout this worktree does not name.
    NotReadHere,
}

impl State {
    pub fn as_str(&self) -> &'static str {
        match self {
            State::Kept => "kept",
            State::Owed => "owed",
            State::NotReadHere => "not read here",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Evaluation {
    pub state: State,
    pub reason: Option<&'static str>,
    pub detail: Option<String>,
    pub parts_changed: Vec<String>,
    pub files_changed: Vec<String>,
    /// The files of `files_changed` under each changed part that holds files.
    pub files_by_part: BTreeMap<String, Vec<String>>,
    /// Why each file of `files_changed` owes the Check.
    pub owed_by: BTreeMap<Why, OwedBy>,
    pub failing_tests: Vec<String>,
    /// The result the state is explained by: the kept pass, the known fail, or the last result
    /// before an input changed.
    pub reference: Option<StoredResult>,
}

impl Evaluation {
    pub fn not_read_here() -> Evaluation {
        Evaluation {
            state: State::NotReadHere,
            reason: None,
            detail: None,
            parts_changed: Vec::new(),
            files_changed: Vec::new(),
            files_by_part: BTreeMap::new(),
            owed_by: BTreeMap::new(),
            failing_tests: Vec::new(),
            reference: None,
        }
    }

    fn owed(reason: &'static str, detail: Option<String>, reference: Option<StoredResult>) -> Evaluation {
        Evaluation {
            state: State::Owed,
            reason: Some(reason),
            detail,
            parts_changed: Vec::new(),
            files_changed: Vec::new(),
            files_by_part: BTreeMap::new(),
            owed_by: BTreeMap::new(),
            failing_tests: Vec::new(),
            reference,
        }
    }
}

pub struct Evaluator<'a> {
    git: &'a Git,
    tree: &'a Tree,
    /// Stored trees rebuilt from git, by base and edits, so each is listed once per command.
    stored_trees: RefCell<HashMap<String, Option<BTreeMap<String, Entry>>>>,
}

impl<'a> Evaluator<'a> {
    pub fn new(git: &'a Git, tree: &'a Tree) -> Evaluator<'a> {
        Evaluator { git, tree, stored_trees: RefCell::new(HashMap::new()) }
    }

    /// The state of a Check on a developer's machine. `parts_of` names the parts of the current
    /// fingerprint that a path stands in, none for a path that is no input.
    pub fn evaluate(&self, check: &Check, current: &Fingerprint, results: &[&StoredResult], parts_of: &dyn Fn(&str) -> BTreeSet<&'static str>) -> Evaluation {
        let mut ordered: Vec<&StoredResult> = results.to_vec();
        ordered.sort_by_key(|result| age_key(result));

        if let Some(reuse) = &check.reuse {
            // A `never` result is bound to its run, so no stored result counts.
            let detail = format!("Reuse: {}, {}", reuse.value.as_str(), reuse.reason);
            return Evaluation::owed(reason::RUNS_IN_CI, Some(detail), ordered.last().map(|result| (*result).clone()));
        }

        let on_these_inputs: Vec<&StoredResult> = ordered.iter().copied().filter(|result| result.fingerprint == current.value).collect();
        let last_pass = on_these_inputs.iter().rev().find(|result| result.outcome == Outcome::Passed);
        let last_fail = on_these_inputs.iter().rev().find(|result| result.outcome == Outcome::Failed);
        match (last_pass, last_fail) {
            (Some(_), Some(fail)) => {
                let mut evaluation = Evaluation::owed(
                    reason::CONTRADICTED,
                    Some("a pass and a fail were stored on these inputs".to_string()),
                    Some((*fail).clone()),
                );
                evaluation.failing_tests = fail.failing_tests();
                return evaluation;
            }
            (Some(pass), None) => {
                return Evaluation {
                    state: State::Kept,
                    reason: None,
                    detail: None,
                    parts_changed: Vec::new(),
                    files_changed: Vec::new(),
                    files_by_part: BTreeMap::new(),
                    owed_by: BTreeMap::new(),
                    failing_tests: Vec::new(),
                    reference: Some((*pass).clone()),
                };
            }
            (None, Some(fail)) => {
                let failing = fail.failing_tests();
                let detail = format!("failing tests: {}", failing.join(", "));
                let mut evaluation = Evaluation::owed(reason::FAILED_ON_THESE_INPUTS, Some(detail), Some((*fail).clone()));
                evaluation.failing_tests = failing;
                return evaluation;
            }
            (None, None) => {}
        }

        let Some(last) = ordered.last() else {
            return Evaluation::owed(reason::NEVER_RUN, None, None);
        };
        self.input_changed(last, current, parts_of)
    }

    /// "An input changed" names the part, and for files the files that differ, from the part
    /// digests stored with the last result.
    fn input_changed(&self, last: &StoredResult, current: &Fingerprint, parts_of: &dyn Fn(&str) -> BTreeSet<&'static str>) -> Evaluation {
        let scheme_changes = scheme_changes(last);
        if !scheme_changes.is_empty() {
            let detail = format!("method changed: {}", scheme_changes.join(", "));
            let mut evaluation = Evaluation::owed(reason::INPUT_CHANGED, Some(detail), Some(last.clone()));
            evaluation.parts_changed = vec!["method".to_string()];
            return evaluation;
        }
        let parts_changed: Vec<String> = changed_parts(last, current).into_iter().map(str::to_string).collect();
        let files_by_part = self.files_by_part(last, &parts_changed, parts_of);
        let files_changed: Vec<String> = files_by_part.values().flatten().cloned().collect::<BTreeSet<_>>().into_iter().collect();
        let mut detail = format!("{} changed", parts_changed.join(", "));
        if !files_changed.is_empty() {
            detail.push_str(&format!(": {}", files_changed.join(", ")));
        }
        let mut evaluation = Evaluation::owed(reason::INPUT_CHANGED, Some(detail), Some(last.clone()));
        evaluation.parts_changed = parts_changed;
        evaluation.files_changed = files_changed;
        evaluation.files_by_part = files_by_part;
        evaluation
    }

    /// The inputs that differ from the tree of the last result, under the changed parts that hold
    /// them now. A deleted file stands in no part of this tree, so it goes under the changed parts
    /// that show no other file.
    fn files_by_part(&self, last: &StoredResult, parts_changed: &[String], parts_of: &dyn Fn(&str) -> BTreeSet<&'static str>) -> BTreeMap<String, Vec<String>> {
        let changed: Vec<&String> = parts_changed.iter().filter(|part| fingerprint::holds_files(part)).collect();
        let Some(stored) = (!changed.is_empty()).then(|| self.stored_files(last)).flatten() else {
            return BTreeMap::new();
        };
        let mut by_part: BTreeMap<String, Vec<String>> = changed.iter().map(|part| (part.to_string(), Vec::new())).collect();
        let mut unplaced = Vec::new();
        for path in tree::differing_paths(&stored, &self.tree.files) {
            let held = parts_of(&path);
            if held.is_empty() {
                continue;
            }
            let mut placed = false;
            let present = self.tree.files.contains_key(&path);
            for part in held {
                // The floor is told by the path alone, so also a deleted file has its place there.
                if present || part == fingerprint::FLOOR {
                    if let Some(files) = by_part.get_mut(part) {
                        files.push(path.clone());
                        placed = true;
                    }
                }
            }
            if !placed {
                unplaced.push(path);
            }
        }
        if !unplaced.is_empty() {
            let mut without: Vec<String> = by_part.iter().filter(|(part, files)| files.is_empty() && *part != fingerprint::FLOOR).map(|(part, _)| part.clone()).collect();
            if without.is_empty() {
                without = by_part.keys().next_back().cloned().into_iter().collect();
            }
            for part in without {
                let files = by_part.entry(part).or_default();
                files.extend(unplaced.iter().cloned());
                files.sort();
            }
        }
        by_part
    }

    fn stored_files(&self, result: &StoredResult) -> Option<BTreeMap<String, Entry>> {
        let key = format!("{} {:?}", result.base, result.edits);
        self.stored_trees
            .borrow_mut()
            .entry(key)
            .or_insert_with(|| tree::stored_files(self.git, &result.base, &result.edits))
            .clone()
    }
}

/// Orders results by the time they were stored.
pub fn age_key(result: &StoredResult) -> (&str, &str) {
    // `at` is fixed-width UTC text, so its order is the order of time.
    (&result.at, &result.file_name)
}

/// The parts in which the current fingerprint differs from that of a stored result.
pub fn changed_parts(last: &StoredResult, current: &Fingerprint) -> Vec<&'static str> {
    // Digests under another scheme are not comparable, so only the method is known to differ.
    if !scheme_changes(last).is_empty() {
        return vec!["method"];
    }
    PART_NAMES.iter().copied().filter(|part| last.parts.get(part) != current.parts.get(part)).collect()
}

/// The schemes of a stored result that differ from the ones this version computes, written as
/// "`old` became `new`". A result under another number is not comparable.
fn scheme_changes(result: &StoredResult) -> Vec<String> {
    let mut stored: BTreeSet<&str> = result.schemes.iter().map(String::as_str).collect();
    for written in result.parts.digests().chain([result.fingerprint.as_str()]) {
        if let Some(scheme) = digest::scheme_of(written) {
            stored.insert(scheme);
        }
    }
    let mut changes = Vec::new();
    for current in FINGERPRINT_SCHEMES {
        for old in &stored {
            if *old != current && digest::scheme_word(old) == digest::scheme_word(current) {
                changes.push(format!("`{old}` became `{current}`"));
            }
        }
    }
    changes
}
