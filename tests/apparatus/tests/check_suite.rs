//! The behaviors of docs/increments/check-names-its-suite.md: a Check names its suite with
//! `Suite:`, and a suite may carry `about`. The examples are the invented payouts product: a Check
//! `instant-payout-over-the-limit-is-refused` in the suite `api-tests`, and a second suite
//! `api-image`.

use azimuth_tests::*;
use serde_json::{json, Value};

const CHECK: &str = "instant-payout-over-the-limit-is-refused";
const IMAGE_CHECK: &str = "api-image-starts";
const SPEC_FILE: &str = "azimuth/capabilities/payouts/intent.md";
const VERIFICATION_FILE: &str = "azimuth/capabilities/payouts/verification.md";
const LIMIT_MARKER_FILE: &str = "suites/api-tests/limit.test";
const IMAGE_MARKER_FILE: &str = "suites/api-image/image.test";
const OTHER_SUITE_MARKER_FILE: &str = "suites/api-image/limit.test";
const CLAIM: &str = "Through the API, an instant payout above the account's limit answers 422 and moves no money.";
const ABOUT: &str = "The API from its build, on a real Postgres. The bank never runs; a stand-in answers in its place.";

const SPEC: &str = "### Requirement: payout-limits-hold
The limit of an account holds for every payout.
Reason: a partner contract caps the money that leaves.

#### Scenario: instant-payout-over-the-limit-is-refused
An instant payout above the limit of its account is refused and moves no money.

### Requirement: payout-service-is-deployed
The payout service runs from its image.
Reason: what is built is what runs.

#### Scenario: api-image-starts
The built image of the payout service answers on its health route.
";

fn verification_with(declaration: &str) -> String {
    format!(
        "### Requirement: payout-limits-hold
#### Scenario: {CHECK}
{declaration}
### Requirement: payout-service-is-deployed
#### Scenario: {IMAGE_CHECK}
- Check: {IMAGE_CHECK}
  Suite: api-image
  The built image answers on its health route.
"
    )
}

fn declaration(suite_lines: &str) -> String {
    format!("- Check: {CHECK}\n{suite_lines}")
}

fn marker(check: &str) -> String {
    format!("# Check: {check}\noutcome: passed\n")
}

/// The sample with the payouts module of two Checks, one in each of two new suites. Committed.
fn payouts() -> Repo {
    let repo = Repo::sample();
    repo.add_text_suite("api-tests", "");
    repo.add_text_suite("api-image", "");
    repo.write(SPEC_FILE, SPEC);
    repo.write(VERIFICATION_FILE, &verification_with(&declaration(&format!("  Suite: api-tests\n  {CLAIM}\n"))));
    repo.write(LIMIT_MARKER_FILE, &marker(CHECK));
    repo.write(IMAGE_MARKER_FILE, &marker(IMAGE_CHECK));
    repo.commit_all("the payouts module");
    repo
}

fn payouts_declaring(suite_lines: &str) -> Repo {
    let repo = payouts();
    repo.write(VERIFICATION_FILE, &verification_with(&declaration(suite_lines)));
    repo
}

fn without_suite_line() -> Repo {
    payouts_declaring(&format!("  {CLAIM}\n"))
}

fn status_state(status: &Value, check: &str) -> String {
    status_checks(status)[check]["state"].as_str().unwrap_or_default().to_string()
}

fn on_branch(repo: &Repo) {
    repo.git(&["checkout", "--quiet", "-b", "change"]);
}

fn finding_texts(findings: &[Value]) -> Vec<String> {
    findings
        .iter()
        .map(|finding| format!("{} {}", finding["kind"].as_str().unwrap_or_default(), finding["message"].as_str().unwrap_or_default()))
        .collect()
}

fn marked_elsewhere(findings: &[Value]) -> Vec<String> {
    finding_texts(findings)
        .into_iter()
        .filter(|text| text.contains("api-image") && text.contains("api-tests"))
        .collect()
}

fn no_marked_test(findings: &[Value]) -> Vec<String> {
    finding_texts(findings).into_iter().filter(|text| text.contains("no marked test")).collect()
}

fn line_of_check_in_text(text: &str, id: &str) -> String {
    text.lines()
        .find(|line| line.contains(id) && !line.trim_start().starts_with("Scenario"))
        .map(str::to_string)
        .unwrap_or_else(|| panic!("no line of {id}:\n{text}"))
}

/// Writes a declaration line after the given text and returns the one `error-1` entry that names
/// the line.
fn misplaced(repo: &Repo, file: &str, after: &str, line: &str) -> Value {
    let text = repo.read(file);
    let end = text.find(after).unwrap_or_else(|| panic!("{file} does not contain {after:?}")) + after.len();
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

// `Suite:` in `verification.md`

// behavior-check-names-its-suite: A Check's `Suite:` line is read and names the suite that holds its tests
#[test]
fn the_suite_line_names_the_suite_of_the_check() {
    let repo = payouts();
    assert_eq!(repo.check_show(CHECK)["suite"], "api-tests");

    let other = payouts_declaring(&format!("  Suite: api-image\n  {CLAIM}\n"));
    assert_eq!(other.check_show(CHECK)["suite"], "api-image", "the marker is in api-tests and the line names api-image");
}

// behavior-check-names-its-suite: `Suite:` stands on its own line under the Check, in the form `Suite: <name>`
#[test]
fn the_suite_stands_on_its_own_line() {
    let own_line = payouts_declaring(&format!("  {CLAIM}\n  Suite: api-tests\n"));
    own_line.lint_findings(0);
    assert_eq!(own_line.check_show(CHECK)["suite"], "api-tests");

    let inside_the_claim = payouts_declaring(&format!("  {CLAIM} Suite: api-tests\n"));
    inside_the_claim.expect_reading_error(Some(VERIFICATION_FILE), None);
}

// behavior-check-names-its-suite: The declaration of a Check is read as its id, its claim, `Suite:`, and `Reuse:` when present
#[test]
fn a_check_is_read_as_id_claim_suite_and_reuse() {
    let repo = payouts_declaring(&format!(
        "  Suite: api-tests\n  {CLAIM}\n  Reuse: never, the limit of an account is read when the payout is made\n"
    ));
    let document = repo.check_show(CHECK);
    assert_eq!(document["id"], CHECK);
    assert_eq!(document["suite"], "api-tests");
    assert_eq!(document["reuse"]["value"], "never", "{document:#}");
    let claim = document["claim"].as_str().unwrap_or_default();
    assert!(claim.contains("answers 422 and moves no money"), "{document:#}");
    assert!(!claim.contains("Suite:") && !claim.contains("Reuse:"), "a declaration line is part of the claim: {document:#}");

    let plain = payouts().check_show(CHECK);
    assert!(plain.get("reuse").is_none(), "{plain:#}");
}

// behavior-alpha-14-names: `Suite:` is one of the declaration words that read the same wherever they stand under the Check, before or after the claim or `Reuse:`
#[test]
fn the_suite_reads_the_same_wherever_it_stands() {
    // The marker stays in api-tests, so only the line can make the suite api-image.
    let reuse = "  Reuse: never, the limit of an account is read when the payout is made\n";
    for suite_lines in [
        format!("  Suite: api-image\n  {CLAIM}\n"),
        format!("  {CLAIM}\n  Suite: api-image\n"),
        "  Through the API, an instant payout above the account's limit\n  Suite: api-image\n  answers 422 and moves no money.\n".to_string(),
        format!("  {CLAIM}\n{reuse}  Suite: api-image\n"),
        format!("  Suite: api-image\n{reuse}  {CLAIM}\n"),
        format!("{reuse}  Suite: api-image\n  {CLAIM}\n"),
    ] {
        let repo = payouts_declaring(&suite_lines);
        assert_eq!(repo.check_show(CHECK)["suite"], "api-image", "{suite_lines}");
    }
}

/// The workspace in which the CLI check is declared with `Suite: cli-checks`, and the model
/// checkout holds a stray marker of it in its own suite `api-checks`.
fn a_cli_check_with_a_stray_marker_in_the_model() -> Workspace {
    let workspace = Workspace::new();
    workspace.model.write("suites/api-checks/stray.test", &text_test(CLI_SHOWS_A_PAYOUT));
    workspace
}

// behavior-check-names-its-suite: A Check whose suite lives in a repository that is not read here is placed by its `Suite:`, with no checkout of that repository
#[test]
fn a_check_of_an_unread_repository_is_placed_by_its_suite_line() {
    let workspace = Workspace::new();
    assert!(!workspace.model.path(CHECKOUTS_FILE).exists());
    workspace.model.lint_findings(0);
    let document = workspace.model.check_show(CLI_SHOWS_A_PAYOUT);
    assert_eq!(document["suite"], "cli-checks", "{document:#}");
    let output = workspace.model.azimuth(&["status"]);
    output.expect_status(0);
    assert!(line_of_check_in_text(&output.text(), CLI_SHOWS_A_PAYOUT).contains("not read here"), "{}", output.text());
}

// behavior-check-names-its-suite: The Check's suite gives its area, and the area its repository
#[test]
fn the_suite_of_a_check_gives_its_repository() {
    let workspace = a_cli_check_with_a_stray_marker_in_the_model();
    workspace.model_names_cli();
    workspace.model.run_json(&[], 0);
    assert_eq!(
        workspace.model.requested_checks(),
        set_of(&[API_LISTS_PAYOUTS]),
        "a marker in a suite of the model repository made the model plan a Check of another suite"
    );
}

// behavior-check-names-its-suite: A Check whose suite is in another repository's area is listed as living there
#[test]
fn a_check_whose_suite_is_in_another_repository_is_listed_as_living_there() {
    let workspace = a_cli_check_with_a_stray_marker_in_the_model();
    workspace.model_names_cli();
    let output = workspace.model.azimuth(&["run"]);
    output.expect_status(0);
    let line = line_of_check_in_text(&output.text(), CLI_SHOWS_A_PAYOUT);
    assert!(line.contains(CODE_REPOSITORY), "{line}");
    let document = workspace.model.run_json(&[], 0);
    if let Some(entry) = checks_by_id(&document).get(CLI_SHOWS_A_PAYOUT) {
        assert!(!["owed", "kept", "passed", "failed"].contains(&entry["state"].as_str().unwrap_or_default()), "{entry:#}");
    }
}

// behavior-check-names-its-suite: Status prints "not read here" beside a Check whose suite is in a repository with no entry
#[test]
fn status_prints_not_read_here_beside_a_check_of_a_repository_with_no_entry() {
    let workspace = a_cli_check_with_a_stray_marker_in_the_model();
    let output = workspace.model.azimuth(&["status"]);
    output.expect_status(0);
    let line = line_of_check_in_text(&output.text(), CLI_SHOWS_A_PAYOUT);
    assert!(line.contains("not read here"), "{line}");
    let own = line_of_check_in_text(&output.text(), API_LISTS_PAYOUTS);
    assert!(!own.contains("not read here"), "{own}");
}

// Reading errors

fn suite_error_file(repo: &Repo) -> Value {
    repo.expect_reading_error(Some(VERIFICATION_FILE), None)
}

// behavior-check-names-its-suite: A Check with no `Suite:` line is a reading error
#[test]
fn a_check_with_no_suite_line_is_a_reading_error() {
    let repo = without_suite_line();
    let document = suite_error_file(&repo);
    let message = document["errors"][0]["message"].as_str().unwrap_or_default();
    assert!(message.contains("Suite"), "{document:#}");
    assert!(message.contains(CHECK) || document["errors"][0]["line"].as_u64() == Some(repo.line_of(VERIFICATION_FILE, &format!("- Check: {CHECK}"))), "{document:#}");
}

// behavior-check-names-its-suite: A Check with two `Suite:` lines is a reading error
#[test]
fn a_check_with_two_suite_lines_is_a_reading_error() {
    let same = payouts_declaring(&format!("  Suite: api-tests\n  {CLAIM}\n  Suite: api-tests\n"));
    suite_error_file(&same);
    let different = payouts_declaring(&format!("  Suite: api-tests\n  {CLAIM}\n  Suite: api-image\n"));
    let document = suite_error_file(&different);
    assert!(document["errors"][0]["message"].as_str().unwrap_or_default().contains("Suite"), "{document:#}");
}

// behavior-check-names-its-suite: A `Suite:` that names no suite of the project file is a reading error
#[test]
fn a_suite_line_that_names_no_suite_is_a_reading_error() {
    let repo = payouts_declaring(&format!("  Suite: api-nothing\n  {CLAIM}\n"));
    let document = suite_error_file(&repo);
    let named: Vec<&Value> = document["errors"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|error| error["message"].as_str().unwrap_or_default().contains("api-nothing"))
        .collect();
    assert_eq!(named.len(), 1, "{document:#}");
}

// behavior-alpha-14-names: A `Suite:` under a Requirement in `intent.md` is a reading error
#[test]
fn a_suite_line_under_a_requirement_in_the_specification_is_a_reading_error() {
    let repo = payouts();
    misplaced(&repo, RETURNS_SPEC, "### Requirement: late-return-owes-a-fine\n", "Suite: desk-checks");
}

// behavior-alpha-14-names: A `Suite:` under a Scenario in `intent.md` is a reading error
#[test]
fn a_suite_line_under_a_scenario_in_the_specification_is_a_reading_error() {
    let repo = payouts();
    misplaced(&repo, RETURNS_SPEC, "The desk records a fine of three days.\n", "Suite: desk-checks");
}

// behavior-check-names-its-suite: A `Suite:` under a Scenario heading in `verification.md`, outside any Check, is a reading error
#[test]
fn a_suite_line_under_a_scenario_heading_in_verification_md_is_a_reading_error() {
    let repo = payouts();
    misplaced(&repo, RETURNS_VERIFICATION, "#### Scenario: on-time-return-is-free\n", "Suite: desk-checks");
}

// behavior-check-names-its-suite: The message for a misplaced `Suite:` names the file and the place where the line belongs
#[test]
fn a_misplaced_suite_line_names_where_it_belongs() {
    for (file, after) in [
        (RETURNS_SPEC, "### Requirement: late-return-owes-a-fine\n"),
        (RETURNS_SPEC, "The desk records a fine of three days.\n"),
        (RETURNS_VERIFICATION, "#### Scenario: on-time-return-is-free\n"),
    ] {
        let repo = payouts();
        let error = misplaced(&repo, file, after, "Suite: desk-checks");
        let message = error["message"].as_str().unwrap_or_default();
        assert!(message.contains("verification.md"), "{file}: the message does not name the file: {message}");
        assert!(message.contains("Check"), "{file}: the message does not name the place: {message}");
    }
}

// behavior-check-names-its-suite: When a Check with no `Suite:` has markers in exactly one suite, the message names that suite
#[test]
fn the_message_for_a_missing_suite_line_names_the_one_suite_with_markers() {
    let repo = without_suite_line();
    let messages = repo.reading_error_messages();
    assert!(messages.contains("api-tests"), "{messages}");
}

// behavior-check-names-its-suite: For a Check with no `Suite:` whose markers are in no suite, the message says the Check has no marked test
#[test]
fn the_message_for_a_missing_suite_line_says_when_no_test_is_marked() {
    let repo = without_suite_line();
    repo.remove(LIMIT_MARKER_FILE);
    let messages = repo.reading_error_messages();
    assert!(messages.contains("no marked test"), "{messages}");
}

// behavior-check-names-its-suite: For a Check with no `Suite:` whose markers are in several suites, the message names each of them
#[test]
fn the_message_for_a_missing_suite_line_names_each_suite_with_markers() {
    let repo = without_suite_line();
    repo.write(OTHER_SUITE_MARKER_FILE, &marker(CHECK));
    let messages = repo.reading_error_messages();
    assert!(messages.contains("api-tests") && messages.contains("api-image"), "{messages}");
}

const COMMANDS_THAT_READ: [&[&str]; 8] = [
    &["run", "--json"],
    &["run", "--lane", "commit", "--json"],
    &["check", "run", CHECK, "--json"],
    &["status", "--json"],
    &["requirement", "show", "payout-limits-hold", "--json"],
    &["check", "show", CHECK, "--json"],
    &["change", "diff", "--json"],
    &["lint", "--json"],
];

// behavior-check-names-its-suite: A reading error about `Suite:` has the same words in every command
#[test]
fn a_suite_reading_error_has_the_same_words_in_every_command() {
    let repo = without_suite_line();
    let expected = suite_error_file(&repo)["errors"].clone();
    for args in COMMANDS_THAT_READ {
        let output = repo.azimuth(args);
        output.expect_status(2);
        assert_eq!(output.json()["errors"], expected, "{args:?}");
        let plain: Vec<_> = args.iter().copied().filter(|arg| *arg != "--json").collect();
        let output = repo.azimuth(&plain);
        output.expect_status(2);
        for error in expected.as_array().unwrap() {
            let message = error["message"].as_str().unwrap();
            assert!(output.text().contains(message), "{plain:?} omits {message:?}: {}", output.text());
        }
    }
}

// behavior-check-names-its-suite: On such a reading error, `azimuth run`, `azimuth check run` and the reading commands do nothing else
#[test]
fn a_suite_reading_error_stops_commands_before_any_other_work() {
    let repo = without_suite_line();
    repo.need_facility("present");
    let before = repo.snapshot();
    for args in COMMANDS_THAT_READ {
        let output = repo.azimuth(args);
        assert_ne!(output.status, 0, "{args:?} succeeded");
        let document = output.json();
        assert_eq!(document["format"], "error-1", "{args:?}: {document:#}");
        for field in ["requirements", "checks", "suites", "class", "findings"] {
            assert!(document.get(field).is_none(), "{args:?} answered despite the error: {document:#}");
        }
        assert_eq!(repo.snapshot(), before, "{args:?} changed the worktree");
        assert!(repo.adapter_starts().is_empty(), "{args:?} started an adapter");
        assert!(repo.probe_starts().is_empty(), "{args:?} proved a facility");
        assert!(repo.store_files().is_empty(), "{args:?} wrote the store");
        assert!(repo.outbox_files().is_empty(), "{args:?} wrote the outbox");
    }
}

// behavior-check-names-its-suite: On such a reading error, commands end with status 2
#[test]
fn a_suite_reading_error_ends_commands_with_status_two() {
    for repo in [
        without_suite_line(),
        payouts_declaring(&format!("  Suite: api-nothing\n  {CLAIM}\n")),
        payouts_declaring(&format!("  Suite: api-tests\n  Suite: api-image\n  {CLAIM}\n")),
    ] {
        for args in COMMANDS_THAT_READ {
            repo.azimuth(args).expect_status(2);
        }
    }
}

// Lint

/// The payouts module whose Check, declared in `api-tests`, is marked only in `api-image`.
fn marked_only_in_the_other_suite() -> Repo {
    let repo = payouts();
    repo.remove(LIMIT_MARKER_FILE);
    repo.write(OTHER_SUITE_MARKER_FILE, &marker(CHECK));
    repo
}

/// The payouts module whose Check is marked in its own suite and in `api-image`.
fn marked_in_both_suites() -> Repo {
    let repo = payouts();
    repo.write(OTHER_SUITE_MARKER_FILE, &marker(CHECK));
    repo
}

// behavior-check-names-its-suite: Lint reports a marker of a Check in a suite other than the one its `Suite:` names
#[test]
fn lint_reports_a_marker_in_another_suite() {
    let repo = marked_only_in_the_other_suite();
    let findings = repo.lint_findings(1);
    let found = marked_elsewhere(&findings);
    assert_eq!(found.len(), 1, "{findings:#?}");
    assert!(found[0].contains(CHECK), "{found:?}");
}

// behavior-check-names-its-suite: The message of that finding names both suites
#[test]
fn the_message_of_a_marker_in_another_suite_names_both_suites() {
    let repo = marked_in_both_suites();
    let findings = repo.lint_findings(1);
    let messages: Vec<&str> = findings.iter().filter_map(|finding| finding["message"].as_str()).collect();
    assert!(
        messages.iter().any(|message| message.contains("api-tests") && message.contains("api-image") && message.contains(CHECK)),
        "{findings:#?}"
    );
}

// behavior-check-names-its-suite: A Check marked in its own suite and in a second suite gets that finding for the second
#[test]
fn a_check_marked_in_its_own_suite_and_a_second_gets_one_finding_for_the_second() {
    let repo = marked_in_both_suites();
    let findings = repo.lint_findings(1);
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert_eq!(marked_elsewhere(&findings).len(), 1, "{findings:#?}");
    assert!(no_marked_test(&findings).is_empty(), "the Check has a marked test in its own suite: {findings:#?}");
    let line = repo.line_of(OTHER_SUITE_MARKER_FILE, &format!("# Check: {CHECK}"));
    assert_eq!(findings_at(&findings, OTHER_SUITE_MARKER_FILE, Some(line)).len(), 1, "the finding stands at the marker of the second suite: {findings:#?}");
}

// behavior-check-names-its-suite: A marker of a Check in the suite its `Suite:` names is not a finding
#[test]
fn a_marker_in_the_suite_the_check_names_is_not_a_finding() {
    let repo = payouts();
    assert!(repo.lint_findings(0).is_empty());
    let moved = payouts_declaring(&format!("  Suite: api-image\n  {CLAIM}\n"));
    moved.remove(LIMIT_MARKER_FILE);
    moved.write(OTHER_SUITE_MARKER_FILE, &marker(CHECK));
    assert!(moved.lint_findings(0).is_empty());
}

// behavior-check-names-its-suite: A Check whose markers all stand in another suite is also reported by lint as having no marked test
#[test]
fn a_check_marked_only_in_another_suite_has_no_marked_test() {
    let repo = marked_only_in_the_other_suite();
    let findings = repo.lint_findings(1);
    let found = no_marked_test(&findings);
    assert_eq!(found.len(), 1, "{findings:#?}");
    assert!(found[0].contains(CHECK), "{found:?}");
    let line = repo.line_of(VERIFICATION_FILE, &format!("- Check: {CHECK}"));
    assert_eq!(findings_at(&findings, VERIFICATION_FILE, Some(line)).len(), 1, "{findings:#?}");
    assert_eq!(findings.len(), 2, "{findings:#?}");
}

// behavior-check-names-its-suite: A line that nearly spells `Suite:` is a lint finding
#[test]
fn lint_reports_a_near_miss_of_suite() {
    for near in ["Suit: api-tests", "Suyte: api-tests", "Sute: api-tests"] {
        let repo = payouts();
        let line = format!("  {near}");
        repo.replace(VERIFICATION_FILE, &format!("  {CLAIM}\n"), &format!("  {CLAIM}\n{line}\n"));
        let number = repo.line_of(VERIFICATION_FILE, &line);
        let findings = repo.lint_findings(1);
        assert_eq!(findings_at(&findings, VERIFICATION_FILE, Some(number)).len(), 1, "{near:?} gave no finding: {findings:#?}");
        assert_eq!(findings.len(), 1, "{near:?}: {findings:#?}");
    }
}

// behavior-check-names-its-suite: A Check with no marked test is a lint finding
#[test]
fn lint_reports_a_check_with_no_marked_test() {
    let repo = payouts();
    repo.remove(LIMIT_MARKER_FILE);
    let findings = repo.lint_findings(1);
    let line = repo.line_of(VERIFICATION_FILE, &format!("- Check: {CHECK}"));
    let found = findings_at(&findings, VERIFICATION_FILE, Some(line));
    assert_eq!(found.len(), 1, "{findings:#?}");
    assert!(found[0]["message"].as_str().unwrap_or_default().contains(CHECK), "{findings:#?}");
    assert_eq!(findings.len(), 1, "{findings:#?}");
}

// behavior-check-names-its-suite: A finding of this kind fails lint
#[test]
fn a_finding_of_a_suite_check_fails_lint() {
    for repo in [marked_only_in_the_other_suite(), marked_in_both_suites()] {
        repo.azimuth(&["lint"]).expect_status(1);
    }
    let missing_marker = payouts();
    missing_marker.remove(LIMIT_MARKER_FILE);
    missing_marker.azimuth(&["lint"]).expect_status(1);
}

// behavior-check-names-its-suite: A finding of this kind does not stop the reading commands
#[test]
fn a_finding_of_a_suite_check_does_not_stop_the_reading_commands() {
    let repo = marked_only_in_the_other_suite();
    on_branch(&repo);
    repo.lint_findings(1);
    let status = repo.status_json();
    assert_eq!(status_state(&status, CHECK), "owed", "the affected Check is shown with the state it has: {status:#}");
    assert_eq!(status_state(&status, IMAGE_CHECK), "owed", "{status:#}");
    assert_eq!(repo.check_show(CHECK)["state"], "owed");
    let requirement = repo.azimuth(&["requirement", "show", "payout-limits-hold", "--json"]);
    requirement.expect_status(0);
    assert_eq!(requirement.json()["format"], "requirement-2");
    let diff = repo.azimuth(&["change", "diff", "--json"]);
    diff.expect_status(0);
    assert_eq!(diff.json()["format"], "change-2");
    repo.azimuth(&["status"]).expect_status(0);
}

// Status and the commit lane

// behavior-check-names-its-suite: A Check with no marked test in its suite is owed
#[test]
fn a_check_with_no_marked_test_in_its_suite_is_owed() {
    let repo = payouts();
    repo.remove(LIMIT_MARKER_FILE);
    let status = repo.status_json();
    assert_eq!(status_state(&status, CHECK), "owed", "{status:#}");
    assert_eq!(status_state(&status, IMAGE_CHECK), "owed", "never run, not yet a pass: {status:#}");
}

// behavior-check-names-its-suite: Status names the suite of such a Check
#[test]
fn status_names_the_suite_of_a_check_with_no_marked_test() {
    let repo = payouts();
    repo.remove(LIMIT_MARKER_FILE);
    let output = repo.azimuth(&["status"]);
    output.expect_status(0);
    let line = line_of_check_in_text(&output.text(), CHECK);
    assert!(line.contains("api-tests"), "{line}");
}

// behavior-check-names-its-suite: A Check marked only in another suite is owed, and status names its own suite
#[test]
fn a_check_marked_only_in_another_suite_is_owed_and_status_names_its_own_suite() {
    let repo = marked_only_in_the_other_suite();
    let status = repo.status_json();
    assert_eq!(status_state(&status, CHECK), "owed", "{status:#}");
    let output = repo.azimuth(&["status"]);
    output.expect_status(0);
    let line = line_of_check_in_text(&output.text(), CHECK);
    assert!(line.contains("api-tests"), "{line}");
}

// behavior-check-names-its-suite: The commit lane owes a Check with no marked test, with the reason `no result`
#[test]
fn the_commit_lane_owes_a_check_with_no_marked_test_with_no_result() {
    let repo = payouts();
    repo.remove(LIMIT_MARKER_FILE);
    let document = repo.run_json(&["--lane", "commit"], 1);
    assert_eq!(state_of(&document, CHECK), "owed", "{document:#}");
    assert_eq!(reason_of(&document, CHECK), "no result", "{document:#}");
}

// The project file: `about`

fn payouts_where_api_tests_says(about: &str) -> Repo {
    let repo = payouts();
    repo.replace(PROJECT_FILE, "name = \"api-tests\"\n", &format!("name = \"api-tests\"\nabout = \"{about}\"\n"));
    repo
}

// behavior-check-names-its-suite: `about` is an optional key of a `[[suite]]`
#[test]
fn about_is_an_optional_key_of_a_suite() {
    let repo = payouts_where_api_tests_says(ABOUT);
    assert!(repo.lint_findings(0).is_empty());
    repo.status_json();
    assert_eq!(repo.check_show(CHECK)["suite"], "api-tests");
}

// behavior-check-names-its-suite: A suite with no `about` is read as it was before
#[test]
fn a_suite_with_no_about_is_read_as_before() {
    let repo = Repo::sample();
    assert!(!repo.read(PROJECT_FILE).contains("about"));
    assert!(repo.lint_findings(0).is_empty());
    let document = repo.status_json();
    for check in ALL_CHECKS {
        assert_eq!(status_state(&document, check), "owed", "{document:#}");
    }
    assert_eq!(repo.check_show(SIXTH_LOAN)["suite"], "desk-checks");
    let run = repo.run_json(&[], 0);
    assert_eq!(state_of(&run, SIXTH_LOAN), "passed", "{run:#}");
}

// behavior-check-names-its-suite: `about` is prose on what holds for every test of the suite
#[test]
fn about_is_prose_that_is_kept_as_written() {
    let repo = payouts_where_api_tests_says(ABOUT);
    let text = repo.azimuth(&["check", "show", CHECK]).text();
    assert!(text.contains(ABOUT), "{text}");

    let russian = "API из своей сборки, на настоящем Postgres. Банк не запускается; вместо него отвечает заглушка.";
    let repo = payouts_where_api_tests_says(russian);
    let text = repo.azimuth(&["check", "show", CHECK]).text();
    assert!(text.contains(russian), "{text}");
}

// behavior-check-names-its-suite: `azimuth check show` prints `about` above the claim of each Check of the suite
#[test]
fn check_show_prints_about_above_the_claim() {
    const SECOND: &str = "instant-payout-at-the-limit-is-paid";
    const SECOND_CLAIM: &str = "Through the API, an instant payout of exactly the limit is paid.";
    let repo = payouts_where_api_tests_says(ABOUT);
    repo.replace(
        SPEC_FILE,
        "is refused and moves no money.\n",
        &format!("is refused and moves no money.\n\n#### Scenario: {SECOND}\nAn instant payout of exactly the limit is paid.\n"),
    );
    repo.replace(
        VERIFICATION_FILE,
        &format!("  {CLAIM}\n"),
        &format!("  {CLAIM}\n\n#### Scenario: {SECOND}\n- Check: {SECOND}\n  Suite: api-tests\n  {SECOND_CLAIM}\n"),
    );
    repo.write("suites/api-tests/at-the-limit.test", &marker(SECOND));
    for (check, claim) in [(CHECK, CLAIM), (SECOND, SECOND_CLAIM)] {
        let text = repo.azimuth(&["check", "show", check]).text();
        let about_at = text.find(ABOUT).unwrap_or_else(|| panic!("no about:\n{text}"));
        let claim_at = text.find(claim).unwrap_or_else(|| panic!("no claim:\n{text}"));
        assert!(about_at < claim_at, "about is not above the claim:\n{text}");
    }
}

// behavior-check-names-its-suite: A suite with no `about` prints nothing above the claim in `azimuth check show`
#[test]
fn a_suite_with_no_about_prints_nothing_above_the_claim() {
    let with_about_elsewhere = payouts();
    with_about_elsewhere.replace(PROJECT_FILE, "name = \"api-image\"\n", &format!("name = \"api-image\"\nabout = \"{ABOUT}\"\n"));
    let without = payouts();
    let text = with_about_elsewhere.azimuth(&["check", "show", CHECK]).text();
    assert!(!text.contains(ABOUT), "{text}");
    assert_eq!(text, without.azimuth(&["check", "show", CHECK]).text());
}

// behavior-check-names-its-suite: An `about` that is not a string is a reading error
#[test]
fn an_about_that_is_not_a_string_is_a_reading_error() {
    for value in ["3", "true", "[\"a\", \"b\"]", "{ text = \"a\" }"] {
        let repo = payouts();
        repo.replace(PROJECT_FILE, "name = \"api-tests\"\n", &format!("name = \"api-tests\"\nabout = {value}\n"));
        let line = repo.line_of(PROJECT_FILE, &format!("about = {value}"));
        repo.expect_reading_error(Some(PROJECT_FILE), Some(line));
    }
}

// behavior-check-names-its-suite: An unknown key in a `[[suite]]` is a reading error
#[test]
fn an_unknown_key_in_a_suite_is_a_reading_error() {
    let repo = payouts();
    repo.replace(PROJECT_FILE, "name = \"api-tests\"\n", "name = \"api-tests\"\nabout_the_suite = \"The API.\"\n");
    let line = repo.line_of(PROJECT_FILE, "about_the_suite");
    repo.expect_reading_error(Some(PROJECT_FILE), Some(line));
}

// behavior-check-names-its-suite: A change to `about` is class D
#[test]
fn a_change_to_about_is_class_d() {
    for (before, after) in [
        (None, Some(ABOUT)),
        (Some(ABOUT), Some("The API from its build, on a real Postgres.")),
        (Some(ABOUT), None),
    ] {
        let repo = match before {
            Some(about) => {
                let repo = payouts_where_api_tests_says(about);
                repo.commit_all("a suite that says what holds for its tests");
                repo
            }
            None => payouts(),
        };
        on_branch(&repo);
        match (before, after) {
            (None, Some(about)) => repo.replace(PROJECT_FILE, "name = \"api-tests\"\n", &format!("name = \"api-tests\"\nabout = \"{about}\"\n")),
            (Some(from), Some(to)) => repo.replace(PROJECT_FILE, from, to),
            (Some(from), None) => repo.replace(PROJECT_FILE, &format!("about = \"{from}\"\n"), ""),
            (None, None) => unreachable!(),
        }
        repo.commit_all("change what holds for every test of the suite");
        let document = change_diff(&repo);
        assert_eq!(document["class"], "D", "{before:?} -> {after:?}: {document:#}");
    }
}

// `azimuth change diff`

fn change_diff(repo: &Repo) -> Value {
    let output = repo.azimuth(&["change", "diff", "--json"]);
    output.expect_status(0);
    let document = output.json();
    assert_eq!(document["format"], "change-2", "{document:#}");
    document
}

/// The payouts module on a branch, with the Check moved from `api-tests` to `api-image` and its
/// marker moved with it. Committed.
fn the_check_moves_to_another_suite() -> Repo {
    let repo = payouts();
    on_branch(&repo);
    repo.replace(VERIFICATION_FILE, &format!("- Check: {CHECK}\n  Suite: api-tests\n"), &format!("- Check: {CHECK}\n  Suite: api-image\n"));
    repo.remove(LIMIT_MARKER_FILE);
    repo.write(OTHER_SUITE_MARKER_FILE, &marker(CHECK));
    repo.commit_all("the Check moves to the suite of the image");
    repo
}

// behavior-check-names-its-suite: A Check that moves to another suite is named with both suites
#[test]
fn a_check_that_moves_is_named_with_both_suites() {
    let repo = the_check_moves_to_another_suite();
    let output = repo.azimuth(&["change", "diff"]);
    output.expect_status(0);
    let text = output.text();
    let line = text
        .lines()
        .find(|line| line.contains(CHECK) && line.contains("api-tests") && line.contains("api-image"))
        .unwrap_or_else(|| panic!("no line names the Check with both suites:\n{text}"));
    assert!(line.find("api-tests").unwrap() < line.find("api-image").unwrap(), "{line}");
}

// behavior-alpha-14-names: A Check that moves to another suite is not an entry of `rigor_lowered` in `change-2`
#[test]
fn a_check_that_moves_is_not_rigor_lowered() {
    let repo = the_check_moves_to_another_suite();
    let document = change_diff(&repo);
    assert_eq!(document["rigor_lowered"], json!([]), "{document:#}");
}

// behavior-alpha-14-names: `change-2` lists a Check whose `Suite:` line changed as changed
#[test]
fn a_check_whose_suite_line_changed_is_listed_as_changed() {
    let repo = the_check_moves_to_another_suite();
    let document = change_diff(&repo);
    assert_eq!(strings_of(&document["checks"]["changed"]), vec![CHECK.to_string()], "{document:#}");
    assert_eq!(document["checks"]["added"], json!([]), "{document:#}");
    assert_eq!(document["checks"]["removed"], json!([]), "{document:#}");
}

// behavior-alpha-14-names: `change-2` holds `suites_moved`
#[test]
fn change_1_holds_suites_moved() {
    let repo = the_check_moves_to_another_suite();
    let document = change_diff(&repo);
    assert!(document["suites_moved"].is_array(), "{document:#}");
    assert_eq!(document["suites_moved"].as_array().unwrap().len(), 1, "{document:#}");
}

// behavior-check-names-its-suite: Each entry of `suites_moved` holds `check`, `from` and `to`
#[test]
fn an_entry_of_suites_moved_holds_check_from_and_to() {
    let repo = the_check_moves_to_another_suite();
    let document = change_diff(&repo);
    assert_eq!(
        document["suites_moved"],
        json!([{ "check": CHECK, "from": "api-tests", "to": "api-image" }]),
        "{document:#}"
    );
}

// behavior-check-names-its-suite: With nothing to show, `suites_moved` is an empty list
#[test]
fn with_nothing_to_show_suites_moved_is_an_empty_list() {
    let repo = payouts();
    on_branch(&repo);
    repo.append(PRODUCT_FILE, "renewals do not count\n");
    let document = change_diff(&repo);
    assert_eq!(document["class"], "A", "{document:#}");
    assert_eq!(document["suites_moved"], json!([]), "{document:#}");

    let claim_only = payouts();
    on_branch(&claim_only);
    claim_only.replace(VERIFICATION_FILE, CLAIM, "Through the API, an instant payout above the limit answers 422.");
    let document = change_diff(&claim_only);
    assert_eq!(document["suites_moved"], json!([]), "a claim edit moved no suite: {document:#}");
}
