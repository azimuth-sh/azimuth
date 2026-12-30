//! `azimuth run` runs a lane: it plans and runs what is owed. `azimuth check run <id>` runs one
//! named Check through the same launch, also when it is kept or a known fail.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

use crate::cli::Lane;
use crate::clock;
use crate::commands::structure;
use crate::commands::sync::report_waiting;
use crate::launch::{self, Launch, Verdict};
use crate::contexts;
use crate::graph::{self, Fault};
use crate::lint::{self, Finding};
use crate::model::Condition;
use crate::output::{self, status};
use crate::project::Suite;
use crate::result::{EnrolledTest, NewResult, Outcome};
use crate::state::{age_key, changed_parts, reason, Evaluation, State};
use crate::survey::{Home, Place, Survey};
use crate::workspace::Workspace;
use crate::commands::{self, lint::Failure};
use crate::tree::Tree;

pub enum Selection {
    Lane(Lane),
    One(String),
}

/// One Check as `run-1` reports it.
struct Entry {
    state: &'static str,
    reason: Option<&'static str>,
    detail: Option<String>,
    failing_tests: Vec<String>,
    duration_ms: Option<u64>,
    /// The other repository whose suites hold the Check, for a Check this plan does not run.
    lives_in: Option<String>,
}

const LIVES_ELSEWHERE: &str = "lives elsewhere";

impl Entry {
    fn from_evaluation(evaluation: &Evaluation) -> Entry {
        Entry {
            state: evaluation.state.as_str(),
            reason: evaluation.reason,
            detail: evaluation.detail.clone(),
            failing_tests: Vec::new(),
            duration_ms: None,
            lives_in: None,
        }
    }

    fn owed(reason: &'static str, detail: String) -> Entry {
        Entry { state: State::Owed.as_str(), reason: Some(reason), detail: Some(detail), failing_tests: Vec::new(), duration_ms: None, lives_in: None }
    }

    /// A Check of another repository's area is neither owed nor kept in this plan.
    fn lives_elsewhere(repository: &str) -> Entry {
        Entry { state: LIVES_ELSEWHERE, reason: None, detail: None, failing_tests: Vec::new(), duration_ms: None, lives_in: Some(repository.to_string()) }
    }

    /// In the local lane success is defined, and everything else is a failure: the rest is kept,
    /// passed, or owed for a reason this machine cannot fix. The commit lane accepts only a Check
    /// that is kept or passed now.
    fn fine_for(&self, lane: Lane) -> bool {
        match (self.state, lane) {
            ("kept" | "passed" | LIVES_ELSEWHERE, _) => true,
            (state, _) if state == State::NotReadHere.as_str() => true,
            ("owed", Lane::Local) => matches!(self.reason, Some(reason::CANNOT_RUN_HERE) | Some(reason::RUNS_IN_CI)),
            _ => false,
        }
    }

    fn to_json(&self, id: &str, repository: Option<&str>) -> Value {
        let mut entry = json!({ "id": id, "state": self.state });
        output::set_present(&mut entry, "repository", repository.or(self.lives_in.as_deref()));
        if self.state == "owed" {
            output::set_present(&mut entry, "reason", self.reason);
            output::set_present(&mut entry, "detail", self.detail.clone());
        }
        if self.state == "failed" {
            entry["failing_tests"] = json!(self.failing_tests);
        }
        if let Some(duration) = self.duration_ms {
            entry["duration_ms"] = json!(duration);
        }
        entry
    }

    fn to_text(&self, id: &str) -> String {
        let mut line = match &self.lives_in {
            Some(repository) => return format!("{id}  lives in {repository}"),
            None => format!("{id}  {}", self.state),
        };
        if let Some(reason) = self.reason.filter(|_| self.state == "owed") {
            line.push_str(&format!(": {reason}"));
        }
        if let Some(detail) = self.detail.as_ref().filter(|_| self.state == "owed") {
            line.push_str(&format!(" ({detail})"));
        }
        if !self.failing_tests.is_empty() {
            line.push_str(&format!(", failing tests: {}", self.failing_tests.join(", ")));
        }
        if let Some(duration) = self.duration_ms {
            line.push_str(&format!(" in {duration} ms"));
        }
        line
    }
}

pub fn run(selection: Selection, json: bool, all: bool) -> i32 {
    let workspace = match output::open_workspace(json) {
        Ok(workspace) => workspace,
        Err(status) => return status,
    };
    if let Some(pinned) = workspace.other_pinned_version() {
        return output::could_not(&format!(
            "the project pins azimuth {pinned}, and this is azimuth {}, so nothing runs. Install the pinned version: {}",
            crate::VERSION,
            output::INSTALL_COMMAND
        ));
    }
    if let Selection::One(id) = &selection {
        if workspace.model.check(id).is_none() {
            return output::could_not(&format!("no Check has the id `{id}`"));
        }
    }
    let lines = workspace.all_lines();
    output::print_lines(&lines);
    if all {
        output::print_unread(&workspace);
        let mut errors = Vec::new();
        for checkout in &workspace.checkouts {
            let label = format!("{}/{}", checkout.written, crate::repository::REPOSITORY_FILE);
            errors.extend(crate::repository::check_against_project(&checkout.file, &workspace.project, &label));
        }
        if !errors.is_empty() {
            return output::reading_errors(&errors, json);
        }
    }
    // Only `--all` and a Check named by its id compute a Check of another repository.
    let chosen = match &selection {
        Selection::One(id) => workspace.model.check(id).and_then(|check| {
            let suite = workspace.project.suite(&check.suite.as_ref()?.name)?;
            Some(workspace.project.area(&suite.area)?.repository.as_str())
        }),
        Selection::Lane(_) => None,
    };
    let survey = match Survey::take(&workspace, &|repository| all || chosen == Some(repository)) {
        Ok(survey) => survey,
        Err(fault) => return output::fault(fault, json),
    };
    // Only a checkout can run a Check of another repository.
    if let Selection::One(id) = &selection {
        if matches!(survey.place(id), Place::Unread) {
            let suite = survey.suite_of(id).unwrap_or_default();
            let repository = survey.suite_repository_of(id).unwrap_or_default();
            return output::could_not(&format!(
                "the Check `{id}` is in the suite `{suite}` of the repository `{repository}`, which has no checkout in {}. Nothing ran. Add the line of the repository to {}:\n  {repository} = \"<the folder of a checkout of {repository}>\"",
                crate::checkouts::CHECKOUTS_FILE,
                crate::checkouts::CHECKOUTS_FILE,
            ));
        }
    }
    let lane = match &selection {
        Selection::Lane(lane) => *lane,
        Selection::One(_) => Lane::Local,
    };
    let mut findings = match lane {
        Lane::Commit => {
            let lint = match lint_step(&workspace, json) {
                Ok(findings) => findings,
                Err(Failure::Reading(errors)) => return output::reading_errors(&errors, json),
                Err(Failure::Message(message)) => return output::could_not(&message),
            };
            let structure = match structure_step(&survey, json) {
                Ok(findings) => findings,
                Err(Fault::Reading(errors)) => return output::reading_errors(&errors, json),
                Err(Fault::Builder(message)) => return output::could_not(&message),
            };
            Some(CommitFindings { lint, structure })
        }
        Lane::Local => None,
    };
    // The commit lane ends at a failed builder of this repository, and names it there.
    graph::print_faults(&survey.faults);

    // A repository plans only the Checks of its own areas, and `--all` widens that to the
    // repositories whose checkouts the worktree names.
    let plans = |id: &str| match survey.place(id) {
        Place::Here => true,
        Place::Elsewhere(_) => all,
        Place::Unread => false,
    };
    let shown: Vec<&str> = match &selection {
        Selection::Lane(_) => workspace.model.checks.iter().map(|check| check.id.as_str()).collect(),
        Selection::One(id) => vec![id.as_str()],
    };
    let planned: Vec<&str> = match &selection {
        Selection::Lane(Lane::Local) => shown.iter().copied().filter(|id| plans(id) && runs_in_the_local_lane(&survey.evaluations[*id])).collect(),
        Selection::Lane(Lane::Commit) => shown.iter().copied().filter(|id| plans(id)).collect(),
        Selection::One(id) => vec![id.as_str()],
    };
    // A faulty condition is not run under, and lint names it. Only a Check about to run is owed for it,
    // because a Check that is kept stands on a result that did not depend on the fault.
    let faulty: BTreeMap<&str, String> = planned
        .iter()
        .copied()
        .filter_map(|id| {
            let faults = lint::condition_faults(&workspace.model, workspace.model.check(id)?);
            (!faults.is_empty()).then(|| (id, format!("the condition is faulty: {}", faults.join(" "))))
        })
        .collect();
    let planned: Vec<&str> = planned.into_iter().filter(|id| !faulty.contains_key(id)).collect();

    // On the core rung the commit lane reads no stored result, so a Check stands only by what
    // this run gives it.
    let mut entries: BTreeMap<String, Entry> = shown
        .iter()
        .map(|id| {
            let entry = match (survey.place(id), &selection) {
                (Place::Elsewhere(repository), Selection::Lane(_)) if !all => Entry::lives_elsewhere(repository),
                (Place::Unread, Selection::Lane(_)) => Entry::from_evaluation(&survey.evaluations[*id]),
                _ => match lane {
                    Lane::Commit => Entry::owed(reason::NO_RESULT, "no test is marked for this Check in its suite".to_string()),
                    Lane::Local => Entry::from_evaluation(&survey.evaluations[*id]),
                },
            };
            (id.to_string(), entry)
        })
        .collect();
    for (id, detail) in &faulty {
        entries.insert(id.to_string(), Entry::owed(reason::CONTEXT_NOT_APPLIED, detail.clone()));
    }
    let mut marked = Vec::new();
    for id in &planned {
        match survey.suite_of(id).filter(|_| survey.is_marked(id)) {
            Some(_) => marked.push(*id),
            None => {
                let entry = entries.get_mut(*id).expect("a planned Check is shown");
                if entry.detail.is_none() {
                    entry.detail = Some("no test is marked for this Check in its suite".to_string());
                }
            }
        }
    }
    marked.sort_by_cached_key(|id| rank(&survey, id));

    let mut suites = Vec::new();
    let mut write_errors = Vec::new();
    let mut written_homes: BTreeSet<&str> = BTreeSet::new();
    for PlannedLaunch { suite, home, condition, ids } in launches(&survey, &marked) {
        let ids = &ids;
        let commit = home.git.head_commit();
        if let Some(detail) = contexts::unreadable_key(&workspace.model, &workspace.project, suite, &condition) {
            context_not_applied(&mut entries, ids, &detail);
            continue;
        }
        if let Err(detail) = prove_needs(&workspace, home, suite) {
            for id in ids {
                entries.insert(id.clone(), Entry::owed(reason::CANNOT_RUN_HERE, detail.clone()));
            }
            continue;
        }
        let (launch, duration_ms) = match launch::run_suite(home.git.root(), &workspace.project, suite, &condition, ids) {
            Ok(result) => result,
            Err(message) => return output::could_not(&message),
        };
        let components = launch.components_json();
        let mut entry = json!({
            "name": suite.name,
            "launch": launch.word(),
            "condition": condition.texts,
            "checks": ids,
            "components": components,
        });
        output::set_present(&mut entry, "duration_ms", duration_ms);
        if all {
            entry["repository"] = json!(home.repository);
        }
        suites.push(entry);
        match launch {
            Launch::NotStarted { detail } | Launch::Crashed { detail } => {
                eprintln!("azimuth: suite {}: {detail}", suite.name);
                no_result(&mut entries, ids, &detail);
            }
            Launch::TimedOut => no_result(&mut entries, ids, "the launch timed out"),
            Launch::BuildFailed => no_result(&mut entries, ids, "the suite did not build"),
            Launch::Ran(report) => {
                if !inputs_unchanged(home) {
                    no_result(&mut entries, ids, "an input changed during the launch");
                    continue;
                }
                if !condition.is_empty() {
                    if let Err(detail) = contexts::compare(&workspace.model, &workspace.project, suite, &condition, report.components.as_deref()) {
                        context_not_applied(&mut entries, ids, &detail);
                        continue;
                    }
                }
                let marked_anywhere: BTreeSet<String> = survey.markers.iter().map(|marker| marker.check.clone()).collect();
                let mut markers_in_suite: BTreeMap<String, usize> = BTreeMap::new();
                for marker in survey.markers.iter().filter(|marker| marker.suite == suite.name) {
                    *markers_in_suite.entry(marker.check.clone()).or_default() += 1;
                }
                for (id, verdict) in launch::judge(&report, ids, &markers_in_suite, &marked_anywhere) {
                    if let (Verdict::Mismatch(detail), Some(findings)) = (&verdict, findings.as_mut()) {
                        findings.lint.push(mismatch_finding(&survey, suite, &id, detail));
                    }
                    if !entries.contains_key(&id) {
                        continue;
                    }
                    let (outcome, tests) = match verdict {
                        Verdict::NoResult(detail) | Verdict::Mismatch(detail) => {
                            entries.insert(id, Entry::owed(reason::NO_RESULT, detail));
                            continue;
                        }
                        Verdict::Passed(tests) => (Outcome::Passed, tests),
                        Verdict::Failed(tests) => (Outcome::Failed, tests),
                    };
                    let enrolled: Vec<EnrolledTest> = tests
                        .iter()
                        .map(|test| EnrolledTest { name: test.name.clone(), outcome: test.outcome.clone(), duration_ms: test.duration_ms })
                        .collect();
                    let record = NewResult {
                        check: &id,
                        outcome,
                        fingerprint: &survey.fingerprints[&id],
                        base: &home.tree.base,
                        edits: &home.tree.edits,
                        object_format: &home.object_format,
                        adapter_name: &report.adapter_name,
                        adapter_version: &report.adapter_version,
                        tests: &enrolled,
                        commit: commit.as_deref(),
                        at: &clock::now(),
                        condition: json!(condition.texts),
                        components: components.clone(),
                        links: report.links.as_deref(),
                    }
                    .to_record();
                    written_homes.insert(home.repository);
                    if let Err(error) = home.store.write_to_outbox(&record) {
                        write_errors.push(error);
                    }
                    entries.insert(
                        id,
                        Entry {
                            state: outcome.as_str(),
                            reason: None,
                            detail: None,
                            failing_tests: enrolled.iter().filter(|test| test.outcome == "failed").map(|test| test.name.clone()).collect(),
                            duration_ms: Some(enrolled.iter().map(|test| test.duration_ms).sum()),
                            lives_in: None,
                        },
                    );
                }
            }
        }
    }

    // A result goes into the store of the repository that plans its Check, and nowhere else.
    for home in &survey.homes {
        if home.repository == survey.here().repository || written_homes.contains(home.repository) {
            report_waiting(home.store.sync().waiting);
        }
    }
    for error in &write_errors {
        eprintln!("azimuth: a result could not be written: {error}");
    }

    let fine = entries.values().all(|entry| entry.fine_for(lane)) && findings.as_ref().is_none_or(CommitFindings::fine);
    let own = workspace.repository.name.as_str();
    if json {
        let mut document = json!({
            "format": "run-1",
            "lane": lane.as_str(),
            "outcome": if fine { "success" } else { "failure" },
            "suites": suites,
            "checks": shown.iter().map(|id| entries[*id].to_json(id, all.then(|| survey.repository_of(id)).flatten())).collect::<Vec<_>>(),
            "repositories": output::lines_json(&lines),
        });
        if let Some(findings) = &findings {
            document["findings"] = findings.to_json();
        }
        output::document(&document);
    } else {
        let prefix = |repository: Option<&str>| match repository {
            Some(repository) if all && repository != own => format!("{repository}: "),
            _ => String::new(),
        };
        for launch in &suites {
            println!("{}{}", prefix(launch["repository"].as_str()), launch_line(launch));
        }
        for id in &shown {
            println!("{}{}", prefix(all.then(|| survey.repository_of(id)).flatten()), entries[*id].to_text(id));
        }
        println!("{} lane: {}", lane.as_str(), if fine { "success" } else { "failure" });
    }
    if !write_errors.is_empty() {
        status::COULD_NOT
    } else if fine {
        status::FINE
    } else {
        status::NOT_FINE
    }
}

struct PlannedLaunch<'w, 's> {
    suite: &'w Suite,
    home: &'s Home<'w>,
    condition: Condition,
    ids: Vec<String>,
}

/// One launch for each suite and condition, holding its Checks in the order given. The launches
/// stand in the order of their first Check.
fn launches<'w, 's>(survey: &'s Survey<'w>, ids: &[&str]) -> Vec<PlannedLaunch<'w, 's>> {
    let workspace = survey.workspace;
    let mut launches: Vec<PlannedLaunch> = Vec::new();
    for &id in ids {
        let Some(suite) = survey.suite_of(id).and_then(|name| workspace.project.suite(name)) else {
            continue;
        };
        let Some(home) = workspace.project.area(&suite.area).and_then(|area| survey.home(&area.repository)) else {
            continue;
        };
        // Checks are grouped by the keys their condition states and the normalized values of those
        // keys, so two spellings of one value share a launch.
        let condition = workspace.model.condition_of(workspace.model.check(id).expect("a planned Check is declared"));
        match launches.iter_mut().find(|launch| launch.suite.name == suite.name && launch.condition.values == condition.values) {
            Some(launch) => launch.ids.push(id.to_string()),
            None => launches.push(PlannedLaunch { suite, home, condition, ids: vec![id.to_string()] }),
        }
    }
    launches
}

/// The groups of the default ranking, the one that runs first standing first.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Group {
    FailedLast,
    OwnCode,
    Helper,
    Other,
}

/// The place of a Check in the default ranking, least first: its group, then the time its tests
/// took, where a Check that never ran has none and so stands first, then its id.
fn rank<'i>(survey: &Survey, id: &'i str) -> (Group, Option<u64>, &'i str) {
    let records = survey.repository_of(id).and_then(|repository| survey.home(repository)).map(|home| &home.records);
    let Some(last) = records.and_then(|records| records.of_check(id).max_by_key(|result| age_key(result))) else {
        return (Group::OwnCode, None, id);
    };
    let changed = changed_parts(last, &survey.fingerprints[id]);
    let group = if last.outcome == Outcome::Failed {
        Group::FailedLast
    } else if changed.iter().any(|part| matches!(*part, "claim" | "tests" | "operation")) {
        Group::OwnCode
    } else if changed.contains(&"helpers") {
        Group::Helper
    } else {
        Group::Other
    };
    (group, Some(last.tests.iter().map(|test| test.duration_ms).sum()), id)
}

/// One launch in the text of a run: its suite, condition, duration and requested Checks.
fn launch_line(launch: &Value) -> String {
    let pairs: Vec<String> = launch["condition"].as_object().into_iter().flatten().map(|(key, value)| format!("{key}={}", value.as_str().unwrap_or_default())).collect();
    let condition = if pairs.is_empty() { "no condition".to_string() } else { pairs.join(" ") };
    let checks: Vec<&str> = launch["checks"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let duration = launch["duration_ms"].as_u64().map(|ms| format!(" in {ms} ms")).unwrap_or_default();
    format!("suite {} ({condition}): launch {}{duration}, Checks: {}", launch["name"].as_str().unwrap_or_default(), launch["launch"].as_str().unwrap_or_default(), checks.join(", "))
}

/// What the commit lane's lint steps found, in the order of the steps.
struct CommitFindings {
    lint: Vec<Finding>,
    structure: Vec<structure::Finding>,
}

impl CommitFindings {
    /// A finding that only warns fails nothing.
    fn fine(&self) -> bool {
        !self.lint.iter().any(|finding| finding.stops_merge) && !self.structure.iter().any(|finding| finding.stops_merge)
    }

    fn to_json(&self) -> Value {
        let lint = self.lint.iter().map(|finding| finding.to_json(false));
        let structure = self.structure.iter().map(|finding| {
            let mut entry = finding.to_json();
            entry["kind"] = json!("structure");
            entry
        });
        lint.chain(structure).collect()
    }
}

/// The first step of the commit lane. Its output comes first and names lint, on standard output
/// for text and on standard error beside a document.
fn lint_step(workspace: &Workspace, json: bool) -> Result<Vec<Finding>, Failure> {
    let findings = commands::lint::collect(workspace, false)?;
    let mut lines = vec![match findings.len() {
        0 => "lint: no finding".to_string(),
        1 => "lint: 1 finding".to_string(),
        count => format!("lint: {count} findings"),
    }];
    lines.extend(findings.iter().map(|finding| finding.to_text(None)));
    print_step(&lines, json);
    Ok(findings)
}

/// The second step of the commit lane. With no structure profile there is nothing to judge.
fn structure_step(survey: &Survey, json: bool) -> Result<Vec<structure::Finding>, Fault> {
    let workspace = survey.workspace;
    if workspace.structure_profiles.is_empty() {
        return Ok(Vec::new());
    }
    if !survey.code.faults.is_empty() {
        return Err(Fault::Builder(survey.code.faults.join("\nazimuth: ")));
    }
    let structure::Judged { findings, notes } = structure::judge(workspace, &survey.code.graphs)?;
    let mut lines = vec![structure::summary(&findings)];
    lines.extend(findings.iter().map(structure::Finding::to_text));
    lines.extend(notes);
    print_step(&lines, json);
    Ok(findings)
}

/// Text goes to standard error beside a document, which stands alone on standard output.
fn print_step(lines: &[String], json: bool) {
    for line in lines {
        if json {
            eprintln!("{line}");
        } else {
            println!("{line}");
        }
    }
}

/// A disagreement between a report and the markers in source. It points at the Check's
/// declaration, because by counts the core cannot tell which marker matched nothing; a Check id
/// that nothing declares points at the suite folder.
fn mismatch_finding(survey: &Survey, suite: &Suite, id: &str, detail: &str) -> Finding {
    let (file, line) = match survey.workspace.model.check(id) {
        Some(check) => (check.file.clone(), Some(check.line)),
        None => (suite.path.clone(), None),
    };
    Finding {
        repository: survey.workspace.repository.model_repository.clone(),
        kind: "report and markers disagree",
        stops_merge: true,
        file,
        line,
        message: format!(
            "the launch of the suite `{}` for the Check `{id}`: {detail}. Put each marker on a test the runner lists, and mark each listed test in source",
            suite.name
        ),
    }
}

/// The local lane runs an owed Check unless it is a known fail, which runs again in CI, or a
/// `Reuse: never` Check, which runs in CI only.
fn runs_in_the_local_lane(evaluation: &Evaluation) -> bool {
    evaluation.state == State::Owed && !matches!(evaluation.reason, Some(reason::FAILED_ON_THESE_INPUTS) | Some(reason::RUNS_IN_CI))
}

/// Every facility the suite needs, proven before the launch. The error says why the suite
/// cannot run here.
fn prove_needs(workspace: &Workspace, home: &Home, suite: &Suite) -> Result<(), String> {
    for need in &suite.needs {
        launch::prove(&workspace.project, need, home.git.root())?;
    }
    Ok(())
}

/// The inputs hashed again after the launch, compared with the fingerprints the plan computed.
fn inputs_unchanged(home: &Home) -> bool {
    Tree::current(home.git).is_ok_and(|tree| tree.files_digest() == home.tree.files_digest())
}

fn context_not_applied(entries: &mut BTreeMap<String, Entry>, asked: &[String], detail: &str) {
    for id in asked {
        entries.insert(id.clone(), Entry::owed(reason::CONTEXT_NOT_APPLIED, detail.to_string()));
    }
}

fn no_result(entries: &mut BTreeMap<String, Entry>, asked: &[String], detail: &str) {
    for id in asked {
        entries.insert(id.clone(), Entry::owed(reason::NO_RESULT, detail.to_string()));
    }
}
