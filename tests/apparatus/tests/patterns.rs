//! The behaviors of docs/increments/patterns.md: a pattern is a folder under `azimuth/patterns/`
//! that several modules keep, and a use is a Requirement in a module that names it. The examples
//! are the invented payouts product: the pattern `rate-limiting` and two modules that use it, one
//! for payout creation and one for balance reads.
//!
//! Text for a person is not a promise, so the tests of text output look for the facts a behavior
//! names. The JSON documents and the exit statuses are promises, and their fields are asserted
//! exactly.

use std::collections::BTreeSet;

use azimuth_tests::*;
use serde_json::{json, Value};

const PATTERN: &str = "rate-limiting";
const PATTERN_REQUIREMENT: &str = "requests-are-rate-limited";
const AT_LIMIT: &str = "request-at-the-limit-is-served";
const OVER_LIMIT: &str = "request-over-the-limit-is-refused";

const CREATION: &str = "payout-creation-is-rate-limited";
const BALANCE: &str = "balance-read-is-rate-limited";
const REPLAY: &str = "replayed-creation-is-counted";

const CREATE_AT: &str = "create-payout-at-the-limit-is-served";
const CREATE_OVER: &str = "create-payout-over-the-limit-is-refused";
const CREATE_REPLAY: &str = "creation-replay-counts-toward-the-limit";
const READ_AT: &str = "read-balance-at-the-limit-is-served";
const READ_OVER: &str = "read-balance-over-the-limit-is-refused";

const PATTERN_FOLDER: &str = "azimuth/patterns/limits/rate-limiting";
const PATTERN_SPEC: &str = "azimuth/patterns/limits/rate-limiting/intent.md";
const PATTERN_VERIFICATION: &str = "azimuth/patterns/limits/rate-limiting/verification.md";
const PATTERN_REALIZATION: &str = "azimuth/patterns/limits/rate-limiting/realization.md";
const PATTERN_README: &str = "azimuth/patterns/limits/rate-limiting/README.md";
const CREATION_SPEC: &str = "azimuth/capabilities/payouts/creation/intent.md";
const CREATION_VERIFICATION: &str = "azimuth/capabilities/payouts/creation/verification.md";
const CREATION_REALIZATION: &str = "azimuth/capabilities/payouts/creation/realization.md";
const BALANCE_REALIZATION: &str = "azimuth/capabilities/payouts/balance/realization.md";
const BALANCE_SPEC: &str = "azimuth/capabilities/payouts/balance/intent.md";
const BALANCE_VERIFICATION: &str = "azimuth/capabilities/payouts/balance/verification.md";
const CREATION_TESTS: &str = "suites/api-tests/creation.test";
const BALANCE_TESTS: &str = "suites/api-tests/balance.test";

const ABOUT: &str = "The API from its build, on a real Postgres. The bank never runs; a stand-in answers in its place.";

const PATTERN_SPEC_TEXT: &str = "Term: caller. whoever sends requests, known by an identity
Term: limit. how many requests one caller may make in a window
Term: window. the span of time in which requests are counted

### Requirement: requests-are-rate-limited
A *caller* may make up to the *limit* of requests in any *window*. A request beyond the *limit* in a *window* is refused.
Reason: one caller must not slow every other caller.

#### Scenario: request-at-the-limit-is-served
A *caller* makes exactly the *limit* of requests in a *window*.
Every one of them is served.

#### Scenario: request-over-the-limit-is-refused
A *caller* makes one request more than the *limit* in a *window*.
The extra request is refused and the others are served.
";

const PATTERN_VERIFICATION_TEXT: &str = "### Requirement: requests-are-rate-limited
#### Scenario: request-at-the-limit-is-served
A *caller* that makes exactly the *limit* of requests in a *window* gets every one served.

#### Scenario: request-over-the-limit-is-refused
A request beyond the *limit* in a *window* is refused and the others are served.
";

const OWN_PROSE: &str = "Creations are counted before the bank is asked.";

const CREATION_SPEC_TEXT: &str = "### Requirement: payout-creation-is-rate-limited
Pattern: rate-limiting
Fill: caller. a partner, known by its API key
Fill: limit. 100 payout creations
Fill: window. one minute

Creations are counted before the bank is asked.

#### Scenario: replayed-creation-is-counted
A partner sends a creation again with the same idempotency key. The replay counts toward the limit like any request, although it creates nothing.
";

const CREATION_VERIFICATION_TEXT: &str = "### Requirement: payout-creation-is-rate-limited
#### Scenario: request-at-the-limit-is-served
- Check: create-payout-at-the-limit-is-served
  Suite: api-tests

#### Scenario: request-over-the-limit-is-refused
- Check: create-payout-over-the-limit-is-refused
  Suite: api-tests

#### Scenario: replayed-creation-is-counted
- Check: creation-replay-counts-toward-the-limit
  Suite: api-tests
  A replayed creation counts toward the limit although it creates nothing.
";

const BALANCE_SPEC_TEXT: &str = "### Requirement: balance-read-is-rate-limited
Pattern: rate-limiting
Fill: caller. a partner, known by its API key
Fill: limit. 600 balance reads
Fill: window. one minute
";

const OWN_BALANCE_CLAIM: &str = "Through the API, the 601st balance read in a minute answers 429 with a Retry-After header.";

const BALANCE_VERIFICATION_TEXT: &str = "### Requirement: balance-read-is-rate-limited
#### Scenario: request-at-the-limit-is-served
- Check: read-balance-at-the-limit-is-served
  Suite: api-tests

#### Scenario: request-over-the-limit-is-refused
- Check: read-balance-over-the-limit-is-refused
  Suite: api-tests
  Through the API, the 601st balance read in a minute answers 429 with a Retry-After header.
";

const CREATE_AT_CLAIM: &str = "A caller (a partner, known by its API key) that makes exactly the limit (100 payout creations) of requests in a window (one minute) gets every one served.";
const ASSEMBLED_STATEMENT: &str = "A caller (a partner, known by its API key) may make up to the limit (100 payout creations) of requests in any window (one minute).";
const LATER_USE_IN_STATEMENT: &str = "A request beyond the limit in a window is refused.";

fn marker(check: &str) -> String {
    format!("test: {check}\n# Check: {check}\noutcome: passed\n")
}

/// The sample with the pattern `rate-limiting` and its two uses, committed. The suite `api-tests`
/// carries an `about`. Payout creation takes all three Scenarios, two Checks with no prose and one
/// with prose of its own. Balance reads has a Check with no prose under the first Scenario and a
/// Check with prose of its own under the second. The pattern requires no review, so no
/// `realization.md`.
fn uses() -> Repo {
    let repo = Repo::sample();
    repo.add_text_suite("api-tests", "");
    repo.replace(PROJECT_FILE, "name = \"api-tests\"\n", &format!("name = \"api-tests\"\nabout = \"{ABOUT}\"\n"));
    repo.write(PATTERN_SPEC, PATTERN_SPEC_TEXT);
    repo.write(PATTERN_VERIFICATION, PATTERN_VERIFICATION_TEXT);
    repo.write(CREATION_SPEC, CREATION_SPEC_TEXT);
    repo.write(CREATION_VERIFICATION, CREATION_VERIFICATION_TEXT);
    repo.write(BALANCE_SPEC, BALANCE_SPEC_TEXT);
    repo.write(BALANCE_VERIFICATION, BALANCE_VERIFICATION_TEXT);
    repo.write(CREATION_TESTS, &(marker(CREATE_AT) + &marker(CREATE_OVER) + &marker(CREATE_REPLAY)));
    repo.write(BALANCE_TESTS, &(marker(READ_AT) + &marker(READ_OVER)));
    repo.commit_all("the rate-limiting pattern and its two uses");
    repo
}

/// `uses()` after every Check has run on this machine. The run's own status is not asserted here:
/// the tests that need the results assert what they show.
fn proven() -> Repo {
    let repo = uses();
    repo.azimuth(&["run"]);
    repo
}

/// The pattern declares a Realization Review, with a `realization.md` for it.
fn declare_pattern_realization(repo: &Repo) {
    repo.replace(
        PATTERN_VERIFICATION,
        "### Requirement: requests-are-rate-limited\n",
        "### Requirement: requests-are-rate-limited\nReview: required\n",
    );
    repo.write(
        PATTERN_REALIZATION,
        "### Requirement: requests-are-rate-limited\nThe shared limiter counts requests for each caller in each window.\nDecision: a refused request does not count.\n",
    );
}

fn uses_with_realization() -> Repo {
    let repo = uses();
    declare_pattern_realization(&repo);
    repo.commit_all("the pattern declares a Realization Review");
    repo
}

/// A `realization.md` with a file root for the Requirement.
fn write_root(repo: &Repo, realization: &str, requirement: &str) {
    repo.write(realization, &format!("### Requirement: {requirement}\nUnit: file desk/lending.txt, in all\n"));
}

/// A root for each of the two uses, which a pattern's roots do not reach.
fn root_the_uses(repo: &Repo) {
    write_root(repo, CREATION_REALIZATION, CREATION);
    write_root(repo, BALANCE_REALIZATION, BALANCE);
}

/// A root in the `realization.md` the pattern already has, and one for each use.
fn root_the_realized_pattern_and_its_uses(repo: &Repo) {
    repo.replace(
        PATTERN_REALIZATION,
        "### Requirement: requests-are-rate-limited\n",
        "### Requirement: requests-are-rate-limited\nUnit: file desk/lending.txt, in all\n",
    );
    root_the_uses(repo);
}

/// A second pattern that no module uses.
fn add_unused_pattern(repo: &Repo) {
    repo.write(
        "azimuth/patterns/refusal/fast-refusal/intent.md",
        "Term: share. the part of a dependency that one kind of request may hold\n\n### Requirement: requests-beyond-the-share-are-refused-at-once\nA request beyond the *share* is refused at once.\nReason: a held dependency must not hold the other requests.\n\n#### Scenario: request-beyond-the-share-is-refused\nA request arrives while the *share* is held. It is refused at once.\n",
    );
}

fn on_branch(repo: &Repo) {
    repo.git(&["checkout", "--quiet", "-b", "change"]);
}

fn give_prose(repo: &Repo, file: &str, check: &str, prose: &str) {
    repo.replace(file, &format!("- Check: {check}\n  Suite: api-tests\n"), &format!("- Check: {check}\n  Suite: api-tests\n  {prose}\n"));
}

fn status_text(repo: &Repo) -> String {
    let output = repo.azimuth(&["status"]);
    output.expect_status(0);
    output.text()
}

fn show_json(repo: &Repo, id: &str) -> Value {
    let output = repo.azimuth(&["requirement", "show", id, "--json"]);
    output.expect_status(0);
    let document = output.json();
    assert_eq!(document["format"], "requirement-2", "{document:#}");
    document
}

fn show_text(repo: &Repo, id: &str) -> String {
    let output = repo.azimuth(&["requirement", "show", id]);
    output.expect_status(0);
    output.text()
}

fn check_text(repo: &Repo, id: &str) -> String {
    let output = repo.azimuth(&["check", "show", id]);
    output.expect_status(0);
    output.text()
}

fn diff_json(repo: &Repo) -> Value {
    let output = repo.azimuth(&["change", "diff", "--json"]);
    output.expect_status(0);
    let document = output.json();
    assert_eq!(document["format"], "change-2", "{document:#}");
    document
}

fn diff_text(repo: &Repo) -> String {
    let output = repo.azimuth(&["change", "diff"]);
    output.expect_status(0);
    output.text()
}

fn class_of_diff(repo: &Repo) -> String {
    diff_json(repo)["class"].as_str().unwrap_or_default().to_string()
}

/// The entry of `patterns` in `status-2` for a pattern.
fn pattern_in(status: &Value, name: &str) -> Value {
    let patterns = patterns_of(status);
    let entry = patterns.iter().find(|entry| entry["name"] == name).cloned();
    assert!(entry.is_some(), "`patterns` has no entry named {name}: {status:#}");
    entry.unwrap_or_default()
}

fn patterns_of(status: &Value) -> Vec<Value> {
    assert!(status["patterns"].is_array(), "`status-2` has no `patterns` list: {status:#}");
    status["patterns"].as_array().cloned().unwrap_or_default()
}

fn pattern_names(status: &Value) -> BTreeSet<String> {
    patterns_of(status).iter().filter_map(|entry| entry["name"].as_str().map(str::to_string)).collect()
}

/// A Requirement entry of `status-2`.
fn req(status: &Value, id: &str) -> Value {
    let entry = requirement_in(status, id).cloned();
    assert!(entry.is_some(), "`requirements` has no entry for {id}: {status:#}");
    entry.unwrap_or_default()
}

/// A Scenario of a Requirement entry of `status-2`.
fn scenario_in(status: &Value, requirement: &str, scenario: &str) -> Value {
    let found = req(status, requirement)["scenarios"].as_array().cloned().unwrap_or_default().into_iter().find(|entry| entry["id"] == scenario);
    assert!(found.is_some(), "{requirement} lists no Scenario {scenario}: {status:#}");
    found.unwrap_or_default()
}

fn ids_of(value: &Value) -> BTreeSet<String> {
    strings_of(value).into_iter().collect()
}

fn finding_text(finding: &Value) -> String {
    format!("{} {}", finding["kind"].as_str().unwrap_or_default(), finding["message"].as_str().unwrap_or_default())
}

/// The findings in a file whose message holds every given word.
fn findings_naming<'a>(findings: &'a [Value], file: &str, words: &[&str]) -> Vec<&'a Value> {
    findings_at(findings, file, None).into_iter().filter(|finding| words.iter().all(|word| finding_text(finding).contains(word))).collect()
}

fn assert_lint_clean(repo: &Repo) {
    let findings = repo.lint_findings(0);
    assert!(findings.is_empty(), "{findings:#?}");
}

/// The first line of a text that holds the words.
fn line_with(text: &str, needle: &str) -> String {
    assert!(text.lines().any(|line| line.contains(needle)), "no line holds {needle:?}:\n{text}");
    text.lines().find(|line| line.contains(needle)).unwrap_or_default().to_string()
}

fn array_field(document: &Value, field: &str) -> Vec<Value> {
    assert!(document[field].is_array(), "no `{field}` list: {document:#}");
    document[field].as_array().cloned().unwrap_or_default()
}

fn text_field(document: &Value, field: &str) -> String {
    assert!(document[field].is_string(), "no `{field}`: {document:#}");
    document[field].as_str().unwrap_or_default().to_string()
}

fn first_at(text: &str, needle: &str) -> usize {
    assert!(text.contains(needle), "no {needle:?} in:\n{text}");
    text.find(needle).unwrap_or_default()
}

/// Writes a declaration line after the given text and returns the one `error-1` entry that names
/// the line.
fn misplaced(repo: &Repo, file: &str, after: &str, line: &str) -> Value {
    let text = repo.read(file);
    assert!(text.contains(after), "{file} does not contain {after:?}");
    let end = text.find(after).unwrap_or_default() + after.len();
    let number = text[..end].matches('\n').count() as u64 + 1;
    repo.replace(file, after, &format!("{after}{line}\n"));
    let document = repo.expect_reading_error(Some(file), Some(number));
    let entries: Vec<Value> = document["errors"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|error| error["file"] == file && error["line"].as_u64() == Some(number))
        .cloned()
        .collect();
    assert_eq!(entries.len(), 1, "{line:?} in {file}: {document:#}");
    entries[0].clone()
}

fn move_pattern_folder(repo: &Repo, to: &str) {
    std::fs::create_dir_all(repo.path(to).parent().unwrap()).unwrap();
    repo.git(&["mv", PATTERN_FOLDER, to]);
}

// The folder and the name of a pattern

// behavior-patterns: A folder under `azimuth/patterns/` is a pattern
#[test]
fn a_folder_under_the_patterns_folder_is_a_pattern() {
    let repo = uses();
    let status = repo.status_json();
    assert_eq!(pattern_names(&status), set_of(&[PATTERN]), "{status:#}");
    assert_eq!(pattern_in(&status, PATTERN)["requirement"], PATTERN_REQUIREMENT, "{status:#}");
}

// behavior-alpha-14-names: A pattern's folder holds `intent.md`, `verification.md` and `realization.md`, like a capability
#[test]
fn a_patterns_folder_holds_the_three_files_of_a_module() {
    let repo = uses_with_realization();
    root_the_realized_pattern_and_its_uses(&repo);
    let status = repo.status_json();
    let entry = pattern_in(&status, PATTERN);
    assert_eq!(entry["requirement"], PATTERN_REQUIREMENT, "the specification is read: {status:#}");
    assert_eq!(entry["review"]["state"], "owed", "the declared review of the specification is read: {status:#}");
    assert_eq!(repo.check_show(CREATE_AT)["claim"], CREATE_AT_CLAIM, "the claim stands in the verification");
    assert_lint_clean(&repo);
}

// behavior-patterns: A pattern's folder may hold a `README.md`, and the folder is still read
#[test]
fn a_patterns_folder_may_hold_a_readme_and_is_still_read() {
    let repo = uses();
    repo.write(
        PATTERN_README,
        "What the pattern is for, when to use it and when not.\n\nPattern: nothing\nFill: caller. nobody\nTerm: burst. nothing\n### Requirement: stray-requirement\n#### Scenario: stray-scenario\n",
    );
    assert_lint_clean(&repo);
    let status = repo.status_json();
    assert_eq!(pattern_names(&status), set_of(&[PATTERN]), "{status:#}");
    assert!(requirement_in(&status, "stray-requirement").is_none(), "the README was read as a model file: {status:#}");
}

// behavior-patterns: A pattern in a folder nested under another folder under `azimuth/patterns/` is found
#[test]
fn a_pattern_in_a_nested_folder_is_found() {
    let repo = uses();
    move_pattern_folder(&repo, "azimuth/patterns/storage/quotas/limits/rate-limiting");
    let status = repo.status_json();
    assert_eq!(pattern_names(&status), set_of(&[PATTERN]), "{status:#}");
    assert_lint_clean(&repo);
    add_unused_pattern(&repo);
    assert_eq!(repo.status_json()["patterns"].as_array().map(Vec::len), Some(2), "a pattern at another depth is found beside it");
}

// behavior-patterns: A pattern's name is its last folder name
#[test]
fn a_patterns_name_is_its_last_folder_name() {
    let repo = uses();
    repo.git(&["mv", PATTERN_FOLDER, "azimuth/patterns/limits/throttling"]);
    let status = repo.status_json();
    assert_eq!(pattern_names(&status), set_of(&["throttling"]), "{status:#}");
    for file in [CREATION_SPEC, BALANCE_SPEC] {
        repo.replace(file, "Pattern: rate-limiting", "Pattern: limits/throttling");
    }
    let findings = repo.lint_findings(1);
    assert!(!findings_naming(&findings, CREATION_SPEC, &["limits/throttling"]).is_empty(), "the whole path is not the name: {findings:#?}");
    for file in [CREATION_SPEC, BALANCE_SPEC] {
        repo.replace(file, "Pattern: limits/throttling", "Pattern: throttling");
    }
    assert_lint_clean(&repo);
}

// behavior-patterns: Moving a pattern's folder to another place under `azimuth/patterns/` renames nothing
#[test]
fn moving_a_patterns_folder_renames_nothing() {
    let repo = proven();
    let before_checks: BTreeSet<String> = status_checks(&repo.status_json()).keys().cloned().collect();
    move_pattern_folder(&repo, "azimuth/patterns/other/place/rate-limiting");
    assert_lint_clean(&repo);
    let status = repo.status_json();
    assert_eq!(pattern_names(&status), set_of(&[PATTERN]), "{status:#}");
    assert_eq!(pattern_in(&status, PATTERN)["requirement"], PATTERN_REQUIREMENT, "{status:#}");
    assert_eq!(req(&status, CREATION)["pattern"], PATTERN, "{status:#}");
    assert_eq!(status_checks(&status).keys().cloned().collect::<BTreeSet<_>>(), before_checks);
    assert_eq!(repo.check_show(CREATE_AT)["claim"], CREATE_AT_CLAIM);
}

// behavior-patterns: Two patterns with one name are a lint finding
#[test]
fn two_patterns_with_one_name_are_a_lint_finding() {
    let repo = uses();
    let spec = PATTERN_SPEC_TEXT.replace("requests-are-rate-limited", "requests-are-throttled");
    repo.write("azimuth/patterns/other/rate-limiting/intent.md", &spec);
    let findings = repo.lint_findings(1);
    let named: Vec<&Value> = findings.iter().filter(|finding| finding_text(finding).contains(PATTERN)).collect();
    assert!(!named.is_empty(), "no finding names the pattern: {findings:#?}");
    assert!(
        named.iter().any(|finding| finding["file"].as_str().is_some_and(|file| file.starts_with("azimuth/patterns/"))),
        "the finding names no file under azimuth/patterns/: {findings:#?}"
    );
}

// behavior-patterns: That finding compares the folders of `azimuth/patterns/` alone
#[test]
fn the_name_finding_compares_the_folders_of_the_patterns_folder_alone() {
    let repo = uses();
    repo.write("azimuth/capabilities/rate-limiting/intent.md", "### Requirement: rate-limiting-notes-are-kept\nThe notes on rate limits are kept.\nReason: a later change needs them.\n");
    repo.write("azimuth/patterns/organizing/rate-limiting/README.md", "A folder that only organizes.\n");
    assert_lint_clean(&repo);
}

// behavior-alpha-14-names: A pattern's `intent.md` holds its terms, then one Requirement with its Scenarios
#[test]
fn a_patterns_specification_holds_its_terms_then_one_requirement_with_its_scenarios() {
    let repo = uses();
    let document = show_json(&repo, PATTERN_REQUIREMENT);
    let text = document["text"].as_str().unwrap_or_default();
    assert!(text.contains("may make up to the"), "{document:#}");
    for scenario in [AT_LIMIT, OVER_LIMIT] {
        assert!(text.contains(scenario), "the Scenario {scenario} is not in the text: {document:#}");
    }
    assert_lint_clean(&repo);
}

// behavior-alpha-14-names: A pattern's `verification.md` holds the headings again, the declarations of the pattern's Requirement and, under each Scenario heading, its claim as plain prose
#[test]
fn a_patterns_verification_holds_the_declarations_of_its_requirement_beside_the_claims() {
    let repo = uses();
    repo.replace(
        PATTERN_VERIFICATION,
        "### Requirement: requests-are-rate-limited\n",
        "### Requirement: requests-are-rate-limited\nChecks: required\nReview: required, 2 reviewers\nFocus: can a caller take a second identity?\n",
    );
    write_root(&repo, PATTERN_REALIZATION, PATTERN_REQUIREMENT);
    root_the_uses(&repo);
    assert_lint_clean(&repo);
    let entry = pattern_in(&repo.status_json(), PATTERN);
    assert_eq!(entry["review"]["state"], "owed", "{entry:#}");
    assert_eq!(repo.check_show(CREATE_AT)["claim"], CREATE_AT_CLAIM, "a declaration is no part of a claim");
}

// behavior-alpha-14-names: A pattern's `verification.md` holds the headings again, the declarations of the pattern's Requirement and, under each Scenario heading, its claim as plain prose
#[test]
fn a_patterns_verification_holds_the_headings_again_and_a_claim_under_each_scenario() {
    let repo = uses();
    repo.replace(PATTERN_VERIFICATION, "gets every one served.", "is served in full.");
    assert_lint_clean(&repo);
    let claim = repo.check_show(CREATE_AT)["claim"].as_str().unwrap_or_default().to_string();
    assert!(claim.ends_with("is served in full."), "the claim is not the one under the heading: {claim}");
    let other = repo.check_show(CREATE_OVER)["claim"].as_str().unwrap_or_default().to_string();
    assert!(other.contains("is refused and the others are served"), "{other}");
}

#[test]
fn a_patterns_realization_holds_the_heading_its_roots_and_its_decisions() {
    let repo = uses();
    declare_pattern_realization(&repo);
    repo.append(PATTERN_REALIZATION, "- Root: the shared limiter\n");
    root_the_realized_pattern_and_its_uses(&repo);
    assert_lint_clean(&repo);
    let status = repo.status_json();
    assert_eq!(pattern_in(&status, PATTERN)["review"]["state"], "owed", "{status:#}");
}

// behavior-patterns: A pattern has no evidence of its own
#[test]
fn a_pattern_has_no_evidence_of_its_own() {
    let repo = uses();
    let status = repo.status_json();
    let entry = pattern_in(&status, PATTERN);
    assert!(entry.get("scenarios").is_none() && entry.get("checks").is_none(), "a pattern holds evidence: {entry:#}");
    repo.write("suites/api-tests/pattern.test", &marker(AT_LIMIT));
    let findings = repo.lint_findings(1);
    assert!(
        findings_naming(&findings, "suites/api-tests/pattern.test", &[AT_LIMIT]).len() == 1,
        "a marker of the pattern's Scenario names no Check: {findings:#?}"
    );
    repo.azimuth(&["check", "show", AT_LIMIT]).expect_status(2);
}

// behavior-alpha-14-names: A folder under `azimuth/patterns/` with no `intent.md` is not a pattern and only organizes
#[test]
fn a_folder_with_no_specification_is_not_a_pattern_and_only_organizes() {
    let repo = uses();
    repo.write("azimuth/patterns/limits/README.md", "The limits of a service.\n");
    repo.write("azimuth/patterns/limits/notes.md", "Pattern: nothing\n");
    assert_lint_clean(&repo);
    let status = repo.status_json();
    assert_eq!(pattern_names(&status), set_of(&[PATTERN]), "{status:#}");
}

// behavior-patterns: A pattern with no `verification.md` gives each of its Scenarios no claim, so a use's Check there has prose of its own
#[test]
fn a_pattern_with_no_verification_gives_each_scenario_no_claim() {
    let repo = uses();
    for (file, check, prose) in [
        (CREATION_VERIFICATION, CREATE_AT, "Through the API, a hundred creations in a minute are all accepted."),
        (CREATION_VERIFICATION, CREATE_OVER, "Through the API, the 101st creation in a minute answers 429."),
        (BALANCE_VERIFICATION, READ_AT, "Through the API, 600 balance reads in a minute are all answered."),
    ] {
        give_prose(&repo, file, check, prose);
    }
    repo.remove(PATTERN_VERIFICATION);
    assert_lint_clean(&repo);
    assert_eq!(repo.check_show(CREATE_AT)["claim"], "Through the API, a hundred creations in a minute are all accepted.");
    assert_eq!(repo.check_show(READ_OVER)["claim"], OWN_BALANCE_CLAIM);
}

// behavior-patterns: A pattern with no claim under one of its Scenarios gives that Scenario no claim, so a use's Check there has prose of its own
#[test]
fn a_scenario_with_no_claim_gives_a_use_a_check_with_prose_of_its_own() {
    let repo = uses();
    repo.replace(PATTERN_VERIFICATION, "A request beyond the *limit* in a *window* is refused and the others are served.\n", "");
    give_prose(&repo, CREATION_VERIFICATION, CREATE_OVER, "Through the API, the 101st creation in a minute answers 429.");
    assert_lint_clean(&repo);
    assert_eq!(repo.check_show(CREATE_OVER)["claim"], "Through the API, the 101st creation in a minute answers 429.");
    assert_eq!(repo.check_show(CREATE_AT)["claim"], CREATE_AT_CLAIM, "the other Scenario still has its claim");
}

// behavior-alpha-14-names: A pattern whose Requirement's review is not required is read with no `realization.md`
#[test]
fn a_pattern_declaring_no_realization_is_read_with_no_realization_file() {
    let repo = uses();
    assert!(!repo.path(PATTERN_REALIZATION).exists());
    assert_lint_clean(&repo);
    let status = repo.status_json();
    assert_eq!(pattern_in(&status, PATTERN)["review"]["state"], "not reviewed", "{status:#}");
}

// `Term:`, `Fill:` and the declaration words

fn without_fill(repo: &Repo, file: &str, term: &str) {
    let text = repo.read(file);
    let kept: Vec<&str> = text.lines().filter(|line| !line.starts_with(&format!("Fill: {term}."))).collect();
    repo.write(file, &(kept.join("\n") + "\n"));
}

// behavior-patterns: In a pattern, a line `Term: <word>. <definition>` names something a use fills in
#[test]
fn a_term_line_names_something_a_use_fills_in() {
    let repo = uses();
    assert_lint_clean(&repo);
    without_fill(&repo, CREATION_SPEC, "caller");
    let findings = repo.lint_findings(1);
    assert!(!findings_naming(&findings, CREATION_SPEC, &["caller"]).is_empty(), "a term the use leaves unfilled is not named: {findings:#?}");
    assert!(findings_at(&findings, BALANCE_SPEC, None).is_empty(), "{findings:#?}");
}

// behavior-alpha-14-names: `Term` is a declaration word in a pattern
#[test]
fn term_is_a_declaration_word_in_a_pattern() {
    let repo = uses();
    repo.replace(PATTERN_SPEC, "### Requirement: requests-are-rate-limited\n", "### Requirement: requests-are-rate-limited\nTem: burst. a spike\n");
    let line = repo.line_of(PATTERN_SPEC, "Tem: burst");
    let findings = repo.lint_findings(1);
    assert!(!findings_at(&findings, PATTERN_SPEC, Some(line)).is_empty(), "a near miss of `Term` in a pattern is not a finding: {findings:#?}");
}

// behavior-alpha-14-names: The `Term:` lines of a pattern stand at the top of its `intent.md`, above the first heading
#[test]
fn the_term_lines_of_a_pattern_stand_at_the_top_above_the_first_heading() {
    let repo = uses();
    repo.replace(PATTERN_SPEC, "Term: caller.", "Term: burst. a short spike of requests above the usual rate\nTerm: caller.");
    repo.replace(PATTERN_SPEC, "in any *window*.", "in any *window*, bursts included, each *burst* counting.");
    let findings = repo.lint_findings(1);
    for file in [CREATION_SPEC, BALANCE_SPEC] {
        assert!(!findings_naming(&findings, file, &["burst"]).is_empty(), "a term line at the top is not read: {findings:#?}");
    }
}

// behavior-alpha-14-names: A `Term:` line above the first Requirement of a pattern's `intent.md` is read as a term and not as prose
#[test]
fn a_term_line_above_the_first_requirement_is_read_as_a_term_and_not_as_prose() {
    let repo = uses();
    repo.replace(PATTERN_SPEC, "Term: window.", "Term: burst. a short spike of requests above the usual rate\nTerm: window.");
    let line = repo.line_of(PATTERN_SPEC, "Term: burst");
    let findings = repo.lint_findings(1);
    assert!(
        !findings_at(&findings, PATTERN_SPEC, Some(line)).is_empty(),
        "a term that the text never marks is a finding at its line only if the line is read as a term: {findings:#?}"
    );
}

// behavior-patterns: Other text above the first Requirement of a file stays prose, whatever it looks like
#[test]
fn other_text_above_the_first_requirement_of_a_file_stays_prose() {
    let repo = uses();
    repo.replace(
        LENDING_SPEC,
        "# Lending\n",
        "# Lending\n\nReuse: never\nPattern: no-such-pattern\nFill: caller. nobody\nReview: required\nContext: nothing\n",
    );
    repo.replace(
        PATTERN_SPEC,
        "Term: caller.",
        "Fill: caller. nobody\nPattern: no-such-pattern\nTerm: caller.",
    );
    assert_lint_clean(&repo);
    repo.status_json();
}

// behavior-alpha-14-names: A `Term:` line stands where it has a meaning above the first heading of a pattern's `intent.md`
#[test]
fn a_term_line_has_its_meaning_above_the_first_heading_of_a_patterns_specification() {
    let repo = uses();
    repo.replace(PATTERN_SPEC, "Term: caller.", "A word first, in prose.\n\nTerm: burst. a short spike of requests above the usual rate\nTerm: caller.");
    let line = repo.line_of(PATTERN_SPEC, "Term: burst");
    let findings = repo.lint_findings(1);
    assert!(!findings_at(&findings, PATTERN_SPEC, Some(line)).is_empty(), "{findings:#?}");
}

// behavior-alpha-14-names: A `Term:` line under a Requirement of a pattern's `intent.md` is a reading error
#[test]
fn a_term_line_under_a_requirement_of_a_pattern_is_a_reading_error() {
    let repo = uses();
    misplaced(&repo, PATTERN_SPEC, "### Requirement: requests-are-rate-limited\n", "Term: burst. a spike");
    let under_a_scenario = uses();
    misplaced(&under_a_scenario, PATTERN_SPEC, "#### Scenario: request-at-the-limit-is-served\n", "Term: burst. a spike");
}

// behavior-patterns: The message for a `Term:` line under a Requirement names the file and the place where the line belongs
#[test]
fn the_message_for_a_term_line_under_a_requirement_names_the_file_and_the_place() {
    let repo = uses();
    let error = misplaced(&repo, PATTERN_SPEC, "### Requirement: requests-are-rate-limited\n", "Term: burst. a spike");
    let message = error["message"].as_str().unwrap_or_default();
    assert!(message.contains("intent.md"), "the message does not name the file: {message}");
    assert!(message.contains("heading"), "the message does not name the place: {message}");
}

// behavior-alpha-14-names: `Pattern` is a declaration word
#[test]
fn pattern_is_a_declaration_word() {
    let repo = uses();
    misplaced(&repo, PATTERN_SPEC, "#### Scenario: request-at-the-limit-is-served\n", "Pattern: rate-limiting");
}

// behavior-alpha-14-names: `Fill` is a declaration word
#[test]
fn fill_is_a_declaration_word() {
    let repo = uses();
    misplaced(&repo, CREATION_SPEC, "#### Scenario: replayed-creation-is-counted\n", "Fill: caller. a partner");
}

// behavior-patterns: A line in a model file whose first word is one or two letters away from `Pattern` is a lint finding
#[test]
fn a_near_miss_of_pattern_is_a_lint_finding() {
    let repo = uses();
    repo.replace(LENDING_SPEC, "A borrower holds at most five loans at a time.\n", "A borrower holds at most five loans at a time.\nPatern: rate-limiting\n");
    let line = repo.line_of(LENDING_SPEC, "Patern:");
    let findings = repo.lint_findings(1);
    assert!(!findings_at(&findings, LENDING_SPEC, Some(line)).is_empty(), "{findings:#?}");
    let two_away = uses();
    two_away.replace(LENDING_SPEC, "A borrower holds at most five loans at a time.\n", "A borrower holds at most five loans at a time.\nPatrn: rate-limiting\n");
    let line = two_away.line_of(LENDING_SPEC, "Patrn:");
    assert!(!findings_at(&two_away.lint_findings(1), LENDING_SPEC, Some(line)).is_empty());
}

// behavior-patterns: A line in a model file whose first word is one or two letters away from `Fill` is a lint finding
#[test]
fn a_near_miss_of_fill_is_a_lint_finding() {
    let repo = uses();
    repo.replace(LENDING_SPEC, "A borrower holds at most five loans at a time.\n", "A borrower holds at most five loans at a time.\nFil: caller. a borrower\n");
    let line = repo.line_of(LENDING_SPEC, "Fil:");
    let findings = repo.lint_findings(1);
    assert!(!findings_at(&findings, LENDING_SPEC, Some(line)).is_empty(), "{findings:#?}");
    let two_away = uses();
    two_away.replace(LENDING_SPEC, "A borrower holds at most five loans at a time.\n", "A borrower holds at most five loans at a time.\nFi: caller. a borrower\n");
    let line = two_away.line_of(LENDING_SPEC, "Fi:");
    assert!(!findings_at(&two_away.lint_findings(1), LENDING_SPEC, Some(line)).is_empty());
}

fn module_with_a_term_line() -> Repo {
    let repo = uses();
    repo.replace(
        LENDING_SPEC,
        "A borrower holds at most five loans at a time.\n",
        "A borrower holds at most five loans at a time.\nTerm: loan. one book lent to one borrower\n",
    );
    repo
}

// behavior-alpha-14-names: In a capability, a `Term:` line stays prose
#[test]
fn in_a_module_a_term_line_stays_prose() {
    let repo = module_with_a_term_line();
    repo.status_json();
    assert_lint_clean(&repo);
    let above = uses();
    above.replace(LENDING_SPEC, "# Lending\n", "# Lending\n\nTerm: loan. one book lent to one borrower\n");
    above.status_json();
    assert_lint_clean(&above);
}

// behavior-alpha-14-names: In a capability, lint reads a `Term:` line as prose and knows no `Term`
#[test]
fn in_a_module_lint_reads_a_term_line_as_prose_and_knows_no_term() {
    let repo = module_with_a_term_line();
    repo.replace(LENDING_SPEC, "A loan is one book", "A *loan* is one book");
    let findings = repo.lint_findings(0);
    assert!(findings.is_empty(), "a module's term line or its italics were read as a term: {findings:#?}");
}

// behavior-alpha-14-names: In a capability, a `Term:` line draws no near-miss finding
#[test]
fn in_a_module_a_term_line_draws_no_near_miss_finding() {
    let repo = module_with_a_term_line();
    repo.append(LENDING_SPEC, "\nTerms: loan. one book lent to one borrower\nTrm: due. the day a book is returned by\n");
    let findings = repo.lint_findings(0);
    assert!(findings_at(&findings, LENDING_SPEC, None).is_empty(), "{findings:#?}");
}

// behavior-alpha-14-names: A `Pattern:` line stands where it has a meaning under a Requirement in a capability's `intent.md`
#[test]
fn a_pattern_line_has_its_meaning_under_a_requirement_in_a_modules_specification() {
    let repo = uses();
    let status = repo.status_json();
    assert_eq!(req(&status, CREATION)["pattern"], PATTERN, "{status:#}");
    assert_eq!(req(&status, BALANCE)["pattern"], PATTERN, "{status:#}");
}

// behavior-patterns: A `Pattern:` line under a Scenario is a reading error
#[test]
fn a_pattern_line_under_a_scenario_is_a_reading_error() {
    let repo = uses();
    misplaced(&repo, CREATION_SPEC, "#### Scenario: replayed-creation-is-counted\n", "Pattern: rate-limiting");
    let in_a_plain_module = uses();
    misplaced(&in_a_plain_module, RETURNS_SPEC, "#### Scenario: late-return-is-fined\n", "Pattern: rate-limiting");
}

// behavior-alpha-14-names: A `Pattern:` line under a Requirement of a pattern's `intent.md` is a reading error
#[test]
fn a_pattern_line_under_a_requirement_of_a_pattern_is_a_reading_error() {
    let repo = uses();
    misplaced(&repo, PATTERN_SPEC, "### Requirement: requests-are-rate-limited\n", "Pattern: rate-limiting");
}

// behavior-patterns: A `Pattern:` line in a `verification.md` is a reading error
#[test]
fn a_pattern_line_in_a_verification_file_is_a_reading_error() {
    let repo = uses();
    misplaced(&repo, CREATION_VERIFICATION, "#### Scenario: request-at-the-limit-is-served\n", "Pattern: rate-limiting");
    let in_a_pattern = uses();
    misplaced(&in_a_pattern, PATTERN_VERIFICATION, "#### Scenario: request-at-the-limit-is-served\n", "Pattern: rate-limiting");
}

// behavior-alpha-14-names: A `Fill:` line stands where it has a meaning under a Requirement in `intent.md` that has `Pattern:`
#[test]
fn a_fill_line_has_its_meaning_under_a_requirement_that_has_a_pattern_line() {
    let repo = uses();
    let document = show_json(&repo, CREATION);
    let fills: BTreeSet<(String, String)> = array_field(&document, "fills")
        .iter()
        .map(|fill| (fill["term"].as_str().unwrap_or_default().to_string(), fill["value"].as_str().unwrap_or_default().to_string()))
        .collect();
    let expected: BTreeSet<(String, String)> = [
        ("caller", "a partner, known by its API key"),
        ("limit", "100 payout creations"),
        ("window", "one minute"),
    ]
    .iter()
    .map(|(term, value)| (term.to_string(), value.to_string()))
    .collect();
    assert_eq!(fills, expected, "{document:#}");
}

// behavior-patterns: A `Fill:` line under a Requirement that has no `Pattern:` line is a reading error
#[test]
fn a_fill_line_under_a_requirement_with_no_pattern_line_is_a_reading_error() {
    let repo = uses();
    misplaced(&repo, LENDING_SPEC, "### Requirement: loan-limit-holds\n", "Fill: caller. a borrower");
}

// behavior-patterns: The message for a `Fill:` line that stands where it has no meaning names the file and the place where the line belongs
#[test]
fn the_message_for_a_misplaced_fill_line_names_the_file_and_the_place() {
    let repo = uses();
    let error = misplaced(&repo, LENDING_SPEC, "### Requirement: loan-limit-holds\n", "Fill: caller. a borrower");
    let message = error["message"].as_str().unwrap_or_default();
    assert!(message.contains("intent.md"), "the message does not name the file: {message}");
    assert!(message.contains("Pattern"), "the message does not name the place: {message}");
}

// A use

// behavior-alpha-14-names: A Requirement in a capability with a `Pattern: <name>` line is a use of that pattern
#[test]
fn a_requirement_with_a_pattern_line_is_a_use_of_that_pattern() {
    let repo = uses();
    let status = repo.status_json();
    assert_eq!(req(&status, CREATION)["pattern"], PATTERN, "{status:#}");
    assert_eq!(pattern_in(&status, PATTERN)["uses"].as_array().map(Vec::len), Some(2), "{status:#}");
}

// behavior-patterns: A use is read as `Pattern: <name>`, a line `Fill: <term>. <what it is here>` for each term, then its own prose, declarations and Scenarios
#[test]
fn a_use_is_read_as_its_pattern_line_its_fillings_its_prose_declarations_and_scenarios() {
    let repo = uses();
    repo.replace(CREATION_VERIFICATION, "### Requirement: payout-creation-is-rate-limited\n", "### Requirement: payout-creation-is-rate-limited\nReview: required\n");
    let document = show_json(&repo, CREATION);
    assert_eq!(document["pattern"], PATTERN, "{document:#}");
    assert_eq!(document["fills"].as_array().map(Vec::len), Some(3), "{document:#}");
    assert_eq!(document["review"]["state"], "owed", "the use's declaration is read: {document:#}");
    let scenarios: Vec<String> = document["scenarios"].as_array().unwrap().iter().map(|s| s["id"].as_str().unwrap_or_default().to_string()).collect();
    assert_eq!(scenarios, vec![AT_LIMIT.to_string(), OVER_LIMIT.to_string(), REPLAY.to_string()], "{document:#}");
    let text = document["text"].as_str().unwrap_or_default();
    assert!(text.contains(OWN_PROSE), "{document:#}");
    assert!(!text.contains("Fill:") && !text.contains("Pattern:"), "a declaration line is part of the text: {document:#}");
}

// behavior-patterns: A `Fill:` line is read wherever it stands under the use's heading, among the declarations or after the prose
#[test]
fn a_fill_line_is_read_wherever_it_stands_under_the_uses_heading() {
    let own_scenario = "\n#### Scenario: replayed-creation-is-counted\nA partner sends a creation again with the same idempotency key. The replay counts toward the limit like any request, although it creates nothing.\n";
    let heading = "### Requirement: payout-creation-is-rate-limited\n";
    let arrangements = [
        format!("{heading}Pattern: rate-limiting\nFill: caller. a partner, known by its API key\nFill: limit. 100 payout creations\n\n{OWN_PROSE}\n\nFill: window. one minute\n{own_scenario}"),
        format!("{heading}Pattern: rate-limiting\n{OWN_PROSE}\nFill: caller. a partner, known by its API key\nFill: limit. 100 payout creations\nFill: window. one minute\n{own_scenario}"),
        format!("{heading}Fill: window. one minute\nPattern: rate-limiting\nFill: caller. a partner, known by its API key\n{OWN_PROSE}\nFill: limit. 100 payout creations\n{own_scenario}"),
    ];
    for (number, arrangement) in arrangements.iter().enumerate() {
        let repo = uses();
        repo.write(CREATION_SPEC, arrangement);
        let document = show_json(&repo, CREATION);
        let fills: BTreeSet<String> = document["fills"].as_array().unwrap_or(&Vec::new()).iter().map(|fill| format!("{}={}", fill["term"].as_str().unwrap_or_default(), fill["value"].as_str().unwrap_or_default())).collect();
        assert_eq!(
            fills,
            set_of(&["caller=a partner, known by its API key", "limit=100 payout creations", "window=one minute"]),
            "arrangement {number}: {document:#}"
        );
        assert_lint_clean(&repo);
    }
}

// behavior-patterns: A `Pattern:` that names no pattern is a lint finding
#[test]
fn a_pattern_line_that_names_no_pattern_is_a_lint_finding() {
    let repo = uses();
    repo.replace(CREATION_SPEC, "Pattern: rate-limiting", "Pattern: rate-limitting");
    let line = repo.line_of(CREATION_SPEC, "Pattern: rate-limitting");
    let findings = repo.lint_findings(1);
    assert!(
        findings_at(&findings, CREATION_SPEC, Some(line)).iter().any(|finding| finding_text(finding).contains("rate-limitting")),
        "{findings:#?}"
    );
    assert!(findings_at(&findings, BALANCE_SPEC, None).is_empty(), "{findings:#?}");
}

// behavior-patterns: That finding compares the use with the folders of `azimuth/patterns/`
#[test]
fn that_finding_compares_the_use_with_the_folders_of_the_patterns_folder() {
    let repo = uses();
    repo.git(&["mv", PATTERN_FOLDER, "azimuth/patterns/limits/throttling"]);
    let findings = repo.lint_findings(1);
    for file in [CREATION_SPEC, BALANCE_SPEC] {
        assert!(!findings_naming(&findings, file, &[PATTERN]).is_empty(), "the folder is gone and {file} still names it: {findings:#?}");
    }
    // A folder of that name elsewhere does not make a pattern of it.
    let elsewhere = uses();
    elsewhere.git(&["mv", PATTERN_FOLDER, "azimuth/capabilities/rate-limiting"]);
    assert!(!findings_naming(&elsewhere.lint_findings(1), CREATION_SPEC, &[PATTERN]).is_empty());
}

// behavior-patterns: A term of the pattern that a use leaves unfilled is a lint finding
#[test]
fn a_term_that_a_use_leaves_unfilled_is_a_lint_finding() {
    let repo = uses();
    without_fill(&repo, BALANCE_SPEC, "window");
    let findings = repo.lint_findings(1);
    assert_eq!(findings_naming(&findings, BALANCE_SPEC, &["window"]).len(), 1, "{findings:#?}");
    assert!(findings_at(&findings, CREATION_SPEC, None).is_empty(), "{findings:#?}");
}

// behavior-patterns: A use's filling for a term the pattern does not have is a lint finding
#[test]
fn a_fill_for_a_term_the_pattern_does_not_have_is_a_lint_finding() {
    let repo = uses();
    repo.replace(BALANCE_SPEC, "Fill: window. one minute\n", "Fill: window. one minute\nFill: burst. up to ten more\n");
    let line = repo.line_of(BALANCE_SPEC, "Fill: burst");
    let findings = repo.lint_findings(1);
    assert!(
        findings_at(&findings, BALANCE_SPEC, Some(line)).iter().any(|finding| finding_text(finding).contains("burst")),
        "{findings:#?}"
    );
}

// behavior-patterns: Those findings compare the use's fillings with the pattern's `Term:` lines
#[test]
fn those_findings_compare_the_fillings_with_the_term_lines_of_the_pattern() {
    let repo = uses();
    repo.replace(BALANCE_SPEC, "Fill: caller.", "Fill: callers.");
    let findings = repo.lint_findings(1);
    let named = findings_naming(&findings, BALANCE_SPEC, &["caller"]);
    assert!(named.len() >= 2, "the term caller is unfilled and the term callers does not exist: {findings:#?}");
    assert!(named.iter().any(|finding| finding_text(finding).contains("callers")), "{findings:#?}");
    // The finding goes away when a term line of the pattern spells what the use fills.
    repo.replace(PATTERN_SPEC, "Term: caller.", "Term: callers.");
    for file in [PATTERN_SPEC, PATTERN_VERIFICATION] {
        repo.write(file, &repo.read(file).replace("*caller*", "*callers*"));
    }
    repo.replace(CREATION_SPEC, "Fill: caller.", "Fill: callers.");
    assert_lint_clean(&repo);
}

// behavior-patterns: A use may add prose of its own
#[test]
fn a_use_may_add_prose_of_its_own() {
    let repo = uses();
    assert_lint_clean(&repo);
    assert!(show_text(&repo, CREATION).contains(OWN_PROSE));
    assert!(!show_text(&repo, BALANCE).contains(OWN_PROSE));
}

// behavior-patterns: A use may add Scenarios of its own
#[test]
fn a_use_may_add_scenarios_of_its_own() {
    let repo = uses();
    assert_lint_clean(&repo);
    let status = repo.status_json();
    let creation = req(&status, CREATION);
    let scenarios: Vec<&str> = creation["scenarios"].as_array().unwrap().iter().filter_map(|s| s["id"].as_str()).collect();
    assert!(scenarios.contains(&REPLAY), "{status:#}");
    assert!(show_text(&repo, CREATION).contains(REPLAY));
}

// behavior-patterns: Each Scenario of the pattern gets a Check of the use's own, with its own id and its own `Suite:`
#[test]
fn each_scenario_of_the_pattern_gets_a_check_of_the_uses_own_with_its_own_suite() {
    let repo = uses();
    repo.add_text_suite("api-image", "");
    repo.replace(BALANCE_VERIFICATION, &format!("- Check: {READ_AT}\n  Suite: api-tests\n"), &format!("- Check: {READ_AT}\n  Suite: api-image\n"));
    repo.write("suites/api-image/balance.test", &marker(READ_AT));
    repo.replace(PROJECT_FILE, "name = \"api-image\"\n", &format!("name = \"api-image\"\nabout = \"{ABOUT}\"\n"));
    let creation = repo.check_show(CREATE_AT);
    let balance = repo.check_show(READ_AT);
    assert_eq!((creation["requirement"].clone(), creation["scenario"].clone(), creation["suite"].clone()), (json!(CREATION), json!(AT_LIMIT), json!("api-tests")), "{creation:#}");
    assert_eq!((balance["requirement"].clone(), balance["scenario"].clone(), balance["suite"].clone()), (json!(BALANCE), json!(AT_LIMIT), json!("api-image")), "{balance:#}");
}

// behavior-patterns: A heading in a use's `verification.md` that its assembled Requirement does not have is a lint finding
#[test]
fn a_heading_in_a_uses_verification_that_its_assembled_requirement_lacks_is_a_lint_finding() {
    let repo = uses();
    assert_lint_clean(&repo);
    repo.append(BALANCE_VERIFICATION, "\n#### Scenario: request-is-queued\n- Check: read-balance-is-queued\n  Suite: api-tests\n  A balance read beyond the limit waits for the next window.\n");
    repo.append(BALANCE_TESTS, &marker("read-balance-is-queued"));
    let line = repo.line_of(BALANCE_VERIFICATION, "Scenario: request-is-queued");
    let findings = repo.lint_findings(1);
    assert!(
        findings_at(&findings, BALANCE_VERIFICATION, None).iter().any(|finding| finding_text(finding).contains("request-is-queued") || finding["line"].as_u64() == Some(line)),
        "{findings:#?}"
    );
}

// behavior-patterns: That finding compares the use's `verification.md` with the pattern and the use
#[test]
fn that_finding_compares_the_uses_verification_with_the_pattern_and_the_use() {
    let repo = uses();
    // The heading of a Scenario of the pattern and the heading of a Scenario of the use's own are both fine.
    let findings = repo.lint_findings(0);
    assert!(findings_at(&findings, CREATION_VERIFICATION, None).is_empty(), "{findings:#?}");
    // The same heading is a finding once the pattern loses the Scenario, and the use has none of its own.
    repo.replace(PATTERN_SPEC, "#### Scenario: request-over-the-limit-is-refused\nA *caller* makes one request more than the *limit* in a *window*.\nThe extra request is refused and the others are served.\n", "");
    repo.replace(PATTERN_VERIFICATION, "\n#### Scenario: request-over-the-limit-is-refused\nA request beyond the *limit* in a *window* is refused and the others are served.\n", "");
    let findings = repo.lint_findings(1);
    for file in [CREATION_VERIFICATION, BALANCE_VERIFICATION] {
        assert!(!findings_at(&findings, file, None).is_empty(), "the heading of a Scenario that neither the pattern nor the use has stands in {file}: {findings:#?}");
    }
}

// behavior-alpha-14-names: A Requirement that becomes a use keeps the markers of its tests, because a marker names the id of the use's Check
#[test]
fn a_marker_names_the_id_of_the_uses_check_so_a_module_that_becomes_a_use_moves_no_test() {
    let repo = module_that_will_become_a_use();
    repo.azimuth(&["run"]);
    let tests_before = repo.read(BALANCE_TESTS);
    become_a_use(&repo);
    assert_eq!(repo.read(BALANCE_TESTS), tests_before, "a test file moved");
    assert_lint_clean(&repo);
    let status = repo.status_json();
    let checks = status_checks(&status);
    for check in [READ_AT, READ_OVER] {
        assert!(checks.contains_key(check), "{check} is gone: {status:#}");
        assert_eq!(repo.check_show(check)["requirement"], BALANCE);
    }
    let run = repo.run_json(&[], 0);
    for check in [READ_AT, READ_OVER] {
        assert_eq!(state_of(&run, check), "passed", "{run:#}");
    }
}

// behavior-patterns: A use that shows a Scenario at a second door may have a second Check with prose of its own under that Scenario
#[test]
fn a_use_that_shows_a_scenario_at_a_second_door_may_add_a_second_check_with_prose_of_its_own() {
    let repo = uses();
    const SECOND_DOOR: &str = "read-balance-over-the-limit-is-refused-in-the-browser";
    repo.add_text_suite("browser-tests", "");
    repo.replace(
        BALANCE_VERIFICATION,
        &format!("  {OWN_BALANCE_CLAIM}\n"),
        &format!("  {OWN_BALANCE_CLAIM}\n\n- Check: {SECOND_DOOR}\n  Suite: browser-tests\n  Through the website, the 601st balance read in a minute shows a notice that asks the partner to wait.\n"),
    );
    repo.write("suites/browser-tests/balance.test", &marker(SECOND_DOOR));
    assert_lint_clean(&repo);
    let status = repo.status_json();
    let over = scenario_in(&status, BALANCE, OVER_LIMIT);
    let ids = ids_of(&json!(over["checks"].as_array().unwrap().iter().map(|c| c["id"].clone()).collect::<Vec<_>>()));
    assert_eq!(ids, set_of(&[READ_OVER, SECOND_DOOR]), "{status:#}");
    assert!(repo.check_show(SECOND_DOOR)["claim"].as_str().unwrap_or_default().contains("Through the website"));
}

/// A module that is not a use yet: the Requirement of balance reads with Scenarios of its own, the
/// ids the pattern's Scenarios have, and a Check with prose under each.
fn module_that_will_become_a_use() -> Repo {
    let repo = uses();
    repo.write(
        BALANCE_SPEC,
        "### Requirement: balance-read-is-rate-limited\nA partner may read balances 600 times in any minute.\nReason: the partner contract names this number.\n\n#### Scenario: request-at-the-limit-is-served\nA partner reads 600 times in a minute. Every read is served.\n\n#### Scenario: request-over-the-limit-is-refused\nA partner reads 601 times in a minute. The last read is refused.\n",
    );
    repo.write(
        BALANCE_VERIFICATION,
        &format!("### Requirement: balance-read-is-rate-limited\n#### Scenario: request-at-the-limit-is-served\n- Check: {READ_AT}\n  Suite: api-tests\n  Through the API, 600 balance reads in a minute are all answered.\n\n#### Scenario: request-over-the-limit-is-refused\n- Check: {READ_OVER}\n  Suite: api-tests\n  {OWN_BALANCE_CLAIM}\n"),
    );
    repo.commit_all("balance reads as a module");
    repo
}

/// The edit that makes that module a use: its own text goes, the pattern line and the fillings
/// come, the Checks keep their ids, and the Check under the first Scenario takes the pattern's claim.
fn become_a_use(repo: &Repo) {
    repo.write(BALANCE_SPEC, BALANCE_SPEC_TEXT);
    repo.replace(
        BALANCE_VERIFICATION,
        "  Suite: api-tests\n  Through the API, 600 balance reads in a minute are all answered.\n",
        "  Suite: api-tests\n",
    );
}

// Italics and the assembled Requirement

// behavior-patterns: A term is marked in italics in the pattern's text, as `*limit*`
#[test]
fn a_term_is_marked_in_italics_wherever_the_patterns_text_uses_it() {
    let repo = uses();
    let text = show_json(&repo, CREATION)["text"].as_str().unwrap_or_default().to_string();
    for filled in ["caller (a partner, known by its API key)", "limit (100 payout creations)", "window (one minute)"] {
        assert!(text.contains(filled), "{filled} is missing: {text}");
    }
    assert!(!text.contains('*'), "the marks stay in the assembled text: {text}");
}

// behavior-patterns: A marked word that is another form of a term, such as `*callers*` for the term `caller`, names no term
#[test]
fn a_marked_word_that_is_another_form_of_a_term_names_no_term() {
    let repo = uses();
    repo.replace(PATTERN_SPEC, "The extra request is refused", "The extra request of *callers* is refused");
    let findings = repo.lint_findings(1);
    assert!(!findings_naming(&findings, PATTERN_SPEC, &["callers"]).is_empty(), "{findings:#?}");
    let text = show_json(&repo, CREATION)["text"].as_str().unwrap_or_default().to_string();
    assert!(!text.contains("callers ("), "a form of a term got the filling: {text}");
}

// behavior-alpha-14-names: A word marked in a pattern's `intent.md` that names no term of it is a lint finding
#[test]
fn a_word_marked_in_a_patterns_specification_that_names_no_term_is_a_lint_finding() {
    let repo = uses();
    repo.replace(PATTERN_SPEC, "The extra request is refused", "The extra request is *refused*");
    let line = repo.line_of(PATTERN_SPEC, "*refused*");
    let findings = repo.lint_findings(1);
    assert!(!findings_at(&findings, PATTERN_SPEC, Some(line)).is_empty(), "{findings:#?}");
}

// behavior-alpha-14-names: A word marked in a pattern's `verification.md` that names no term of it is a lint finding
#[test]
fn a_word_marked_in_a_patterns_verification_that_names_no_term_is_a_lint_finding() {
    let repo = uses();
    repo.replace(PATTERN_VERIFICATION, "is refused and the others", "is *refused* and the others");
    let line = repo.line_of(PATTERN_VERIFICATION, "*refused*");
    let findings = repo.lint_findings(1);
    assert!(!findings_at(&findings, PATTERN_VERIFICATION, Some(line)).is_empty(), "{findings:#?}");
}

// behavior-patterns: That finding compares the pattern's two files with its `Term:` lines
#[test]
fn that_finding_compares_the_patterns_two_files_with_its_term_lines() {
    let repo = uses();
    repo.replace(PATTERN_SPEC, "Term: window. the span of time in which requests are counted\n", "");
    let findings = repo.lint_findings(1);
    assert!(!findings_naming(&findings, PATTERN_SPEC, &["window"]).is_empty(), "marks in the specification: {findings:#?}");
    assert!(!findings_naming(&findings, PATTERN_VERIFICATION, &["window"]).is_empty(), "marks in the verification: {findings:#?}");
}

// behavior-patterns: A mark in a claim of the pattern gets the use's filling like a mark elsewhere
#[test]
fn a_mark_in_a_claim_gets_the_uses_filling_like_a_mark_elsewhere() {
    let repo = uses();
    assert_eq!(repo.check_show(CREATE_AT)["claim"], CREATE_AT_CLAIM);
    let text = check_text(&repo, CREATE_OVER);
    assert!(text.contains("limit (100 payout creations)") && text.contains("window (one minute)"), "{text}");
}

// behavior-patterns: A term that only the claims of the pattern mark is still a lint finding
#[test]
fn a_term_that_only_the_claims_mark_is_still_a_lint_finding() {
    let repo = uses();
    repo.replace(PATTERN_SPEC, "Term: window.", "Term: burst. a short spike of requests above the usual rate\nTerm: window.");
    repo.replace(PATTERN_VERIFICATION, "is refused and the others", "is refused, bursts included, and the others");
    repo.replace(PATTERN_VERIFICATION, "bursts included", "*burst* included");
    for file in [CREATION_SPEC, BALANCE_SPEC] {
        repo.replace(file, "Fill: window.", "Fill: burst. ten requests\nFill: window.");
    }
    let line = repo.line_of(PATTERN_SPEC, "Term: burst");
    let findings = repo.lint_findings(1);
    assert!(findings_at(&findings, PATTERN_SPEC, Some(line)).iter().any(|finding| finding_text(finding).contains("burst")), "{findings:#?}");
}

// behavior-patterns: A term that the pattern's statement and Scenarios never mark is a lint finding
#[test]
fn a_term_that_the_patterns_statement_and_scenarios_never_mark_is_a_lint_finding() {
    let repo = uses();
    repo.replace(PATTERN_SPEC, "Term: window.", "Term: burst. a short spike of requests above the usual rate\nTerm: window.");
    for file in [CREATION_SPEC, BALANCE_SPEC] {
        repo.replace(file, "Fill: window.", "Fill: burst. ten requests\nFill: window.");
    }
    let line = repo.line_of(PATTERN_SPEC, "Term: burst");
    let findings = repo.lint_findings(1);
    assert_eq!(findings.len(), 1, "only the unmarked term is a finding: {findings:#?}");
    assert!(findings_at(&findings, PATTERN_SPEC, Some(line)).iter().any(|finding| finding_text(finding).contains("burst")), "{findings:#?}");
}

// behavior-patterns: That finding compares the pattern's `Term:` lines with its text
#[test]
fn that_finding_compares_the_term_lines_with_the_patterns_text() {
    let repo = uses();
    repo.replace(PATTERN_SPEC, "Term: window.", "Term: burst. a short spike of requests above the usual rate\nTerm: window.");
    for file in [CREATION_SPEC, BALANCE_SPEC] {
        repo.replace(file, "Fill: window.", "Fill: burst. ten requests\nFill: window.");
    }
    repo.lint_findings(1);
    repo.replace(PATTERN_SPEC, "any *window*. A request", "any *window*, *burst* included. A request");
    assert_lint_clean(&repo);
}

// behavior-patterns: A word left unmarked in a pattern's text is prose and gets no filling, even when it spells a term
#[test]
fn a_word_left_unmarked_is_prose_and_gets_no_filling_even_when_it_spells_a_term() {
    let repo = uses();
    repo.replace(PATTERN_SPEC, "A *caller* may make up to", "Every caller counts apart. A *caller* may make up to");
    let text = show_json(&repo, CREATION)["text"].as_str().unwrap_or_default().to_string();
    assert!(text.contains("Every caller counts apart. A caller (a partner, known by its API key) may make up to"), "{text}");
    assert_lint_clean(&repo);
}

// behavior-patterns: `azimuth requirement show` for a use puts the filling in parentheses after the first marked use of each term in the statement
#[test]
fn requirement_show_puts_the_filling_after_the_first_marked_use_of_each_term_in_the_statement() {
    let repo = uses();
    let document = show_json(&repo, CREATION);
    assert!(document["text"].as_str().unwrap_or_default().contains(ASSEMBLED_STATEMENT), "{document:#}");
    let text = show_text(&repo, CREATION);
    for filled in ["caller (a partner, known by its API key)", "limit (100 payout creations)", "window (one minute)"] {
        assert!(text.contains(filled), "{filled}: {text}");
    }
}

// behavior-patterns: `azimuth requirement show` for a use puts the filling in parentheses after the first marked use of each term in each Scenario
#[test]
fn requirement_show_puts_the_filling_after_the_first_marked_use_of_each_term_in_each_scenario() {
    let repo = uses();
    let text = show_text(&repo, CREATION);
    assert!(text.contains("A caller (a partner, known by its API key) makes exactly the limit (100 payout creations) of requests in a window (one minute)."), "{text}");
    assert!(text.contains("A caller (a partner, known by its API key) makes one request more than the limit (100 payout creations) in a window (one minute)."), "{text}");
    let other = show_text(&repo, BALANCE);
    assert!(other.contains("makes exactly the limit (600 balance reads) of requests in a window (one minute)."), "{other}");
}

// behavior-patterns: `azimuth check show` for a Check with no prose puts the filling in parentheses after the first marked use of each term in the claim
#[test]
fn check_show_for_a_check_with_no_prose_puts_the_filling_after_the_first_marked_use_in_the_claim() {
    let repo = uses();
    let text = check_text(&repo, CREATE_AT);
    for filled in ["caller (a partner, known by its API key)", "limit (100 payout creations)", "window (one minute)"] {
        assert!(text.contains(filled), "{filled}: {text}");
    }
    assert_eq!(repo.check_show(CREATE_AT)["claim"], CREATE_AT_CLAIM);
}

// behavior-patterns: A later marked use of a term in the same statement is not followed by the filling
#[test]
fn a_later_marked_use_of_a_term_in_the_same_statement_is_not_followed_by_the_filling() {
    let repo = uses();
    let text = show_json(&repo, CREATION)["text"].as_str().unwrap_or_default().to_string();
    assert!(text.contains(LATER_USE_IN_STATEMENT), "{text}");
    assert!(!text.contains("beyond the limit (") && !text.contains("in a window (one minute) is refused"), "{text}");
}

// behavior-patterns: `azimuth requirement show` for a use prints the pattern's statement and Scenarios, each term followed by the use's filling, then the use's own prose and Scenarios, then the use's Checks
#[test]
fn requirement_show_prints_the_pattern_then_the_uses_own_prose_and_scenarios_then_its_checks() {
    let repo = uses();
    let text = show_json(&repo, CREATION)["text"].as_str().unwrap_or_default().to_string();
    let statement = first_at(&text, ASSEMBLED_STATEMENT);
    let first_pattern_scenario = first_at(&text, AT_LIMIT);
    let last_pattern_scenario = first_at(&text, OVER_LIMIT);
    let prose = first_at(&text, OWN_PROSE);
    let own_scenario = first_at(&text, REPLAY);
    assert!(
        statement < first_pattern_scenario && first_pattern_scenario < last_pattern_scenario && last_pattern_scenario < prose && prose < own_scenario,
        "the order is not the pattern's statement and Scenarios, the use's prose, the use's Scenarios: {text}"
    );
    assert!(text.contains(CREATE_REPLAY), "the use's Checks are missing: {text}");
}

// behavior-patterns: `azimuth requirement show` for a use prints the assembled text with every Scenario and the Checks under each
#[test]
fn requirement_show_prints_the_assembled_text_with_every_scenario_and_the_checks_under_each() {
    let repo = uses();
    let text = show_text(&repo, CREATION);
    let at = first_at(&text, AT_LIMIT);
    let over = first_at(&text, OVER_LIMIT);
    let replay = first_at(&text, REPLAY);
    let check_at = first_at(&text, CREATE_AT);
    let check_over = first_at(&text, CREATE_OVER);
    let check_replay = first_at(&text, CREATE_REPLAY);
    assert!(at < check_at && check_at < over, "{CREATE_AT} is not under {AT_LIMIT}: {text}");
    assert!(over < check_over && check_over < replay, "{CREATE_OVER} is not under {OVER_LIMIT}: {text}");
    assert!(replay < check_replay, "{CREATE_REPLAY} is not under {REPLAY}: {text}");
}

// behavior-patterns: `azimuth requirement show` prints the fillings together with the sentences they belong to
#[test]
fn requirement_show_prints_the_fillings_together_with_the_sentences_they_belong_to() {
    let repo = uses();
    let text = show_text(&repo, CREATION);
    let line = line_with(&text, "may make up to the limit");
    assert!(line.contains("(a partner, known by its API key)") && line.contains("(100 payout creations)") && line.contains("(one minute)"), "{line}");
}

// behavior-patterns: In the printed statement a term is followed by its filling in parentheses
#[test]
fn in_the_printed_statement_a_term_is_followed_by_its_filling_in_parentheses() {
    let repo = uses();
    let document = show_json(&repo, CREATION);
    assert!(document["text"].as_str().unwrap_or_default().contains(ASSEMBLED_STATEMENT), "{document:#}");
    assert!(show_text(&repo, CREATION).contains(ASSEMBLED_STATEMENT));
}

// behavior-patterns: In the printed statement a term is never replaced by its filling
#[test]
fn in_the_printed_statement_a_term_is_never_replaced_by_its_filling() {
    let repo = uses();
    let text = show_text(&repo, CREATION);
    assert!(text.contains("A caller (") && text.contains("up to the limit ("), "{text}");
    assert!(!text.contains("A partner, known by its API key may make"), "{text}");
    assert!(!text.contains("up to 100 payout creations of requests"), "{text}");
}

// behavior-patterns: Nothing assembled is written to the tree
#[test]
fn nothing_assembled_is_written_to_the_tree() {
    let repo = uses();
    let before = repo.snapshot();
    assert!(show_text(&repo, CREATION).contains(ASSEMBLED_STATEMENT), "the assembled text is printed");
    show_json(&repo, CREATION);
    check_text(&repo, CREATE_AT);
    repo.check_show(CREATE_AT);
    status_text(&repo);
    assert_eq!(repo.snapshot(), before, "a command wrote to the tree or the store");
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
    assert!(repo.untracked().is_empty(), "{:?}", repo.untracked());
}

// behavior-patterns: `azimuth requirement show` given the id of a pattern's Requirement prints the pattern's text with its terms marked
#[test]
fn requirement_show_for_a_patterns_requirement_prints_the_text_with_its_terms_marked() {
    let repo = uses();
    let text = show_text(&repo, PATTERN_REQUIREMENT);
    for marked in ["*caller*", "*limit*", "*window*"] {
        assert!(text.contains(marked), "{marked} is not marked: {text}");
    }
    assert!(text.contains(AT_LIMIT) && text.contains(OVER_LIMIT), "{text}");
}

// behavior-patterns: `azimuth requirement show` given the id of a pattern's Requirement prints no fillings
#[test]
fn requirement_show_for_a_patterns_requirement_prints_no_fillings() {
    let repo = uses();
    let text = show_text(&repo, PATTERN_REQUIREMENT);
    for filling in ["a partner, known by its API key", "100 payout creations", "600 balance reads", "one minute"] {
        assert!(!text.contains(filling), "{filling} is printed: {text}");
    }
}

// behavior-patterns: `azimuth requirement show` given the id of a pattern's Requirement lists its uses with their state
#[test]
fn requirement_show_for_a_patterns_requirement_lists_its_uses_with_their_state() {
    let repo = uses();
    repo.remove(BALANCE_TESTS);
    repo.replace(BALANCE_VERIFICATION, &format!("- Check: {READ_AT}\n  Suite: api-tests\n"), "");
    repo.commit_all("balance reads lose a Check");
    repo.azimuth(&["run"]);
    let text = show_text(&repo, PATTERN_REQUIREMENT);
    let creation = line_with(&text, CREATION);
    let balance = line_with(&text, BALANCE);
    assert!(creation.contains("proven"), "{creation}");
    assert!(balance.contains("incomplete"), "{balance}");
}

// The Checks of a use, their claims and their doors

// behavior-patterns: A Check of a use with no prose takes the pattern's claim
#[test]
fn a_check_of_a_use_with_no_prose_takes_the_patterns_claim() {
    let repo = uses();
    assert_eq!(repo.check_show(CREATE_AT)["claim"], CREATE_AT_CLAIM);
    repo.replace(PATTERN_VERIFICATION, "gets every one served.", "is served in full.");
    assert!(repo.check_show(CREATE_AT)["claim"].as_str().unwrap_or_default().ends_with("is served in full."));
    assert!(repo.check_show(READ_AT)["claim"].as_str().unwrap_or_default().ends_with("is served in full."), "every use takes it");
}

// behavior-patterns: A Check of a use with prose claims its prose
#[test]
fn a_check_of_a_use_with_prose_claims_its_prose() {
    let repo = uses();
    assert_eq!(repo.check_show(READ_OVER)["claim"], OWN_BALANCE_CLAIM);
    repo.replace(PATTERN_VERIFICATION, "is refused and the others are served.", "is turned away.");
    assert_eq!(repo.check_show(READ_OVER)["claim"], OWN_BALANCE_CLAIM, "the pattern's claim changed and the prose did not");
}

// behavior-patterns: `azimuth check show` for a Check with no prose names the pattern whose claim it takes
#[test]
fn check_show_for_a_check_with_no_prose_names_the_pattern_whose_claim_it_takes() {
    let repo = uses();
    assert!(check_text(&repo, CREATE_AT).contains(PATTERN));
    assert!(!check_text(&repo, READ_OVER).contains(PATTERN), "a Check with prose takes no claim");
}

// behavior-patterns: `azimuth run` runs the Checks of a use that stand under the Scenarios it takes from its pattern
#[test]
fn run_runs_the_checks_of_a_use_that_stand_under_the_scenarios_it_takes_from_its_pattern() {
    let repo = uses();
    let document = repo.run_json(&[], 0);
    for check in [CREATE_AT, CREATE_OVER, READ_AT, READ_OVER, CREATE_REPLAY] {
        assert_eq!(state_of(&document, check), "passed", "{check}: {document:#}");
    }
    assert!(repo.requested_checks().is_superset(&set_of(&[CREATE_AT, CREATE_OVER, READ_AT])), "{:?}", repo.requested_checks());
}

// behavior-alpha-14-names: A Scenario of the pattern's, never given a Check by a use, is a gap and not a lint finding when `Checks: required` does not apply
#[test]
fn a_scenario_of_the_pattern_that_a_use_never_gave_a_check_is_a_gap_and_not_a_lint_finding() {
    let repo = uses();
    repo.replace(BALANCE_VERIFICATION, &format!("- Check: {READ_AT}\n  Suite: api-tests\n"), "");
    repo.replace(BALANCE_TESTS, &marker(READ_AT), "");
    assert_lint_clean(&repo);
    let status = repo.status_json();
    let balance = req(&status, BALANCE);
    let scenario = scenario_in(&status, BALANCE, AT_LIMIT);
    assert_eq!(count(&scenario["checks"]), 0, "{status:#}");
    assert_eq!(balance["state"], "incomplete", "{status:#}");
}

// behavior-patterns: `azimuth check show` for a Check with no prose prints the `about` of its suite above the claim
#[test]
fn check_show_for_a_check_with_no_prose_prints_the_about_of_its_suite_above_the_claim() {
    let repo = uses();
    for check in [CREATE_AT, READ_AT] {
        let text = check_text(&repo, check);
        let claim = first_at(&text, "makes exactly the limit");
        assert!(first_at(&text, ABOUT) < claim, "about is not above the claim:\n{text}");
    }
}

// behavior-patterns: A pattern's claim says what the test shows and names no door
#[test]
fn a_patterns_claim_says_what_the_test_shows_and_names_no_door() {
    let repo = uses();
    let claim = repo.check_show(CREATE_AT)["claim"].as_str().unwrap_or_default().to_string();
    assert!(claim.contains("exactly the limit"), "the Check takes the pattern's claim: {claim}");
    let pattern_claim = repo
        .read(PATTERN_VERIFICATION)
        .split("#### Scenario: request-at-the-limit-is-served\n")
        .nth(1)
        .and_then(|rest| rest.lines().next())
        .unwrap_or_default()
        .to_string();
    assert!(pattern_claim.contains("exactly the *limit*"), "the pattern's own claim is not found: {pattern_claim}");
    assert!(!pattern_claim.contains("API") && !pattern_claim.contains("Postgres"), "the pattern's claim names a door: {pattern_claim}");
    assert!(!claim.contains(ABOUT), "the about of the suite is part of the claim: {claim}");
    assert!(check_text(&repo, CREATE_AT).contains("API"), "the door comes from the about");
}

// behavior-patterns: A Check with no prose in a use whose suite has no `about` is a lint finding
#[test]
fn a_check_with_no_prose_in_a_use_whose_suite_has_no_about_is_a_lint_finding() {
    let repo = uses();
    repo.replace(PROJECT_FILE, &format!("about = \"{ABOUT}\"\n"), "");
    let findings = repo.lint_findings(1);
    for check in [CREATE_AT, CREATE_OVER, READ_AT] {
        assert!(!findings_naming(&findings, if check == READ_AT { BALANCE_VERIFICATION } else { CREATION_VERIFICATION }, &[check]).is_empty(), "{check}: {findings:#?}");
    }
    for check in [CREATE_REPLAY, READ_OVER] {
        assert!(findings.iter().all(|finding| !finding_text(finding).contains(check)), "{check} has prose of its own and needs no about: {findings:#?}");
    }
}

// behavior-patterns: That finding compares the use's Checks with the suites in the project file
#[test]
fn that_finding_compares_the_uses_checks_with_the_suites_in_the_project_file() {
    let repo = uses();
    repo.add_text_suite("api-image", "");
    repo.replace(CREATION_VERIFICATION, &format!("- Check: {CREATE_OVER}\n  Suite: api-tests\n"), &format!("- Check: {CREATE_OVER}\n  Suite: api-image\n"));
    repo.write("suites/api-image/creation.test", &marker(CREATE_OVER));
    repo.replace(CREATION_TESTS, &marker(CREATE_OVER), "");
    let findings = repo.lint_findings(1);
    assert_eq!(findings_naming(&findings, CREATION_VERIFICATION, &[CREATE_OVER]).len(), 1, "{findings:#?}");
    assert!(findings.iter().all(|finding| !finding_text(finding).contains(CREATE_AT)), "a Check in a suite with an about is named: {findings:#?}");
    repo.replace(PROJECT_FILE, "name = \"api-image\"\n", &format!("name = \"api-image\"\nabout = \"{ABOUT}\"\n"));
    assert_lint_clean(&repo);
}

// The claim part of the fingerprint of a Check of a use

fn parts_of(repo: &Repo, check: &str) -> BTreeSet<String> {
    parts_changed_set(&repo.check_show(check))
}

// behavior-patterns: The claim part of a Check with no prose is the pattern's claim with each marked term followed by the use's filling
#[test]
fn the_claim_part_of_a_check_with_no_prose_is_the_patterns_claim_with_each_marked_term_followed_by_the_fillings() {
    let repo = proven();
    assert_eq!(repo.check_show(CREATE_AT)["state"], "kept");
    repo.replace(CREATION_SPEC, "Fill: limit. 100 payout creations", "Fill: limit. 120 payout creations");
    for check in [CREATE_AT, CREATE_OVER] {
        assert!(parts_of(&repo, check).contains("claim"), "{check}: {}", repo.check_show(check));
    }
    let claim = repo.check_show(CREATE_AT)["claim"].as_str().unwrap_or_default().to_string();
    assert!(claim.contains("limit (120 payout creations)"), "{claim}");
}

// behavior-patterns: The claim part of a Check with prose is its prose alone
#[test]
fn the_claim_part_of_a_check_with_prose_is_its_prose_alone() {
    let repo = proven();
    repo.replace(CREATION_SPEC, "Fill: limit. 100 payout creations", "Fill: limit. 120 payout creations");
    repo.replace(PATTERN_VERIFICATION, "gets every one served.", "is served in full.");
    assert!(parts_of(&repo, CREATE_AT).contains("claim"), "a Check that takes the claim changed its claim part");
    assert!(!parts_of(&repo, CREATE_REPLAY).contains("claim"), "{}", repo.check_show(CREATE_REPLAY));
    assert!(!parts_of(&repo, READ_OVER).contains("claim"), "{}", repo.check_show(READ_OVER));
}

// behavior-patterns: A changed filling changes the claim part of each Check of the use whose claim marks that term
#[test]
fn a_changed_filling_changes_the_claim_part_of_each_check_of_the_use_whose_claim_marks_that_term() {
    let repo = proven();
    repo.replace(CREATION_SPEC, "Fill: caller. a partner, known by its API key", "Fill: caller. a partner, known by its API key and its account");
    assert!(parts_of(&repo, CREATE_AT).contains("claim"), "{}", repo.check_show(CREATE_AT));
    assert!(!parts_of(&repo, READ_AT).contains("claim"), "the other use's Check changed: {}", repo.check_show(READ_AT));
}

// behavior-patterns: A changed filling leaves the claim part of a Check of the use whose claim does not mark that term as it was
#[test]
fn a_changed_filling_leaves_the_claim_part_of_a_check_whose_claim_does_not_mark_that_term_as_it_was() {
    let repo = proven();
    repo.replace(CREATION_SPEC, "Fill: caller. a partner, known by its API key", "Fill: caller. a partner, known by its API key and its account");
    let document = repo.check_show(CREATE_OVER);
    assert_eq!(
        document["claim"],
        "A request beyond the limit (100 payout creations) in a window (one minute) is refused and the others are served.",
        "{document:#}"
    );
    assert!(!parts_of(&repo, CREATE_OVER).contains("claim"), "the claim of {CREATE_OVER} does not mark caller: {document:#}");
}

// behavior-patterns: While the fingerprint is coarse, any edit of a pattern makes every Check owed
#[test]
fn while_the_fingerprint_is_coarse_any_edit_of_a_pattern_makes_every_check_owed() {
    for (file, from, to) in [
        (PATTERN_README, "", "What the pattern is for.\n"),
        (PATTERN_SPEC, "Every one of them is served.", "Every one of them is served at once."),
        (PATTERN_VERIFICATION, "gets every one served.", "is served in full."),
        (PATTERN_REALIZATION, "", "The shared limiter counts.\n"),
    ] {
        let repo = proven();
        let before = status_checks(&repo.status_json());
        assert!(before.values().all(|check| check["state"] == "kept"), "{before:#?}");
        if from.is_empty() {
            repo.write(file, to);
        } else {
            repo.replace(file, from, to);
        }
        let after = status_checks(&repo.status_json());
        for (id, check) in &after {
            assert_eq!(check["state"], "owed", "{id} is not owed after an edit of {file}: {check:#}");
        }
    }
}

// behavior-patterns: A Check that takes a changed claim is owed with its claim part changed
#[test]
fn a_check_that_takes_a_changed_claim_is_owed_with_its_claim_part_changed() {
    let repo = proven();
    repo.replace(PATTERN_VERIFICATION, "gets every one served.", "is served in full.");
    for check in [CREATE_AT, READ_AT] {
        let document = repo.check_show(check);
        assert_eq!(document["state"], "owed", "{document:#}");
        assert!(parts_changed_set(&document).contains("claim"), "{document:#}");
    }
}

// behavior-patterns: A Check that does not take a changed claim is owed with the files that differ
#[test]
fn a_check_that_does_not_take_a_changed_claim_is_owed_with_the_files_that_differ() {
    let repo = proven();
    repo.replace(PATTERN_VERIFICATION, "gets every one served.", "is served in full.");
    assert!(parts_of(&repo, CREATE_AT).contains("claim"), "the Check that takes the changed claim");
    for check in [CREATE_OVER, CREATE_REPLAY, READ_OVER] {
        let document = repo.check_show(check);
        assert_eq!(document["state"], "owed", "{document:#}");
        assert!(!parts_changed_set(&document).contains("claim"), "{document:#}");
        assert!(parts_changed_set(&document).contains("files"), "{document:#}");
        assert!(files_changed(&document).iter().any(|file| file == PATTERN_VERIFICATION), "{document:#}");
    }
}

// What a use takes from its pattern

const PATTERN_HEADING: &str = "### Requirement: requests-are-rate-limited\n";
const CREATION_HEADING: &str = "### Requirement: payout-creation-is-rate-limited\n";

fn declare_under_heading(repo: &Repo, file: &str, heading: &str, line: &str) {
    repo.replace(file, heading, &format!("{heading}{line}\n"));
}

/// A declaration in the pattern's `verification.md`, at its top or under its Requirement.
fn declare_in_pattern(repo: &Repo, at_the_top: bool, line: &str) {
    if at_the_top {
        let text = repo.read(PATTERN_VERIFICATION);
        repo.write(PATTERN_VERIFICATION, &format!("{line}\n\n{text}"));
    } else {
        declare_under_heading(repo, PATTERN_VERIFICATION, PATTERN_HEADING, line);
    }
}

/// The one finding of a model in which payout creation declares less than its pattern.
#[track_caller]
fn expect_lower_declaration_in_creation(repo: &Repo, declaration: &str) {
    let line = repo.line_of(CREATION_VERIFICATION, declaration);
    let findings = repo.lint_findings(1);
    assert_eq!(findings.len(), 1, "{findings:#?}");
    let in_the_use = findings_at(&findings, CREATION_VERIFICATION, None);
    assert!(
        in_the_use.iter().any(|finding| finding["line"].as_u64() == Some(line) || finding_text(finding).contains(CREATION)),
        "{findings:#?}"
    );
}

// behavior-alpha-14-names: A use of a pattern takes the pattern's `Review:` declaration, so status shows the use's review as owed
#[test]
fn a_use_takes_the_patterns_review_so_status_shows_the_uses_review_as_owed() {
    for at_the_top in [false, true] {
        let repo = uses();
        declare_in_pattern(&repo, at_the_top, "Review: required");
        let status = repo.status_json();
        let owed = json!({ "state": "owed", "reason": "this version records no reviews" });
        for id in [CREATION, BALANCE] {
            let entry = req(&status, id);
            assert_eq!(entry["review"], owed, "at the top: {at_the_top}, {entry:#}");
        }
        let other = req(&status, "loan-limit-holds");
        assert_eq!(other["review"]["state"], "not reviewed", "a Requirement that is no use takes nothing: {other:#}");
    }
}

// behavior-alpha-14-names: A use of a pattern takes the pattern's `Checks:` declaration, so a Scenario of the use with no Check is a lint finding
#[test]
fn a_use_takes_the_patterns_checks_so_a_scenario_of_the_use_with_no_check_is_a_lint_finding() {
    for at_the_top in [false, true] {
        let repo = uses();
        declare_in_pattern(&repo, at_the_top, "Checks: required");
        assert_lint_clean(&repo);

        // One Scenario that a use takes from the pattern, and one of a use's own.
        repo.replace(BALANCE_VERIFICATION, &format!("- Check: {READ_AT}\n  Suite: api-tests\n"), "");
        repo.replace(BALANCE_TESTS, &marker(READ_AT), "");
        repo.replace(
            CREATION_VERIFICATION,
            &format!("- Check: {CREATE_REPLAY}\n  Suite: api-tests\n  A replayed creation counts toward the limit although it creates nothing.\n"),
            "",
        );
        repo.replace(CREATION_TESTS, &marker(CREATE_REPLAY), "");

        let findings = repo.lint_findings(1);
        assert_eq!(findings.len(), 2, "at the top: {at_the_top}, {findings:#?}");
        for (requirement, scenario) in [(BALANCE, AT_LIMIT), (CREATION, REPLAY)] {
            assert!(
                findings.iter().any(|finding| finding_text(finding).contains(requirement) && finding_text(finding).contains(scenario)),
                "no finding names {scenario} of {requirement}: {findings:#?}"
            );
        }
    }
}

// behavior-alpha-14-names: A use that asks for more reviewers than its pattern does is not a lint finding
#[test]
fn a_use_that_asks_for_more_reviewers_than_its_pattern_is_not_a_lint_finding() {
    let repo = uses();
    declare_in_pattern(&repo, false, "Review: required, 2 reviewers");
    declare_under_heading(&repo, CREATION_VERIFICATION, CREATION_HEADING, "Review: required, 3 reviewers");
    write_root(&repo, PATTERN_REALIZATION, PATTERN_REQUIREMENT);
    root_the_uses(&repo);
    assert_lint_clean(&repo);

    // A use may also require what its pattern does not.
    let raised = uses();
    declare_under_heading(&raised, CREATION_VERIFICATION, CREATION_HEADING, "Checks: required\nReview: required");
    write_root(&raised, CREATION_REALIZATION, CREATION);
    assert_lint_clean(&raised);
}

// behavior-alpha-14-names: A use that declares `Review: required` under a pattern that asks for 2 reviewers is a lint finding
#[test]
fn a_use_that_declares_one_reviewer_under_a_pattern_that_asks_for_two_is_a_lint_finding() {
    for (asked, declared) in [
        ("Review: required, 2 reviewers", "Review: required"),
        ("Review: required, 3 reviewers", "Review: required, 2 reviewers"),
    ] {
        let repo = uses();
        declare_in_pattern(&repo, false, asked);
        declare_under_heading(&repo, CREATION_VERIFICATION, CREATION_HEADING, declared);
        write_root(&repo, PATTERN_REALIZATION, PATTERN_REQUIREMENT);
        root_the_uses(&repo);
        expect_lower_declaration_in_creation(&repo, declared);
    }
}

// behavior-alpha-14-names: That finding compares the use's `verification.md` with the pattern's
#[test]
fn that_finding_compares_the_uses_verification_with_the_patterns() {
    for at_the_top in [false, true] {
        let repo = uses();
        declare_in_pattern(&repo, at_the_top, "Review: required");
        declare_under_heading(&repo, CREATION_VERIFICATION, CREATION_HEADING, "Review: required");
        write_root(&repo, PATTERN_REALIZATION, PATTERN_REQUIREMENT);
        root_the_uses(&repo);
        assert_lint_clean(&repo);
        // The use's file stays as it is: only what the pattern's asks for changes. Balance reads
        // declares nothing, so it takes the count and is not reported.
        repo.replace(PATTERN_VERIFICATION, "Review: required\n", "Review: required, 2 reviewers\n");
        expect_lower_declaration_in_creation(&repo, "Review: required");
    }
}

// behavior-alpha-14-names: A use that declares fewer reviewers than its pattern still asks for the pattern's count
#[test]
fn a_use_that_declares_fewer_reviewers_than_its_pattern_still_asks_for_the_patterns_count() {
    // No output prints a count, so a change diff shows it: it reports a Requirement that asks for
    // fewer reviewers than before.
    let repo = uses();
    declare_in_pattern(&repo, false, "Review: required, 2 reviewers");
    repo.commit_all("the pattern asks for two reviewers");
    on_branch(&repo);
    declare_under_heading(&repo, CREATION_VERIFICATION, CREATION_HEADING, "Review: required");
    let document = diff_json(&repo);
    assert_eq!(document["rigor_lowered"], json!([]), "the lower line takes no reviewer away: {document:#}");

    // With the lower line already there, the use asked for two, so the pattern's lower count is
    // one reviewer fewer for the use too.
    let repo = uses();
    declare_in_pattern(&repo, false, "Review: required, 2 reviewers");
    declare_under_heading(&repo, CREATION_VERIFICATION, CREATION_HEADING, "Review: required");
    repo.commit_all("payout creation declares one reviewer under a pattern that asks for two");
    on_branch(&repo);
    repo.replace(PATTERN_VERIFICATION, "Review: required, 2 reviewers\n", "Review: required\n");
    let document = diff_json(&repo);
    let lost = json!({ "kind": "reviewers", "requirement": CREATION });
    assert!(array_field(&document, "rigor_lowered").contains(&lost), "the use asked for two reviewers: {document:#}");
}

// Status of a pattern and of its uses

/// The pattern requires a review, the tree is committed and every Check has run.
fn proven_with_realization() -> Repo {
    let repo = uses_with_realization();
    repo.azimuth(&["run"]);
    repo
}

// behavior-patterns: A pattern is an entry of its own in `azimuth status`
#[test]
fn a_pattern_is_an_entry_of_its_own_in_status() {
    let repo = uses();
    let status = repo.status_json();
    let entry = pattern_in(&status, PATTERN);
    assert_eq!(entry["name"], PATTERN, "{status:#}");
    assert_eq!(repo.status_json()["requirements"].as_array().cloned().unwrap_or_default().iter().filter(|r| r["id"] == PATTERN_REQUIREMENT).count(), 0, "the pattern is listed as a Requirement");
}

// behavior-patterns: A pattern is an entry of its own in `azimuth change diff`
#[test]
fn a_pattern_is_an_entry_of_its_own_in_change_diff() {
    let repo = uses();
    on_branch(&repo);
    repo.replace(PATTERN_SPEC, "Every one of them is served.", "Every one of them is served at once.");
    let document = diff_json(&repo);
    assert_eq!(strings_of(&document["patterns"]["changed"]), vec![PATTERN.to_string()], "{document:#}");
    assert!(document["requirements"]["changed"].as_array().is_some_and(|list| !list.iter().any(|id| id == PATTERN_REQUIREMENT)), "the pattern is listed among the Requirements: {document:#}");
}

// behavior-alpha-14-names: A pattern that no capability uses is shown as used by nothing
#[test]
fn a_pattern_that_no_module_uses_is_shown_as_used_by_nothing() {
    let repo = uses();
    add_unused_pattern(&repo);
    let text = status_text(&repo);
    assert!(text.contains("used by nothing"), "{text}");
}

// behavior-alpha-14-names: `azimuth status` names a pattern that no capability uses
#[test]
fn status_names_a_pattern_that_no_module_uses() {
    let repo = uses();
    add_unused_pattern(&repo);
    let text = status_text(&repo);
    let line = line_with(&text, "fast-refusal");
    assert!(line.contains("used by nothing") || text[first_at(&text, "fast-refusal")..].contains("used by nothing"), "{text}");
}

// behavior-alpha-14-names: `azimuth status` names a pattern whose Requirement's review is required, with that review owed
#[test]
fn status_names_a_pattern_that_declares_a_realization_review_with_that_review_owed() {
    let repo = proven_with_realization();
    let text = status_text(&repo);
    assert!(text.contains(PATTERN), "{text}");
    let entry = pattern_in(&repo.status_json(), PATTERN);
    assert_eq!(entry["review"]["state"], "owed", "{entry:#}");
}

// behavior-alpha-14-names: The reason for that pattern says "this version records no reviews"
#[test]
fn the_reason_for_that_pattern_says_this_version_records_no_reviews() {
    let repo = proven_with_realization();
    let entry = pattern_in(&repo.status_json(), PATTERN);
    assert_eq!(entry["review"], json!({ "state": "owed", "reason": "this version records no reviews" }), "{entry:#}");
    let text = status_text(&repo);
    assert!(text[first_at(&text, PATTERN)..].contains("this version records no reviews"), "{text}");
}

// behavior-alpha-14-names: A pattern whose Requirement's review is not required and that a capability uses is not named by `azimuth status`
#[test]
fn a_pattern_that_declares_no_realization_and_that_a_module_uses_is_not_named_by_status() {
    let repo = proven();
    let text = status_text(&repo);
    assert!(!text.contains(PATTERN), "{text}");
    assert!(pattern_names(&repo.status_json()).contains(PATTERN), "the pattern is still an entry of the document");
}

// behavior-patterns: A pattern with nothing owed is not named by `azimuth status`
#[test]
fn a_pattern_with_nothing_owed_is_not_named_by_status() {
    let repo = proven();
    repo.write(PATTERN_README, "What the pattern is for.\n");
    repo.commit_all("the pattern explains itself");
    repo.azimuth(&["run"]);
    let output = repo.azimuth(&["status"]);
    output.expect_status(0);
    let text = output.text();
    assert!(!text.contains(PATTERN), "{text}");
    let lines: Vec<&str> = output.stdout.lines().filter(|line| !line.trim().is_empty()).collect();
    assert_eq!(lines.len(), 1, "everything is proven, so status prints one line: {text}");
}

// behavior-patterns: Under a pattern it names, `azimuth status` lists each use by its Requirement id with the state it gives that Requirement
#[test]
fn under_a_pattern_it_names_status_lists_each_use_by_its_requirement_id_with_its_state() {
    let repo = uses_with_realization();
    repo.replace(BALANCE_VERIFICATION, &format!("- Check: {READ_AT}\n  Suite: api-tests\n"), "");
    repo.replace(BALANCE_TESTS, &marker(READ_AT), "");
    repo.commit_all("balance reads lose a Check");
    repo.azimuth(&["run"]);
    let text = status_text(&repo);
    let pattern = first_at(&text, PATTERN);
    let creation = first_at(&text, CREATION);
    let balance = first_at(&text, BALANCE);
    assert!(pattern < creation && pattern < balance, "the uses are not listed under the pattern: {text}");
    let creation_line = text.lines().find(|line| line.contains(CREATION)).unwrap_or_default();
    let balance_line = text.lines().find(|line| line.contains(BALANCE)).unwrap_or_default();
    assert!(creation_line.contains("incomplete"), "{creation_line}");
    assert!(balance_line.contains("incomplete"), "{balance_line}");
}

// behavior-patterns: Under a pattern it names, `azimuth status` names the owed Checks and gaps of a use under that use
#[test]
fn under_a_pattern_it_names_status_names_the_owed_checks_and_gaps_of_a_use_under_that_use() {
    let repo = uses_with_realization();
    repo.replace(BALANCE_VERIFICATION, &format!("- Check: {READ_AT}\n  Suite: api-tests\n"), "");
    repo.replace(BALANCE_TESTS, &marker(READ_AT), "");
    repo.replace(CREATION_TESTS, &marker(CREATE_OVER), &marker(CREATE_OVER).replace("passed", "failed"));
    repo.commit_all("a known fail and a gap");
    repo.azimuth(&["run"]);
    let text = status_text(&repo);
    let creation = first_at(&text, CREATION);
    let balance = first_at(&text, BALANCE);
    let owed = first_at(&text, CREATE_OVER);
    assert!(text[balance..].contains(AT_LIMIT), "the gap is not named under {BALANCE}: {text}");
    let gap = text[balance..].find(AT_LIMIT).map(|at| at + balance).unwrap_or_default();
    assert!(first_at(&text, PATTERN) < creation, "{text}");
    assert!(owed > creation, "the owed Check is not named under its use: {text}");
    assert!(gap > balance, "{text}");
    if creation < balance {
        assert!(owed < balance, "the owed Check of {CREATION} is named under {BALANCE}: {text}");
    } else {
        assert!(gap < creation, "the gap of {BALANCE} is named under {CREATION}: {text}");
    }
}

// behavior-patterns: A pattern never shows "proven"
#[test]
fn a_pattern_never_shows_proven() {
    let repo = proven_with_realization();
    let entry = pattern_in(&repo.status_json(), PATTERN);
    assert!(all_strings(&entry).iter().all(|text| text != "proven"), "{entry:#}");
    let text = status_text(&repo);
    let line = line_with(&text, PATTERN);
    assert!(!line.contains("proven"), "{line}");
    let unused = uses();
    add_unused_pattern(&unused);
    let text = status_text(&unused);
    let line = line_with(&text, "fast-refusal");
    assert!(!line.contains("proven"), "{line}");
}

// behavior-patterns: Totals count the Scenarios of each use
#[test]
fn totals_count_the_scenarios_of_each_use() {
    let repo = proven();
    let status = repo.status_json();
    let scenarios_of = |id: &str| req(&status, id)["scenarios"].as_array().unwrap().len();
    assert_eq!(scenarios_of(CREATION), 3, "the two Scenarios of the pattern and the use's own: {status:#}");
    assert_eq!(scenarios_of(BALANCE), 2, "{status:#}");
    let text = status_text(&repo);
    assert!(text.contains("4 Requirement"), "the quiet line counts the Requirements of the two modules and the two uses: {text}");
}

// behavior-patterns: Totals never count the Scenarios of the pattern itself
#[test]
fn totals_never_count_the_scenarios_of_the_pattern_itself() {
    let repo = proven();
    let status = repo.status_json();
    let all: usize = status["requirements"].as_array().unwrap().iter().map(|r| r["scenarios"].as_array().unwrap().len()).sum();
    assert_eq!(all, 4 + 3 + 2, "the sample's four, the use's three, the other use's two: {status:#}");
    assert!(requirement_in(&status, PATTERN_REQUIREMENT).is_none(), "the pattern's Requirement is counted: {status:#}");
    assert!(status_text(&repo).contains("4 Requirement"), "the quiet line counts the pattern's Requirement");
}

// behavior-patterns: `azimuth status` names each gap that a use has from a Scenario it takes from its pattern
#[test]
fn status_names_each_gap_that_a_use_has_from_a_scenario_it_takes_from_its_pattern() {
    let repo = uses();
    repo.replace(BALANCE_VERIFICATION, &format!("- Check: {READ_AT}\n  Suite: api-tests\n"), "");
    repo.replace(BALANCE_TESTS, &marker(READ_AT), "");
    repo.replace(CREATION_VERIFICATION, &format!("- Check: {CREATE_OVER}\n  Suite: api-tests\n"), "");
    repo.replace(CREATION_TESTS, &marker(CREATE_OVER), "");
    let text = status_text(&repo);
    assert!(text[first_at(&text, BALANCE)..].contains(AT_LIMIT), "{text}");
    assert!(text[first_at(&text, CREATION)..].contains(OVER_LIMIT), "{text}");
}

// behavior-alpha-14-names: A capability that becomes a use has a gap for each Scenario of the pattern that it never had, until its test exists
#[test]
fn a_module_that_becomes_a_use_has_a_gap_for_each_scenario_of_the_pattern_it_never_had() {
    let repo = module_that_will_become_a_use();
    repo.replace(BALANCE_VERIFICATION, &format!("#### Scenario: request-at-the-limit-is-served\n- Check: {READ_AT}\n  Suite: api-tests\n  Through the API, 600 balance reads in a minute are all answered.\n\n"), "");
    repo.replace(BALANCE_TESTS, &marker(READ_AT), "");
    repo.replace(BALANCE_SPEC, "#### Scenario: request-at-the-limit-is-served\nA partner reads 600 times in a minute. Every read is served.\n\n", "");
    repo.commit_all("a module with one Scenario");
    let before = repo.status_json();
    let scenarios = req(&before, BALANCE)["scenarios"].as_array().cloned().unwrap_or_default();
    assert!(scenarios.iter().all(|s| s["id"] != AT_LIMIT), "{before:#}");
    repo.write(BALANCE_SPEC, BALANCE_SPEC_TEXT);
    let status = repo.status_json();
    let scenario = scenario_in(&status, BALANCE, AT_LIMIT);
    assert_eq!(count(&scenario["checks"]), 0, "{status:#}");
    assert!(status_text(&repo).contains(AT_LIMIT));
    repo.replace(BALANCE_VERIFICATION, "#### Scenario: request-over-the-limit-is-refused\n", &format!("#### Scenario: request-at-the-limit-is-served\n- Check: {READ_AT}\n  Suite: api-tests\n\n#### Scenario: request-over-the-limit-is-refused\n"));
    repo.write(BALANCE_TESTS, &(marker(READ_AT) + &marker(READ_OVER)));
    let status = repo.status_json();
    let scenario = scenario_in(&status, BALANCE, AT_LIMIT);
    assert_eq!(count(&scenario["checks"]), 1, "the gap goes when its test exists: {status:#}");
}

// What a pattern change makes owed

fn spec_scenario_edit(repo: &Repo) {
    repo.replace(PATTERN_SPEC, "Every one of them is served.", "Every one of them is served at once.");
}

fn at_limit_claim_edit(repo: &Repo) {
    repo.replace(PATTERN_VERIFICATION, "gets every one served.", "is served in full.");
}

fn over_limit_claim_edit(repo: &Repo) {
    repo.replace(PATTERN_VERIFICATION, "is refused and the others are served.", "is turned away and the others are served.");
}

// behavior-patterns: Until reviews exist, a pattern change makes the Checks of its uses owed
#[test]
fn until_reviews_exist_a_pattern_change_makes_the_checks_of_its_uses_owed() {
    let repo = proven();
    assert!(status_checks(&repo.status_json()).values().all(|check| check["state"] == "kept"));
    spec_scenario_edit(&repo);
    let checks = status_checks(&repo.status_json());
    for check in [CREATE_AT, CREATE_OVER, CREATE_REPLAY, READ_AT, READ_OVER] {
        assert_eq!(checks.get(check).map(|entry| entry["state"].clone()), Some(json!("owed")), "{check}: {checks:#?}");
    }
}

// behavior-patterns: `azimuth change diff` names the uses that a pattern change reaches
#[test]
fn change_diff_names_the_uses_that_a_pattern_change_reaches() {
    let repo = uses();
    on_branch(&repo);
    spec_scenario_edit(&repo);
    let document = diff_json(&repo);
    assert_eq!(ids_of(&document["uses_reached"]), set_of(&[CREATION, BALANCE]), "{document:#}");
    let text = diff_text(&repo);
    assert!(text.contains(CREATION) && text.contains(BALANCE), "{text}");
}

// behavior-patterns: `azimuth change diff` for a changed pattern names it once, then the uses the change reaches
#[test]
fn change_diff_for_a_changed_pattern_names_it_once_then_the_uses_the_change_reaches() {
    let repo = uses();
    on_branch(&repo);
    spec_scenario_edit(&repo);
    at_limit_claim_edit(&repo);
    let document = diff_json(&repo);
    assert_eq!(strings_of(&document["patterns"]["changed"]), vec![PATTERN.to_string()], "two files of one pattern changed: {document:#}");
    let text = diff_text(&repo);
    let pattern = first_at(&text, PATTERN);
    assert!(pattern < first_at(&text, CREATION) && pattern < first_at(&text, BALANCE), "{text}");
}

// behavior-patterns: `azimuth change diff` for a changed claim names every Check with prose of its own under it
#[test]
fn change_diff_for_a_changed_claim_names_every_check_with_prose_of_its_own_under_it() {
    let repo = uses();
    on_branch(&repo);
    over_limit_claim_edit(&repo);
    let document = diff_json(&repo);
    let own = ids_of(&document["checks_with_own_claim"]);
    assert!(own.contains(READ_OVER), "{document:#}");
    assert!(!own.contains(CREATE_OVER) && !own.contains(CREATE_AT), "a Check that takes the claim is named: {document:#}");
}

// behavior-patterns: A changed claim of the pattern makes the Check under it that takes it owed in every use
#[test]
fn a_changed_claim_of_the_pattern_makes_the_check_under_it_that_takes_it_owed_in_every_use() {
    let repo = proven();
    at_limit_claim_edit(&repo);
    for check in [CREATE_AT, READ_AT] {
        let document = repo.check_show(check);
        assert_eq!(document["state"], "owed", "{document:#}");
        assert!(parts_changed_set(&document).contains("claim"), "{document:#}");
    }
}

// behavior-patterns: A changed claim of the pattern leaves the claim part of a use's Check with prose of its own unchanged
#[test]
fn a_changed_claim_leaves_the_claim_part_of_a_check_with_prose_of_its_own_unchanged() {
    let repo = proven();
    over_limit_claim_edit(&repo);
    let own = repo.check_show(READ_OVER);
    assert!(!parts_changed_set(&own).contains("claim"), "{own:#}");
    assert!(parts_changed_set(&repo.check_show(CREATE_OVER)).contains("claim"), "the Check that takes the claim changed its claim part");
}

// behavior-patterns: `azimuth change diff` names a use's Check that has prose of its own under a changed claim
#[test]
fn change_diff_names_a_uses_check_that_has_prose_of_its_own_under_a_changed_claim() {
    let repo = uses();
    on_branch(&repo);
    over_limit_claim_edit(&repo);
    let text = diff_text(&repo);
    assert!(text.contains(READ_OVER), "{text}");
}

// behavior-patterns: A changed Scenario of the pattern leaves the claim part of every Check of every use unchanged
#[test]
fn a_changed_scenario_of_the_pattern_leaves_the_claim_part_of_every_check_of_every_use_unchanged() {
    let repo = proven();
    assert_eq!(repo.check_show(CREATE_AT)["claim"], CREATE_AT_CLAIM, "the claim is the pattern's, with the fillings");
    spec_scenario_edit(&repo);
    for check in [CREATE_AT, CREATE_OVER, CREATE_REPLAY, READ_AT, READ_OVER] {
        assert!(!parts_changed_set(&repo.check_show(check)).contains("claim"), "{check}: {}", repo.check_show(check));
    }
}

fn add_burst_term(repo: &Repo) {
    repo.replace(PATTERN_SPEC, "Term: window.", "Term: burst. a short spike of requests above the usual rate\nTerm: window.");
    repo.replace(PATTERN_SPEC, "any *window*. A request", "any *window*, *burst* included. A request");
}

// behavior-patterns: A term added to the pattern is a lint finding in every use, until each use is brought in line
#[test]
fn a_term_added_to_the_pattern_is_a_lint_finding_in_every_use_until_each_use_is_brought_in_line() {
    let repo = uses();
    add_burst_term(&repo);
    let findings = repo.lint_findings(1);
    for file in [CREATION_SPEC, BALANCE_SPEC] {
        assert!(!findings_naming(&findings, file, &["burst"]).is_empty(), "{file}: {findings:#?}");
    }
    for file in [CREATION_SPEC, BALANCE_SPEC] {
        repo.replace(file, "Fill: window.", "Fill: burst. ten requests\nFill: window.");
    }
    assert_lint_clean(&repo);
}

// behavior-patterns: A term renamed in the pattern is a lint finding in every use, until each use is brought in line
#[test]
fn a_term_renamed_in_the_pattern_is_a_lint_finding_in_every_use_until_each_use_is_brought_in_line() {
    let repo = uses();
    repo.replace(PATTERN_SPEC, "Term: window.", "Term: period.");
    for file in [PATTERN_SPEC, PATTERN_VERIFICATION] {
        let text = repo.read(file).replace("*window*", "*period*");
        repo.write(file, &text);
    }
    let findings = repo.lint_findings(1);
    for file in [CREATION_SPEC, BALANCE_SPEC] {
        assert!(!findings_naming(&findings, file, &["period"]).is_empty(), "{file}: {findings:#?}");
    }
    for file in [CREATION_SPEC, BALANCE_SPEC] {
        repo.replace(file, "Fill: window.", "Fill: period.");
    }
    assert_lint_clean(&repo);
}

// behavior-patterns: A term removed from the pattern is a lint finding in every use, until each use is brought in line
#[test]
fn a_term_removed_from_the_pattern_is_a_lint_finding_in_every_use_until_each_use_is_brought_in_line() {
    let repo = uses();
    repo.replace(PATTERN_SPEC, "Term: window. the span of time in which requests are counted\n", "");
    for file in [PATTERN_SPEC, PATTERN_VERIFICATION] {
        let text = repo.read(file).replace("*window*", "window");
        repo.write(file, &text);
    }
    let findings = repo.lint_findings(1);
    for file in [CREATION_SPEC, BALANCE_SPEC] {
        assert!(!findings_naming(&findings, file, &["window"]).is_empty(), "{file}: {findings:#?}");
    }
    for file in [CREATION_SPEC, BALANCE_SPEC] {
        without_fill(&repo, file, "window");
    }
    assert_lint_clean(&repo);
}

// behavior-patterns: A Scenario renamed in the pattern is a lint finding in every use, until each use is brought in line
#[test]
fn a_scenario_renamed_in_the_pattern_is_a_lint_finding_in_every_use_until_each_use_is_brought_in_line() {
    let repo = uses();
    for file in [PATTERN_SPEC, PATTERN_VERIFICATION] {
        repo.replace(file, "request-over-the-limit-is-refused", "request-beyond-the-limit-is-refused");
    }
    let findings = repo.lint_findings(1);
    for file in [CREATION_VERIFICATION, BALANCE_VERIFICATION] {
        assert!(!findings_at(&findings, file, None).is_empty(), "{file}: {findings:#?}");
    }
    for file in [CREATION_VERIFICATION, BALANCE_VERIFICATION] {
        repo.replace(file, "request-over-the-limit-is-refused", "request-beyond-the-limit-is-refused");
    }
    assert_lint_clean(&repo);
}

fn remove_at_limit_from_the_pattern(repo: &Repo) {
    repo.replace(PATTERN_SPEC, "#### Scenario: request-at-the-limit-is-served\nA *caller* makes exactly the *limit* of requests in a *window*.\nEvery one of them is served.\n\n", "");
    repo.replace(PATTERN_VERIFICATION, "#### Scenario: request-at-the-limit-is-served\nA *caller* that makes exactly the *limit* of requests in a *window* gets every one served.\n\n", "");
}

fn remove_balances_check_at_the_limit(repo: &Repo) {
    repo.replace(BALANCE_VERIFICATION, &format!("#### Scenario: request-at-the-limit-is-served\n- Check: {READ_AT}\n  Suite: api-tests\n\n"), "");
    repo.replace(BALANCE_TESTS, &marker(READ_AT), "");
}

// behavior-patterns: A Scenario removed from the pattern is a lint finding in every use that still has a Check under it
#[test]
fn a_scenario_removed_from_the_pattern_is_a_lint_finding_in_every_use_that_still_has_a_check_under_it() {
    let repo = uses();
    remove_balances_check_at_the_limit(&repo);
    remove_at_limit_from_the_pattern(&repo);
    let findings = repo.lint_findings(1);
    assert!(!findings_at(&findings, CREATION_VERIFICATION, None).is_empty(), "{findings:#?}");
    assert!(findings_at(&findings, BALANCE_VERIFICATION, None).is_empty(), "a use with no Check under it is named: {findings:#?}");
    let both = uses();
    remove_at_limit_from_the_pattern(&both);
    let findings = both.lint_findings(1);
    for file in [CREATION_VERIFICATION, BALANCE_VERIFICATION] {
        assert!(!findings_at(&findings, file, None).is_empty(), "{file}: {findings:#?}");
    }
}

// behavior-patterns: A Scenario removed from the pattern stays in a use as that use's own when the same change adds it to the use
#[test]
fn a_scenario_removed_from_the_pattern_stays_in_a_use_as_its_own_when_the_same_change_adds_it() {
    let repo = uses();
    remove_at_limit_from_the_pattern(&repo);
    repo.append(CREATION_SPEC, "\n#### Scenario: request-at-the-limit-is-served\nA partner makes exactly 100 creations in a minute. Every one is accepted.\n");
    let findings = repo.lint_findings(1);
    assert!(findings_at(&findings, CREATION_VERIFICATION, None).is_empty(), "the use kept the Scenario as its own: {findings:#?}");
    assert!(findings_at(&findings, CREATION_SPEC, None).is_empty(), "{findings:#?}");
    assert!(!findings_at(&findings, BALANCE_VERIFICATION, None).is_empty(), "the other use did not: {findings:#?}");
}

// behavior-alpha-14-names: A capability that becomes a use has each Check that now takes the pattern's claim owed
#[test]
fn a_module_that_becomes_a_use_has_each_check_that_now_takes_the_patterns_claim_owed() {
    let repo = module_that_will_become_a_use();
    repo.azimuth(&["run"]);
    assert_eq!(repo.check_show(READ_AT)["state"], "kept");
    become_a_use(&repo);
    let taker = repo.check_show(READ_AT);
    assert_eq!(taker["state"], "owed", "{taker:#}");
    assert!(parts_changed_set(&taker).contains("claim"), "{taker:#}");
    assert!(taker["claim"].as_str().unwrap_or_default().contains("limit (600 balance reads)"), "{taker:#}");
    let own = repo.check_show(READ_OVER);
    assert!(!parts_changed_set(&own).contains("claim"), "a Check with prose of its own kept its claim: {own:#}");
}

// behavior-alpha-14-names: A capability that becomes a use keeps the ids of its Checks
#[test]
fn a_module_that_becomes_a_use_keeps_the_ids_of_its_checks() {
    let repo = module_that_will_become_a_use();
    on_branch(&repo);
    become_a_use(&repo);
    let document = diff_json(&repo);
    assert!(listed_ids(&document, "checks", "added").is_empty(), "{document:#}");
    assert!(listed_ids(&document, "checks", "removed").is_empty(), "{document:#}");
    assert!(listed_ids(&document, "requirements", "added").is_empty() && listed_ids(&document, "requirements", "removed").is_empty(), "{document:#}");
    assert!(listed_ids(&document, "requirements", "changed").contains(&BALANCE.to_string()), "the intent changed: {document:#}");
}

fn listed_ids(document: &Value, kind: &str, which: &str) -> Vec<String> {
    assert!(document[kind][which].is_array(), "`{kind}.{which}` is not a list: {document:#}");
    strings_of(&document[kind][which])
}

// The class of a pattern's files

fn class_after(edit: impl FnOnce(&Repo)) -> String {
    let repo = uses();
    on_branch(&repo);
    edit(&repo);
    class_of_diff(&repo)
}

fn pattern_edit(file: &'static str) -> impl FnOnce(&Repo) {
    move |repo: &Repo| match file {
        PATTERN_SPEC => spec_scenario_edit(repo),
        PATTERN_VERIFICATION => at_limit_claim_edit(repo),
        PATTERN_REALIZATION => repo.write(PATTERN_REALIZATION, "The shared limiter counts.\n"),
        _ => repo.write(PATTERN_README, "What the pattern is for.\n"),
    }
}

fn module_edit(file: &'static str) -> impl FnOnce(&Repo) {
    move |repo: &Repo| match file {
        PATTERN_SPEC => repo.replace(LENDING_SPEC, "A loan is one book", "A loan is a single book"),
        PATTERN_VERIFICATION => repo.replace(LENDING_VERIFICATION, "The desk refuses a sixth loan", "The desk turns down a sixth loan"),
        PATTERN_REALIZATION => repo.write("azimuth/capabilities/lending/realization.md", "The limit is counted at the desk.\n"),
        _ => repo.write("azimuth/capabilities/lending/README.md", "What lending is for.\n"),
    }
}

// behavior-alpha-14-names: A pattern's files take the class of a capability's file with the same name in `azimuth change diff`
#[test]
fn a_patterns_files_take_the_class_of_a_modules_file_with_the_same_name() {
    for file in [PATTERN_SPEC, PATTERN_VERIFICATION, PATTERN_REALIZATION, PATTERN_README] {
        assert_eq!(class_after(pattern_edit(file)), class_after(module_edit(file)), "{file}");
    }
}

// behavior-alpha-14-names: A change to a pattern's `intent.md` is class D
#[test]
fn a_change_to_a_patterns_specification_is_class_d() {
    assert_eq!(class_after(pattern_edit(PATTERN_SPEC)), "D");
}

// behavior-alpha-14-names: A change to a pattern's `verification.md` is class C
#[test]
fn a_change_to_a_patterns_verification_is_class_c() {
    assert_eq!(class_after(pattern_edit(PATTERN_VERIFICATION)), "C");
}

// behavior-alpha-14-names: A change to a pattern's `realization.md` is class B
#[test]
fn a_change_to_a_patterns_realization_is_class_b() {
    assert_eq!(class_after(pattern_edit(PATTERN_REALIZATION)), "B");
}

// behavior-alpha-14-names: A change to a pattern's `README.md` is class A
#[test]
fn a_change_to_a_patterns_readme_is_class_a() {
    assert_eq!(class_after(pattern_edit(PATTERN_README)), "A");
}

// behavior-alpha-14-names: An edit of a pattern raises the class of a change as the same edit in a capability would
#[test]
fn an_edit_of_a_pattern_raises_the_class_of_a_change_as_the_same_edit_in_a_module_would() {
    assert_eq!(class_after(|repo| { pattern_edit(PATTERN_README)(repo); pattern_edit(PATTERN_VERIFICATION)(repo); }), "C");
    assert_eq!(class_after(|repo| { pattern_edit(PATTERN_README)(repo); pattern_edit(PATTERN_REALIZATION)(repo); }), "B");
    assert_eq!(class_after(|repo| { pattern_edit(PATTERN_REALIZATION)(repo); pattern_edit(PATTERN_SPEC)(repo); }), "D");
    assert_eq!(class_after(|repo| { module_edit(PATTERN_README)(repo); module_edit(PATTERN_VERIFICATION)(repo); }), "C");
    assert_eq!(class_after(|repo| repo.replace(PATTERN_SPEC, "Term: caller. whoever sends requests, known by an identity", "Term: caller. whoever sends requests, known by its identity")), "D", "a term is part of the specification");
}

// Reading errors about patterns and their uses

fn error_messages(document: &Value) -> Vec<String> {
    document["errors"].as_array().unwrap().iter().map(|error| error["message"].as_str().unwrap_or_default().to_string()).collect()
}

// behavior-alpha-14-names: A pattern's `intent.md` with no Requirement is a reading error
#[test]
fn a_patterns_specification_with_no_requirement_is_a_reading_error() {
    let repo = uses();
    repo.write(PATTERN_SPEC, "Term: caller. whoever sends requests, known by an identity\n");
    repo.expect_reading_error(Some(PATTERN_SPEC), None);
}

// behavior-alpha-14-names: A pattern's `intent.md` with two Requirements is a reading error
#[test]
fn a_patterns_specification_with_two_requirements_is_a_reading_error() {
    let repo = uses();
    repo.append(PATTERN_SPEC, "\n### Requirement: a-second-promise-is-kept\nA second promise stands in the same pattern.\nReason: a pattern may be written wrongly.\n");
    repo.expect_reading_error(Some(PATTERN_SPEC), None);
}

// behavior-patterns: A `- Check:` line in a pattern's `verification.md` is a reading error
#[test]
fn a_check_line_in_a_patterns_verification_is_a_reading_error() {
    let repo = uses();
    repo.replace(PATTERN_VERIFICATION, "#### Scenario: request-at-the-limit-is-served\n", "#### Scenario: request-at-the-limit-is-served\n- Check: pattern-check-is-declared\n");
    let line = repo.line_of(PATTERN_VERIFICATION, "- Check:");
    repo.expect_reading_error(Some(PATTERN_VERIFICATION), Some(line));
}

// behavior-patterns: A `Suite:` line in a pattern's `verification.md` is a reading error
#[test]
fn a_suite_line_in_a_patterns_verification_is_a_reading_error() {
    let repo = uses();
    repo.replace(PATTERN_VERIFICATION, "gets every one served.\n", "gets every one served.\nSuite: api-tests\n");
    let line = repo.line_of(PATTERN_VERIFICATION, "Suite:");
    repo.expect_reading_error(Some(PATTERN_VERIFICATION), Some(line));
}

// behavior-alpha-14-names: A Requirement id of a pattern that is also the id of a Requirement in a capability is a reading error
#[test]
fn a_requirement_id_of_a_pattern_that_is_also_the_id_of_a_requirement_in_a_module_is_a_reading_error() {
    let repo = uses();
    for file in [PATTERN_SPEC, PATTERN_VERIFICATION] {
        repo.replace(file, "requests-are-rate-limited", LOAN_LIMIT);
    }
    let document = repo.expect_reading_error(None, None);
    assert!(error_messages(&document).iter().any(|message| message.contains(LOAN_LIMIT)), "{document:#}");
}

// behavior-patterns: A Requirement id of a pattern that is also the id of another pattern's Requirement is a reading error
#[test]
fn a_requirement_id_of_a_pattern_that_is_also_the_id_of_another_patterns_requirement_is_a_reading_error() {
    let repo = uses();
    repo.write("azimuth/patterns/other/throttling/intent.md", PATTERN_SPEC_TEXT);
    let document = repo.expect_reading_error(None, None);
    assert!(error_messages(&document).iter().any(|message| message.contains(PATTERN_REQUIREMENT)), "{document:#}");
}

// behavior-patterns: Two `Pattern:` lines under one Requirement are a reading error
#[test]
fn two_pattern_lines_under_one_requirement_are_a_reading_error() {
    let repo = uses();
    repo.replace(CREATION_SPEC, "Pattern: rate-limiting\n", "Pattern: rate-limiting\nPattern: rate-limiting\n");
    repo.expect_reading_error(Some(CREATION_SPEC), None);
}

// behavior-patterns: A Check with no prose under a Scenario whose pattern gives it no claim is a reading error
#[test]
fn a_check_with_no_prose_under_a_scenario_whose_pattern_gives_it_no_claim_is_a_reading_error() {
    let repo = uses();
    repo.replace(PATTERN_VERIFICATION, "A request beyond the *limit* in a *window* is refused and the others are served.\n", "");
    repo.expect_reading_error(Some(CREATION_VERIFICATION), None);
    let no_file = uses();
    no_file.remove(PATTERN_VERIFICATION);
    no_file.expect_reading_error(Some(CREATION_VERIFICATION), None);
}

// behavior-patterns: A Scenario of a use with the id of one of its pattern's Scenarios is a reading error
#[test]
fn a_scenario_of_a_use_with_the_id_of_one_of_its_patterns_scenarios_is_a_reading_error() {
    let repo = uses();
    repo.append(CREATION_SPEC, "\n#### Scenario: request-at-the-limit-is-served\nA partner makes exactly 100 creations in a minute. Every one is accepted.\n");
    repo.expect_reading_error(Some(CREATION_SPEC), None);
}

// behavior-alpha-14-names: A `verification.md` in a folder under `azimuth/patterns/` with no `intent.md` is a reading error
#[test]
fn a_verification_in_a_folder_under_the_patterns_folder_with_no_specification_is_a_reading_error() {
    let repo = uses();
    repo.write("azimuth/patterns/limits/stray/verification.md", PATTERN_VERIFICATION_TEXT);
    repo.expect_reading_error(Some("azimuth/patterns/limits/stray/verification.md"), None);
}

// behavior-alpha-14-names: A `realization.md` in a folder under `azimuth/patterns/` with no `intent.md` is a reading error
#[test]
fn a_realization_in_a_folder_under_the_patterns_folder_with_no_specification_is_a_reading_error() {
    let repo = uses();
    repo.write("azimuth/patterns/limits/stray/realization.md", "### Requirement: requests-are-rate-limited\nThe limiter counts.\n");
    repo.expect_reading_error(Some("azimuth/patterns/limits/stray/realization.md"), None);
}

// behavior-patterns: Two `Fill:` lines for one term under one Requirement are a reading error
#[test]
fn two_fill_lines_for_one_term_under_one_requirement_are_a_reading_error() {
    let repo = uses();
    repo.replace(CREATION_SPEC, "Fill: window. one minute\n", "Fill: window. one minute\nFill: window. sixty seconds\n");
    repo.expect_reading_error(Some(CREATION_SPEC), None);
}

fn with_a_reading_error_about_a_pattern() -> Repo {
    let repo = uses();
    on_branch(&repo);
    repo.replace(CREATION_SPEC, "Pattern: rate-limiting\n", "Pattern: rate-limiting\nPattern: rate-limiting\n");
    repo
}

// behavior-patterns: A reading error about a pattern stops every command
#[test]
fn a_reading_error_about_a_pattern_stops_every_command() {
    let repo = with_a_reading_error_about_a_pattern();
    for args in [
        vec!["status"],
        vec!["lint"],
        vec!["run"],
        vec!["run", "--lane", "commit"],
        vec!["requirement", "show", CREATION],
        vec!["check", "show", CREATE_AT],
        vec!["check", "run", CREATE_AT],
        vec!["change", "diff"],
    ] {
        let output = repo.azimuth(&args);
        output.expect_status(2);
        assert!(output.text().contains(CREATION_SPEC), "{args:?} does not name the file:\n{}", output.text());
    }
    assert!(repo.requested_checks().is_empty(), "a command ran a Check on a model it could not read");
}

// behavior-patterns: A reading error about a pattern ends the command with status 2
#[test]
fn a_reading_error_about_a_pattern_ends_the_command_with_status_2() {
    let repo = with_a_reading_error_about_a_pattern();
    for args in [vec!["status", "--json"], vec!["lint", "--json"], vec!["change", "diff", "--json"]] {
        let output = repo.azimuth(&args);
        output.expect_status(2);
        assert_eq!(output.json()["format"], "error-1", "{args:?}");
    }
}

// Lint and its exit status for patterns

fn with_a_finding_about_a_pattern() -> Repo {
    let repo = uses();
    without_fill(&repo, BALANCE_SPEC, "window");
    repo
}

// behavior-patterns: A finding about a pattern fails `azimuth lint`
#[test]
fn a_finding_about_a_pattern_fails_lint() {
    let repo = with_a_finding_about_a_pattern();
    let findings = repo.lint_findings(1);
    assert!(!findings_naming(&findings, BALANCE_SPEC, &["window"]).is_empty(), "{findings:#?}");
}

// behavior-patterns: A finding about a pattern fails `azimuth run --lane commit`
#[test]
fn a_finding_about_a_pattern_fails_the_commit_lane() {
    let repo = with_a_finding_about_a_pattern();
    let document = repo.run_json(&["--lane", "commit"], 1);
    let findings = document["findings"].as_array().cloned().unwrap_or_default();
    assert!(!findings_naming(&findings, BALANCE_SPEC, &["window"]).is_empty(), "{document:#}");
    assert_eq!(document["outcome"], "failure", "{document:#}");
}

// behavior-patterns: A finding about a pattern does not stop `azimuth run`, `azimuth status` or the other reading commands
#[test]
fn a_finding_about_a_pattern_does_not_stop_run_status_or_the_other_reading_commands() {
    let repo = with_a_finding_about_a_pattern();
    assert!(!findings_naming(&repo.lint_findings(1), BALANCE_SPEC, &["window"]).is_empty(), "the finding stands");
    let document = repo.run_json(&[], 0);
    assert_eq!(state_of(&document, READ_AT), "passed", "{document:#}");
    assert!(document.get("findings").is_none(), "{document:#}");
    let status = repo.status_json();
    assert!(requirement_in(&status, BALANCE).is_some(), "{status:#}");
    show_text(&repo, BALANCE);
    show_json(&repo, BALANCE);
    check_text(&repo, READ_AT);
    repo.check_show(READ_AT);
    on_branch(&repo);
    repo.write(PATTERN_README, "What the pattern is for.\n");
    diff_json(&repo);
}

// behavior-patterns: A finding about a pattern ends lint with status 1
#[test]
fn a_finding_about_a_pattern_ends_lint_with_status_1() {
    let repo = with_a_finding_about_a_pattern();
    let output = repo.azimuth(&["lint"]);
    output.expect_status(1);
    assert!(output.text().contains(BALANCE_SPEC) && output.text().contains("window"), "{}", output.text());
    assert!(!findings_naming(&repo.lint_findings(1), BALANCE_SPEC, &["window"]).is_empty());
}

// behavior-alpha-14-names: A Scenario that a use takes from its pattern and gives no Check is no lint finding when `Checks: required` does not apply
#[test]
fn a_scenario_that_a_use_takes_from_its_pattern_and_gives_no_check_is_no_lint_finding() {
    let repo = uses();
    repo.replace(
        PATTERN_SPEC,
        "#### Scenario: request-over-the-limit-is-refused\n",
        "#### Scenario: request-below-the-limit-is-served\nA *caller* makes fewer requests than the *limit* in a *window*.\nEvery one of them is served.\n\n#### Scenario: request-over-the-limit-is-refused\n",
    );
    assert_lint_clean(&repo);
    let text = status_text(&repo);
    assert!(text.contains("request-below-the-limit-is-served"), "the gap is named by status: {text}");
}

// The fields that patterns add to the `--json` documents

fn with_an_unused_pattern() -> Repo {
    let repo = uses();
    add_unused_pattern(&repo);
    repo
}

// behavior-alpha-14-names: The documents `status-2`, `requirement-2`, `check-1` and `change-2` keep their format names with patterns
#[test]
fn the_four_documents_keep_their_format_names_with_patterns() {
    let repo = uses();
    assert_eq!(repo.status_json()["format"], "status-2");
    assert_eq!(show_json(&repo, CREATION)["format"], "requirement-2");
    assert_eq!(show_json(&repo, PATTERN_REQUIREMENT)["format"], "requirement-2");
    assert_eq!(repo.check_show(CREATE_AT)["format"], "check-1");
    on_branch(&repo);
    spec_scenario_edit(&repo);
    assert_eq!(diff_json(&repo)["format"], "change-2");
    assert!(repo.status_json()["patterns"].is_array(), "a pattern field is missing from status-2");
}

// behavior-patterns: `azimuth status --json` has `patterns`, one entry for every pattern of the project
#[test]
fn status_json_has_patterns_one_entry_for_every_pattern_of_the_project() {
    let repo = with_an_unused_pattern();
    let status = repo.status_json();
    assert_eq!(pattern_names(&status), set_of(&[PATTERN, "fast-refusal"]), "{status:#}");
    assert_eq!(status["patterns"].as_array().map(Vec::len), Some(2), "{status:#}");
}

// behavior-alpha-14-names: Each entry of `patterns` in `azimuth status --json` has `name`, `folder`, `requirement`, `review` and `uses`
#[test]
fn each_entry_of_patterns_has_name_folder_requirement_realization_and_uses() {
    let repo = with_an_unused_pattern();
    let status = repo.status_json();
    for entry in &patterns_of(&status) {
        for field in ["name", "folder", "requirement", "review", "uses"] {
            assert!(has(entry, field), "no `{field}`: {entry:#}");
        }
    }
    let entry = pattern_in(&status, PATTERN);
    assert_eq!(entry["requirement"], PATTERN_REQUIREMENT, "{entry:#}");
    assert!(entry["folder"].as_str().is_some_and(|folder| folder.ends_with("limits/rate-limiting")), "{entry:#}");
    assert_eq!(entry["review"]["state"], "not reviewed", "{entry:#}");
}

// behavior-patterns: `uses` of a pattern in `azimuth status --json` holds the Requirement ids of its uses
#[test]
fn uses_of_a_pattern_holds_the_requirement_ids_of_its_uses() {
    let repo = uses();
    let entry = pattern_in(&repo.status_json(), PATTERN);
    assert_eq!(ids_of(&entry["uses"]), set_of(&[CREATION, BALANCE]), "{entry:#}");
}

// behavior-alpha-14-names: `uses` of a pattern that no capability uses is an empty list
#[test]
fn uses_of_a_pattern_that_no_module_uses_is_an_empty_list() {
    let repo = with_an_unused_pattern();
    let entry = pattern_in(&repo.status_json(), "fast-refusal");
    assert_eq!(entry["uses"], json!([]), "{entry:#}");
}

// behavior-patterns: A Requirement entry of a use in `azimuth status --json` has `pattern`, the name of its pattern
#[test]
fn a_requirement_entry_of_a_use_in_status_json_has_pattern_the_name_of_its_pattern() {
    let repo = uses();
    let status = repo.status_json();
    for use_id in [CREATION, BALANCE] {
        assert_eq!(req(&status, use_id)["pattern"], PATTERN, "{status:#}");
    }
}

// behavior-patterns: `azimuth requirement show --json` for a use has `pattern`
#[test]
fn requirement_show_json_for_a_use_has_pattern() {
    let repo = uses();
    assert_eq!(show_json(&repo, CREATION)["pattern"], PATTERN);
}

// behavior-patterns: `azimuth requirement show --json` for a use has `fills`, each with `term` and `value`
#[test]
fn requirement_show_json_for_a_use_has_fills_each_with_term_and_value() {
    let repo = uses();
    let document = show_json(&repo, BALANCE);
    let fills = array_field(&document, "fills");
    assert_eq!(fills.len(), 3, "{document:#}");
    for fill in &fills {
        assert!(has(fill, "term") && has(fill, "value"), "{fill:#}");
    }
    assert!(fills.contains(&json!({ "term": "limit", "value": "600 balance reads" })), "{document:#}");
}

// behavior-patterns: `azimuth requirement show --json` for a use has `text`, the assembled Requirement as the text output prints it
#[test]
fn requirement_show_json_for_a_use_has_text_the_assembled_requirement_as_the_text_output_prints_it() {
    let repo = uses();
    let document = show_json(&repo, CREATION);
    let text = text_field(&document, "text");
    assert!(text.contains(ASSEMBLED_STATEMENT), "{document:#}");
    let printed = show_text(&repo, CREATION);
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        assert!(printed.contains(line.trim()), "the text output does not print {line:?}:\n{printed}");
    }
}

// behavior-patterns: `azimuth requirement show --json` given the id of a pattern's Requirement has the fields of its entry in `patterns`
#[test]
fn requirement_show_json_for_a_patterns_requirement_has_the_fields_of_its_entry_in_patterns() {
    let repo = uses();
    let entry = pattern_in(&repo.status_json(), PATTERN);
    let document = show_json(&repo, PATTERN_REQUIREMENT);
    for field in ["name", "folder", "requirement", "review", "uses"] {
        assert_eq!(document[field], entry[field], "`{field}`: {document:#}");
    }
}

// behavior-patterns: `azimuth requirement show --json` given the id of a pattern's Requirement has `text` with its terms marked and no fillings
#[test]
fn requirement_show_json_for_a_patterns_requirement_has_text_with_its_terms_marked_and_no_fillings() {
    let repo = uses();
    let document = show_json(&repo, PATTERN_REQUIREMENT);
    let text = text_field(&document, "text");
    for marked in ["*caller*", "*limit*", "*window*"] {
        assert!(text.contains(marked), "{marked}: {document:#}");
    }
    for filling in ["a partner, known by its API key", "100 payout creations", "600 balance reads"] {
        assert!(!text.contains(filling), "{filling}: {document:#}");
    }
}

// behavior-patterns: `azimuth check show --json` has `pattern`, the name of the pattern whose claim the Check takes
#[test]
fn check_show_json_has_pattern_the_name_of_the_pattern_whose_claim_the_check_takes() {
    let repo = uses();
    for check in [CREATE_AT, CREATE_OVER, READ_AT] {
        assert_eq!(repo.check_show(check)["pattern"], PATTERN, "{check}");
    }
}

// behavior-patterns: `azimuth check show --json` has no `pattern` for a Check with prose
#[test]
fn check_show_json_has_no_pattern_for_a_check_with_prose() {
    let repo = uses();
    for check in [CREATE_REPLAY, READ_OVER] {
        let document = repo.check_show(check);
        assert!(document.get("pattern").is_none(), "{document:#}");
    }
    assert!(repo.check_show(CREATE_AT).get("pattern").is_some());
}

// behavior-patterns: `claim` in `azimuth check show --json` holds the claim with the use's fillings
#[test]
fn claim_in_check_show_json_holds_the_claim_with_the_uses_fillings() {
    let repo = uses();
    assert_eq!(repo.check_show(CREATE_AT)["claim"], CREATE_AT_CLAIM);
    assert!(repo.check_show(READ_AT)["claim"].as_str().unwrap_or_default().contains("limit (600 balance reads)"));
}

// behavior-patterns: `azimuth change diff --json` has `patterns` with `added`, `changed` and `removed` as lists of pattern names
#[test]
fn change_diff_json_has_patterns_with_added_changed_and_removed_as_lists_of_pattern_names() {
    let repo = with_an_unused_pattern();
    repo.commit_all("a pattern that no module uses");
    on_branch(&repo);
    spec_scenario_edit(&repo);
    repo.remove("azimuth/patterns/refusal/fast-refusal/intent.md");
    repo.write(
        "azimuth/patterns/queueing/bulkhead/intent.md",
        "Term: share. the part of a dependency that one kind of request may hold\n\n### Requirement: a-stuck-dependency-slows-nothing-else\nA stuck dependency never takes more than its *share*.\nReason: one dependency must not stop the others.\n\n#### Scenario: stuck-dependency-leaves-the-rest-running\nA dependency stops answering while it holds its *share*. The other requests are served.\n",
    );
    let document = diff_json(&repo);
    assert_eq!(strings_of(&document["patterns"]["added"]), vec!["bulkhead".to_string()], "{document:#}");
    assert_eq!(strings_of(&document["patterns"]["changed"]), vec![PATTERN.to_string()], "{document:#}");
    assert_eq!(strings_of(&document["patterns"]["removed"]), vec!["fast-refusal".to_string()], "{document:#}");
    let quiet = uses();
    on_branch(&quiet);
    let document = diff_json(&quiet);
    for which in ["added", "changed", "removed"] {
        assert_eq!(document["patterns"][which], json!([]), "{document:#}");
    }
}

// behavior-patterns: `azimuth change diff --json` has `uses_reached`, the Requirement ids of the uses that a changed pattern reaches
#[test]
fn change_diff_json_has_uses_reached_the_requirement_ids_of_the_uses_a_changed_pattern_reaches() {
    let repo = uses();
    on_branch(&repo);
    assert_eq!(diff_json(&repo)["uses_reached"], json!([]));
    spec_scenario_edit(&repo);
    assert_eq!(ids_of(&diff_json(&repo)["uses_reached"]), set_of(&[CREATION, BALANCE]));
}

// behavior-patterns: `azimuth change diff --json` has `checks_with_own_claim`, the Checks with prose of their own under a changed claim
#[test]
fn change_diff_json_has_checks_with_own_claim_the_checks_with_prose_of_their_own_under_a_changed_claim() {
    let repo = uses();
    on_branch(&repo);
    assert_eq!(diff_json(&repo)["checks_with_own_claim"], json!([]));
    over_limit_claim_edit(&repo);
    assert_eq!(ids_of(&diff_json(&repo)["checks_with_own_claim"]), set_of(&[READ_OVER]));
}

// behavior-alpha-14-names: A `requirement-2` document holds one `review`
#[test]
fn a_patterns_requirement_and_a_use_each_have_one_review() {
    let repo = uses();
    for id in [PATTERN_REQUIREMENT, CREATION] {
        let document = show_json(&repo, id);
        assert_eq!(document["review"], json!({ "state": "not reviewed" }), "{document:#}");
        assert!(document.get("verification").is_none() && document.get("realization").is_none(), "{document:#}");
        let text = show_text(&repo, id);
        assert_eq!(text.matches("not reviewed").count(), 1, "one review:\n{text}");
        assert!(!text.contains("verification:") && !text.contains("realization:"), "{text}");
    }
    declare_pattern_realization(&repo);
    let text = status_text(&repo);
    let line = line_with(&text, PATTERN);
    assert!(line.contains("this version records no reviews"), "{text}");
    assert!(!line.contains("verification") && !line.contains("realization"), "{line}");
}
