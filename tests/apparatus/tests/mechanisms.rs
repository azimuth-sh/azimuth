//! The behaviors of step 8 of docs/increments/alpha-14-mechanisms.md: a mechanism is a folder
//! under `azimuth/mechanisms/` with the files of a capability. Its Requirements and Checks are
//! read, linted, run and shown like a capability's. The example is the sample's library desk,
//! which keeps the count of a borrower's loans in memory: the mechanism `loan-count-cache`, and
//! `cache-fallback` nested in it.

use std::collections::BTreeSet;

use azimuth_tests::*;
use serde_json::Value;

#[path = "support/contexts_conditions.rs"]
mod contexts_conditions;
#[path = "support/contexts_launches.rs"]
mod contexts_launches;
use contexts_conditions::{component_table, start_components, under};
use contexts_launches::{applied, ids, launch_of, launches};

const MECHANISM: &str = "loan-count-cache";
const NESTED: &str = "loan-count-cache/cache-fallback";

const INTENT: &str = "azimuth/mechanisms/loan-count-cache/intent.md";
const VERIFICATION: &str = "azimuth/mechanisms/loan-count-cache/verification.md";
const README: &str = "azimuth/mechanisms/loan-count-cache/README.md";
const NESTED_INTENT: &str = "azimuth/mechanisms/loan-count-cache/cache-fallback/intent.md";
const NESTED_VERIFICATION: &str = "azimuth/mechanisms/loan-count-cache/cache-fallback/verification.md";
const REALIZATION: &str = "azimuth/mechanisms/loan-count-cache/realization.md";
const NESTED_REALIZATION: &str = "azimuth/mechanisms/loan-count-cache/cache-fallback/realization.md";
const TESTS: &str = "suites/desk-checks/loan-count.test";
const NESTED_TESTS: &str = "suites/desk-checks/cache-fallback.test";

const COUNTED: &str = "returned-book-is-counted-within-a-minute";
const COUNTED_CHECK: &str = "cached-count-follows-a-return";
const EXPIRES: &str = "cached-count-expires";
const FALLBACK: &str = "desk-counts-loans-without-the-cache";
const FALLBACK_CHECK: &str = "loans-are-counted-from-the-records";

const HEADING: &str = "### Requirement: returned-book-is-counted-within-a-minute\n";

const INTENT_TEXT: &str = "# Mechanism: loan-count-cache

The desk keeps the count of each borrower's loans in memory, so a loan is decided without reading the records.

### Requirement: returned-book-is-counted-within-a-minute
A returned book leaves the cached count within a minute.
Reason: a borrower must not be refused for a book that is back.

#### Scenario: cached-count-follows-a-return
A borrower returns a book. A minute later the cached count is one lower.
";

const VERIFICATION_TEXT: &str = "### Requirement: returned-book-is-counted-within-a-minute
#### Scenario: cached-count-follows-a-return
- Check: cached-count-follows-a-return
  Suite: desk-checks
  A minute after a return the desk counts one loan fewer.
";

const NESTED_INTENT_TEXT: &str = "# Mechanism: cache-fallback

### Requirement: desk-counts-loans-without-the-cache
The desk counts loans from the records when the cache does not answer.
Reason: a loan must be decided without the cache.

#### Scenario: loans-are-counted-from-the-records
The cache does not answer. The desk reads the records.
";

const NESTED_VERIFICATION_TEXT: &str = "### Requirement: desk-counts-loans-without-the-cache
#### Scenario: loans-are-counted-from-the-records
- Check: loans-are-counted-from-the-records
  Suite: desk-checks
  With the cache stopped the desk still counts the loans of a borrower.
";

const SECOND_REQUIREMENT: &str = "
### Requirement: cached-count-expires
A cached count is dropped after a minute.
Reason: an old count refuses a loan wrongly.
";

/// A `realization.md` with a file root for each of the Requirements.
fn write_roots(repo: &Repo, realization: &str, requirements: &[&str]) {
    let entries: String = requirements.iter().map(|id| format!("### Requirement: {id}\nUnit: file desk/lending.txt, in all\n")).collect();
    repo.write(realization, &entries);
}

fn marker(check: &str) -> String {
    format!("test: {check}\n# Check: {check}\noutcome: passed\n")
}

fn write_mechanism(repo: &Repo) {
    repo.write(INTENT, INTENT_TEXT);
    repo.write(VERIFICATION, VERIFICATION_TEXT);
    repo.write(TESTS, &marker(COUNTED_CHECK));
}

fn write_nested(repo: &Repo) {
    repo.write(NESTED_INTENT, NESTED_INTENT_TEXT);
    repo.write(NESTED_VERIFICATION, NESTED_VERIFICATION_TEXT);
    repo.write(NESTED_TESTS, &marker(FALLBACK_CHECK));
}

/// The sample with the mechanism `loan-count-cache`, committed.
fn cache() -> Repo {
    let repo = Repo::sample();
    write_mechanism(&repo);
    repo.commit_all("the loan count cache");
    repo
}

/// `cache()` with `cache-fallback` nested in it.
fn cache_with_fallback() -> Repo {
    let repo = cache();
    write_nested(&repo);
    repo.commit_all("the fallback of the cache");
    repo
}

/// `cache_with_fallback()` with a second Requirement in the outer mechanism.
fn two_requirements_and_a_fallback() -> Repo {
    let repo = cache_with_fallback();
    repo.append(INTENT, SECOND_REQUIREMENT);
    repo.commit_all("a second Requirement of the cache");
    repo
}

fn entry(status: &Value, id: &str) -> Value {
    let found = requirement_in(status, id).cloned();
    assert!(found.is_some(), "status does not list {id}: {status:#}");
    found.unwrap_or_default()
}

fn put_on_top(repo: &Repo, file: &str, lines: &str) {
    let text = repo.read(file);
    repo.write(file, &format!("{lines}\n{text}"));
}

#[track_caller]
fn expect_review(status: &Value, requirement: &str, state: &str) {
    assert_eq!(entry(status, requirement)["review"]["state"], state, "{requirement}: {status:#}");
}

/// One error of the reading names the id, in one of the two files that declare it.
fn expect_duplicate(repo: &Repo, id: &str, files: [&str; 2]) {
    let document = repo.expect_reading_error(None, None);
    let errors = document["errors"].as_array().cloned().unwrap_or_default();
    assert!(
        errors.iter().any(|error| files.iter().any(|file| error["file"] == *file)
            && error["message"].as_str().is_some_and(|message| message.contains(id))),
        "no error names {id} in {files:?}: {document:#}"
    );
}

fn on_branch(repo: &Repo) {
    repo.git(&["checkout", "--quiet", "-b", "change"]);
}

fn diff(repo: &Repo) -> Value {
    let output = repo.azimuth(&["change", "diff", "--json"]);
    output.expect_status(0);
    let document = output.json();
    assert_eq!(document["format"], "change-2", "{document:#}");
    document
}

// Reading the folders

// behavior-alpha-14-mechanisms: The model is read from mechanism folders under `azimuth/mechanisms/`
#[test]
fn the_model_is_read_from_mechanism_folders() {
    let repo = cache();
    let status = repo.status_json();
    entry(&status, COUNTED);
    entry(&status, LOAN_LIMIT);
    assert_eq!(status["requirements"].as_array().map(Vec::len), Some(3), "{status:#}");
}

// behavior-alpha-14-mechanisms: A mechanism folder holds its Requirements in `intent.md` and its Checks in `verification.md`, read as a capability's are
#[test]
fn a_mechanisms_requirements_and_checks_are_read_from_its_two_files() {
    let repo = cache();
    let status = repo.status_json();
    let scenarios = entry(&status, COUNTED)["scenarios"].clone();
    assert_eq!(scenarios[0]["id"], COUNTED_CHECK, "{status:#}");
    assert_eq!(scenarios[0]["checks"][0]["id"], COUNTED_CHECK, "{status:#}");
    let check = repo.check_show(COUNTED_CHECK);
    assert_eq!(check["requirement"], COUNTED, "{check:#}");
    assert_eq!(check["scenario"], COUNTED_CHECK, "{check:#}");
    assert_eq!(check["suite"], "desk-checks", "{check:#}");
    assert_eq!(check["claim"], "A minute after a return the desk counts one loan fewer.", "{check:#}");
}

// behavior-alpha-14-mechanisms: A mechanism folder nested in another mechanism folder is read
#[test]
fn a_nested_mechanism_folder_is_read() {
    let repo = cache_with_fallback();
    let status = repo.status_json();
    assert_eq!(entry(&status, FALLBACK)["mechanism"], NESTED, "{status:#}");
    assert_eq!(entry(&status, COUNTED)["mechanism"], MECHANISM, "{status:#}");
    assert_eq!(repo.check_show(FALLBACK_CHECK)["requirement"], FALLBACK);

    let deeper = Repo::sample();
    deeper.write("azimuth/mechanisms/storage/records/cache-fallback/intent.md", NESTED_INTENT_TEXT);
    let status = deeper.status_json();
    assert_eq!(entry(&status, FALLBACK)["mechanism"], "storage/records/cache-fallback", "{status:#}");
}

// behavior-alpha-14-mechanisms: An `intent.md` that opens with `# Mechanism: <name>` and a purpose in prose is read with no reading error and no finding
#[test]
fn the_heading_and_the_purpose_of_a_mechanism_are_no_error_and_no_finding() {
    let repo = cache_with_fallback();
    assert!(repo.read(INTENT).starts_with("# Mechanism: loan-count-cache\n\nThe desk keeps"));
    let findings = repo.lint_findings(0);
    assert!(findings.is_empty(), "{findings:#?}");
    let status = repo.status_json();
    entry(&status, COUNTED);
    entry(&status, FALLBACK);
}

// Ids

// behavior-alpha-14-mechanisms: A Requirement in a mechanism and a Requirement in a capability with one id are a reading error
#[test]
fn one_requirement_id_in_a_mechanism_and_a_capability_is_a_reading_error() {
    let repo = cache();
    repo.replace(INTENT, COUNTED, LOAN_LIMIT);
    repo.remove(VERIFICATION);
    expect_duplicate(&repo, LOAN_LIMIT, [INTENT, LENDING_SPEC]);
}

// behavior-alpha-14-mechanisms: Two Requirements with one id in two mechanisms are a reading error
#[test]
fn one_requirement_id_in_two_mechanisms_is_a_reading_error() {
    let repo = cache_with_fallback();
    let other = "azimuth/mechanisms/return-queue/intent.md";
    repo.write(other, &format!("# Mechanism: return-queue\n\n{HEADING}A return waits in a queue.\n"));
    expect_duplicate(&repo, COUNTED, [INTENT, other]);
}

// behavior-alpha-14-mechanisms: A Requirement id of a pattern that is also the id of a Requirement in a mechanism is a reading error
#[test]
fn a_patterns_requirement_id_that_a_mechanism_holds_is_a_reading_error() {
    let repo = cache();
    let pattern = "azimuth/patterns/caching/intent.md";
    repo.write(pattern, &format!("{HEADING}A cached value follows its source.\n\n#### Scenario: source-changes\nThe source changes and the cached value follows.\n"));
    expect_duplicate(&repo, COUNTED, [INTENT, pattern]);
}

// behavior-alpha-14-mechanisms: A Check in a mechanism and a Check in a capability with one id are a reading error
#[test]
fn one_check_id_in_a_mechanism_and_a_capability_is_a_reading_error() {
    let repo = cache();
    repo.replace(VERIFICATION, &format!("- Check: {COUNTED_CHECK}"), &format!("- Check: {SIXTH_LOAN}"));
    expect_duplicate(&repo, SIXTH_LOAN, [VERIFICATION, LENDING_VERIFICATION]);
}

// Conditions, lint and runs

// behavior-alpha-14-mechanisms: A `Context:` line under a Requirement of a mechanism gives the launch of its Checks that condition
#[test]
fn a_condition_of_a_mechanisms_requirement_is_the_condition_of_its_checks_launch() {
    let repo = cache();
    repo.write("azimuth/execution-context.toml", "[desk.cache]\ntype = \"boolean\"\ncomponents = [\"api\"]\n");
    repo.append(PROJECT_FILE, &component_table("api", &["all"], "/internal/azimuth"));
    start_components(&repo, &["api"]);
    under(&repo, INTENT, HEADING, &["Context: desk.cache=false"]);
    repo.commit_all("the cache is promised with the cache off");
    applied(&repo);
    assert!(repo.lint_findings(0).is_empty());

    let document = repo.run_json(&[], 0);
    assert_eq!(state_of(&document, COUNTED_CHECK), "passed", "{document:#}");
    let all = launches(&repo);
    assert_eq!(all.len(), 2, "{all:#?}");
    assert_eq!(launch_of(&all, &[("desk.cache", "false")]).checks(), ids(&[COUNTED_CHECK]));
    assert_eq!(launch_of(&all, &[]).checks(), ids(&ALL_CHECKS));
}

// behavior-alpha-14-mechanisms: A Check of a mechanism with no marked test is a lint finding
#[test]
fn a_mechanisms_check_with_no_marked_test_is_a_lint_finding() {
    let repo = cache();
    repo.replace(TESTS, &format!("# Check: {COUNTED_CHECK}\n"), "");
    let line = repo.line_of(VERIFICATION, "- Check: ");
    let findings = repo.lint_findings(1);
    let found = findings_at(&findings, VERIFICATION, Some(line));
    assert_eq!(found.len(), 1, "{findings:#?}");
    assert!(found[0]["message"].as_str().is_some_and(|message| message.contains(COUNTED_CHECK)), "{findings:#?}");
    assert_eq!(findings.len(), 1, "{findings:#?}");
}

// behavior-alpha-14-mechanisms: `azimuth run` runs an owed Check of a mechanism
#[test]
fn run_runs_an_owed_check_of_a_mechanism() {
    let repo = cache_with_fallback();
    let document = repo.run_json(&[], 0);
    for check in [COUNTED_CHECK, FALLBACK_CHECK] {
        assert_eq!(state_of(&document, check), "passed", "{document:#}");
        assert!(repo.requested_checks().contains(check), "{check} was not asked for");
        assert_eq!(repo.results_of(check).len(), 1, "{check} has no single result");
    }
}

// behavior-alpha-14-mechanisms: `azimuth check run <id>` runs a Check of a mechanism
#[test]
fn check_run_runs_a_check_of_a_mechanism() {
    let repo = cache();
    let output = repo.azimuth(&["check", "run", COUNTED_CHECK, "--json"]);
    output.expect_status(0);
    let document = output.json();
    assert_eq!(document["format"], "run-1", "{document:#}");
    assert_eq!(state_of(&document, COUNTED_CHECK), "passed", "{document:#}");
    assert_eq!(repo.requested_checks(), ids(&[COUNTED_CHECK]));
}

// Declarations

// behavior-alpha-14-mechanisms: A declaration at the top of a mechanism's `verification.md` applies to every Requirement of that mechanism
#[test]
fn a_declaration_at_the_top_applies_to_every_requirement_of_the_mechanism() {
    let repo = cache();
    repo.append(INTENT, &format!("{SECOND_REQUIREMENT}\n#### Scenario: idle-count-is-dropped\nA count nobody asks for is dropped.\n"));
    put_on_top(&repo, VERIFICATION, "Checks: required\nReview: required\n");
    write_roots(&repo, REALIZATION, &[COUNTED, EXPIRES]);
    let status = repo.status_json();
    expect_review(&status, COUNTED, "owed");
    expect_review(&status, EXPIRES, "owed");
    expect_review(&status, LOAN_LIMIT, "not reviewed");
    let findings = repo.lint_findings(1);
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert!(findings[0]["message"].as_str().is_some_and(|message| message.contains("idle-count-is-dropped")), "{findings:#?}");
}

// behavior-alpha-14-mechanisms: A declaration at the top of a mechanism's `verification.md` applies to every Requirement of the mechanisms nested in it
#[test]
fn a_declaration_at_the_top_applies_to_the_nested_mechanisms() {
    let repo = cache_with_fallback();
    repo.append(NESTED_INTENT, "\n#### Scenario: cache-returns-later\nThe cache answers again and the desk uses it.\n");
    put_on_top(&repo, VERIFICATION, "Checks: required\nReview: required\n");
    write_roots(&repo, REALIZATION, &[COUNTED]);
    write_roots(&repo, NESTED_REALIZATION, &[FALLBACK]);
    let status = repo.status_json();
    expect_review(&status, FALLBACK, "owed");
    expect_review(&status, LATE_FINE, "not reviewed");
    let findings = repo.lint_findings(1);
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert!(findings[0]["message"].as_str().is_some_and(|message| message.contains("cache-returns-later")), "{findings:#?}");
}

// behavior-alpha-14-mechanisms: A nested mechanism cannot turn off a declaration of a mechanism above it
#[test]
fn a_nested_mechanism_cannot_turn_off_a_declaration_above_it() {
    let repo = cache_with_fallback();
    put_on_top(&repo, VERIFICATION, "Checks: required\nReview: required\n");
    // A declaration of its own takes nothing away.
    put_on_top(&repo, NESTED_VERIFICATION, "Checks: required\n");
    expect_review(&repo.status_json(), FALLBACK, "owed");

    for line in ["Review: not required", "Checks: not required"] {
        let off = cache_with_fallback();
        put_on_top(&off, VERIFICATION, "Checks: required\nReview: required\n");
        put_on_top(&off, NESTED_VERIFICATION, line);
        off.expect_reading_error(Some(NESTED_VERIFICATION), Some(1));
    }
}

// Status and show

// behavior-alpha-14-mechanisms: `azimuth status` lists a Requirement of a mechanism that has less than full evidence
#[test]
fn status_lists_an_incomplete_requirement_of_a_mechanism() {
    let repo = cache();
    repo.replace(TESTS, "outcome: passed", "outcome: failed");
    repo.run_json(&[], 1);
    let output = repo.azimuth(&["status"]);
    output.expect_status(0);
    assert!(output.stdout.contains(COUNTED), "{}", output.stdout);
    assert!(output.stdout.contains("failed on these inputs"), "{}", output.stdout);
    assert!(!output.stdout.contains(LOAN_LIMIT), "a proven Requirement was listed:\n{}", output.stdout);
}

// behavior-alpha-14-mechanisms: A Requirement of a mechanism has `mechanism` in its `status-2` entry, the folder path under `azimuth/mechanisms`
#[test]
fn a_mechanisms_requirement_has_its_folder_path_as_mechanism() {
    let repo = cache_with_fallback();
    let status = repo.status_json();
    assert_eq!(entry(&status, COUNTED)["mechanism"], MECHANISM, "{status:#}");
    assert_eq!(entry(&status, FALLBACK)["mechanism"], NESTED, "{status:#}");
}

// behavior-alpha-14-mechanisms: The `status-2` entry of a Requirement of a mechanism has no `capability`
#[test]
fn a_mechanisms_requirement_has_no_capability() {
    let repo = cache_with_fallback();
    let status = repo.status_json();
    for id in [COUNTED, FALLBACK] {
        let found = entry(&status, id);
        assert!(found.get("capability").is_none(), "{found:#}");
    }
}

// behavior-alpha-14-mechanisms: The `status-2` entry of a Requirement of a capability has no `mechanism`
#[test]
fn a_capabilitys_requirement_has_no_mechanism_beside_a_mechanism() {
    let repo = cache();
    let status = repo.status_json();
    entry(&status, COUNTED);
    for (id, capability) in [(LOAN_LIMIT, "lending"), (LATE_FINE, "desk/returns")] {
        let found = entry(&status, id);
        assert_eq!(found["capability"], capability, "{found:#}");
        assert!(found.get("mechanism").is_none(), "{found:#}");
    }
}

// behavior-alpha-14-mechanisms: The `requirement-2` document of a Requirement of a mechanism holds `mechanism`
#[test]
fn the_requirement_document_of_a_mechanisms_requirement_holds_mechanism() {
    let repo = cache_with_fallback();
    for (id, mechanism) in [(COUNTED, MECHANISM), (FALLBACK, NESTED)] {
        let output = repo.azimuth(&["requirement", "show", id, "--json"]);
        output.expect_status(0);
        let document = output.json();
        assert_eq!(document["format"], "requirement-2", "{document:#}");
        assert_eq!(document["mechanism"], mechanism, "{document:#}");
        assert!(document.get("capability").is_none(), "{document:#}");
    }
}

// behavior-alpha-14-mechanisms: `azimuth status` shows no state for a mechanism, only for its Requirements
#[test]
fn status_shows_states_of_requirements_and_none_of_a_mechanism() {
    let repo = cache();
    // One Requirement of the mechanism is proven and one has a Scenario nothing proves.
    repo.append(INTENT, &format!("{SECOND_REQUIREMENT}\n#### Scenario: idle-count-is-dropped\nA count nobody asks for is dropped.\n"));
    put_on_top(&repo, VERIFICATION, "Checks: required\n");
    repo.run_json(&[], 0);
    let status = repo.status_json();
    assert_eq!(entry(&status, COUNTED)["state"], "proven", "{status:#}");
    assert_eq!(entry(&status, EXPIRES)["state"], "incomplete", "{status:#}");
    let listed: BTreeSet<String> = status["requirements"]
        .as_array()
        .unwrap_or_else(|| panic!("no requirements: {status:#}"))
        .iter()
        .map(|found| found["id"].as_str().unwrap_or_default().to_string())
        .collect();
    assert_eq!(listed, set_of(&[LOAN_LIMIT, LATE_FINE, COUNTED, EXPIRES]), "{status:#}");
    assert!(status.get("mechanisms").is_none(), "{status:#}");
    repo.azimuth(&["requirement", "show", MECHANISM]).expect_status(2);
}

// behavior-alpha-14-mechanisms: A `Mechanism:` line changes nothing in the status of the Requirement that holds it
#[test]
fn a_mechanism_line_leaves_the_status_of_its_requirement_as_it_is() {
    // The mechanism's one Check fails, so a state taken from the mechanism would show.
    let [without, with] = ["Unit: file desk/lending.txt, in all\n", "Unit: file desk/lending.txt, in all\nMechanism: loan-count-cache\n"].map(|lines| {
        let repo = Repo::sample();
        write_mechanism(&repo);
        repo.replace(TESTS, "outcome: passed", "outcome: failed");
        repo.write("azimuth/capabilities/lending/realization.md", &format!("### Requirement: {LOAN_LIMIT}\n{lines}"));
        repo.commit_all("the loan count cache");
        repo.run_json(&[], 1);
        let status = repo.status_json();
        assert_ne!(entry(&status, COUNTED)["state"], "proven", "{status:#}");
        let held = entry(&status, LOAN_LIMIT);
        [held["state"].clone(), held["review"].clone()]
    });
    assert_eq!(without[0], "proven");
    assert_eq!(with, without);
}

// The change

// behavior-alpha-14-mechanisms: A Requirement added in a mechanism is on the added list of `change-2`
#[test]
fn a_requirement_added_in_a_mechanism_is_on_the_added_list() {
    let repo = cache();
    on_branch(&repo);
    repo.append(INTENT, SECOND_REQUIREMENT);
    write_nested(&repo);
    repo.commit_all("add two Requirements");
    let document = diff(&repo);
    let added: BTreeSet<String> = strings_of(&document["requirements"]["added"]).into_iter().collect();
    assert_eq!(added, set_of(&[EXPIRES, FALLBACK]), "{document:#}");
}

// behavior-alpha-14-mechanisms: A change to a mechanism's `intent.md` is class D
#[test]
fn a_change_to_a_mechanisms_intent_is_class_d() {
    for (file, purpose) in [(INTENT, "without reading the records."), (NESTED_INTENT, "# Mechanism: cache-fallback\n")] {
        let repo = cache_with_fallback();
        on_branch(&repo);
        // Only prose above the first Requirement changes, so the path alone decides the class.
        repo.replace(file, purpose, &format!("{purpose}\nThe records stay the truth.\n"));
        repo.commit_all("say more of the purpose");
        let document = diff(&repo);
        assert_eq!(document["class"], "D", "{file}: {document:#}");
    }
}

// behavior-alpha-14-mechanisms: A change to a mechanism's `verification.md` is class C
#[test]
fn a_change_to_a_mechanisms_verification_is_class_c() {
    for (file, claim) in [(VERIFICATION, "one loan fewer."), (NESTED_VERIFICATION, "the loans of a borrower.")] {
        let repo = cache_with_fallback();
        on_branch(&repo);
        repo.replace(file, claim, "what the records hold.");
        repo.commit_all("reword a claim");
        let document = diff(&repo);
        assert_eq!(document["class"], "C", "{file}: {document:#}");
    }
}

// behavior-alpha-14-mechanisms: A change to a mechanism's `README.md` is class A
#[test]
fn a_change_to_a_mechanisms_readme_is_class_a() {
    let repo = cache();
    repo.write(README, "Why the desk caches loan counts.\n");
    repo.commit_all("explain the cache");
    on_branch(&repo);
    // Words that would be read in a model file are prose here.
    repo.append(README, "\nReview: required\n### Requirement: stray-requirement\n");
    repo.commit_all("explain more");
    let document = diff(&repo);
    assert_eq!(document["class"], "A", "{document:#}");
    assert!(strings_of(&document["requirements"]["added"]).is_empty(), "{document:#}");
    assert!(requirement_in(&repo.status_json(), "stray-requirement").is_none());
}

// behavior-alpha-14-mechanisms: A declaration removed from the top of a mechanism gives one `rigor_lowered` entry for each Requirement whose required evidence goes down
#[test]
fn a_declaration_removed_from_the_top_of_a_mechanism_lowers_rigor_for_each_requirement() {
    let repo = two_requirements_and_a_fallback();
    put_on_top(&repo, VERIFICATION, "Checks: required\n");
    // This Requirement declares it for itself too, so its required evidence does not go down.
    under(&repo, VERIFICATION, HEADING, &["Checks: required"]);
    repo.commit_all("require Checks of the cache");
    on_branch(&repo);
    repo.replace(VERIFICATION, "Checks: required\n\n", "");
    repo.commit_all("no longer require Checks of the whole cache");
    let document = diff(&repo);
    assert_eq!(document["class"], "D", "{document:#}");
    let mut lowered = document["rigor_lowered"].as_array().cloned().unwrap_or_else(|| panic!("not a list: {document:#}"));
    lowered.sort_by_key(|found| found["requirement"].as_str().unwrap_or_default().to_string());
    assert_eq!(
        lowered,
        vec![json!({ "kind": "checks", "requirement": EXPIRES }), json!({ "kind": "checks", "requirement": FALLBACK })],
        "{document:#}"
    );
}

// Patterns

// behavior-alpha-14-mechanisms: A Requirement in a mechanism with a `Pattern: <name>` line is a use of that pattern
#[test]
fn a_mechanisms_requirement_that_names_a_pattern_is_a_use_of_it() {
    let repo = cache();
    repo.write(
        "azimuth/patterns/caching/expiring-value/intent.md",
        "Term: value. what is kept\n\n### Requirement: kept-value-expires\nA kept *value* is dropped in time.\nReason: an old value misleads.\n\n#### Scenario: old-value-is-dropped\nNobody asks for a *value* for a while. It is dropped.\n",
    );
    repo.write(
        "azimuth/patterns/caching/expiring-value/verification.md",
        "### Requirement: kept-value-expires\n#### Scenario: old-value-is-dropped\nAn old *value* is no longer there.\n",
    );
    repo.append(INTENT, &format!("\n### Requirement: {EXPIRES}\nPattern: expiring-value\nFill: value. the count of a borrower's loans\n"));
    repo.append(VERIFICATION, &format!("\n### Requirement: {EXPIRES}\n#### Scenario: old-value-is-dropped\n- Check: cached-count-is-dropped\n  Suite: desk-checks\n"));
    repo.write("suites/desk-checks/expiry.test", &marker("cached-count-is-dropped"));
    // The Check takes the pattern's claim, so its suite says the door.
    repo.replace(PROJECT_FILE, "name = \"desk-checks\"\n", "name = \"desk-checks\"\nabout = \"The desk from its build.\"\n");

    let findings = repo.lint_findings(0);
    assert!(findings.is_empty(), "{findings:#?}");
    let status = repo.status_json();
    assert_eq!(entry(&status, EXPIRES)["pattern"], "expiring-value", "{status:#}");
    assert_eq!(status["patterns"][0]["uses"], serde_json::json!([EXPIRES]), "{status:#}");
    let check = repo.check_show("cached-count-is-dropped");
    assert_eq!(check["requirement"], EXPIRES, "{check:#}");
    assert_eq!(check["claim"], "An old value (the count of a borrower's loans) is no longer there.", "{check:#}");
}
