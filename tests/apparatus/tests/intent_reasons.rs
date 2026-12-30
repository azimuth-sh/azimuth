//! Step 43 of docs/increments/alpha-14-intent-and-views.md: `Reason:` lines.

use azimuth_tests::*;

const LOAN_REASON: &str = "Reason: a borrower who keeps many books leaves none for the others.\n";
const FINE_REASON: &str = "Reason: a late book keeps the next borrower waiting.\n";
const LOAN_STATEMENT: &str = "A borrower holds at most five loans at a time.\n";

const LENDING_REALIZATION: &str = "azimuth/capabilities/lending/realization.md";

const MECHANISM_INTENT: &str = "azimuth/mechanisms/loan-count-cache/intent.md";
const MECHANISM_TEXT: &str = "# Mechanism: loan-count-cache\n\n### Requirement: returned-book-is-counted\nA returned book leaves the cached count within a minute.\n";

const PATTERN_INTENT: &str = "azimuth/patterns/limits/rate-limiting/intent.md";
const PATTERN_VERIFICATION: &str = "azimuth/patterns/limits/rate-limiting/verification.md";
const PATTERN_REASON: &str = "one caller must not slow every other caller.";
const USE_INTENT: &str = "azimuth/capabilities/payouts/creation/intent.md";
const USE_REASON: &str = "the partner contract promises 100 creations a minute.";

const MISSING: &str = "requirement without reason";

/// The one finding of the whole tree: at `line` of `file`, of `kind`.
#[track_caller]
fn expect_one(repo: &Repo, file: &str, line: u64, kind: &str) {
    let findings = repo.lint_findings(1);
    let found = findings_at(&findings, file, Some(line));
    assert_eq!(found.len(), 1, "{file}:{line}: {findings:#?}");
    assert_eq!(found[0]["kind"], kind, "{findings:#?}");
    assert_eq!(findings.len(), 1, "{findings:#?}");
}

fn without_loan_reason() -> Repo {
    let repo = Repo::sample();
    repo.replace(LENDING_SPEC, LOAN_REASON, "");
    repo
}

/// The sample with a pattern of one Requirement and, when `own` is given, a use of it. The
/// reasons of the pattern and of the use are written as given.
fn with_pattern(pattern: Option<&str>, own: Option<Option<&str>>) -> Repo {
    let repo = Repo::sample();
    let line = |reason: Option<&str>| reason.map(|reason| format!("Reason: {reason}\n")).unwrap_or_default();
    repo.write(
        PATTERN_INTENT,
        &format!(
            "### Requirement: requests-are-limited\nA caller may ask once a minute.\n{}\n#### Scenario: request-over-the-limit-is-refused\nA caller asks twice. The second request is refused.\n",
            line(pattern)
        ),
    );
    repo.write(
        PATTERN_VERIFICATION,
        "### Requirement: requests-are-limited\n#### Scenario: request-over-the-limit-is-refused\nThe second request is refused.\n",
    );
    if let Some(own) = own {
        repo.write(
            USE_INTENT,
            &format!("### Requirement: payout-creation-is-limited\nPattern: rate-limiting\n{}", line(own)),
        );
    }
    repo
}

fn show(repo: &Repo, id: &str) -> serde_json::Value {
    let output = repo.azimuth(&["requirement", "show", id, "--json"]);
    output.expect_status(0);
    output.json()
}

// behavior-alpha-14-intent-and-views: `azimuth lint` reports a Requirement of a capability whose `intent.md` has no `Reason:` line under it
#[test]
fn lint_reports_a_requirement_of_a_capability_with_no_reason() {
    let repo = without_loan_reason();
    let line = repo.line_of(LENDING_SPEC, "### Requirement: loan-limit-holds");
    expect_one(&repo, LENDING_SPEC, line, MISSING);
}

// behavior-alpha-14-intent-and-views: `azimuth lint` reports a Requirement of a mechanism with no `Reason:` line
#[test]
fn lint_reports_a_requirement_of_a_mechanism_with_no_reason() {
    let repo = Repo::sample();
    repo.write(MECHANISM_INTENT, MECHANISM_TEXT);
    let line = repo.line_of(MECHANISM_INTENT, "### Requirement:");
    expect_one(&repo, MECHANISM_INTENT, line, MISSING);
}

// behavior-alpha-14-intent-and-views: The finding for a missing `Reason:` line makes `azimuth lint` end with status 1
#[test]
fn a_missing_reason_ends_lint_with_status_one() {
    let repo = without_loan_reason();
    repo.azimuth(&["lint"]).expect_status(1);
}

// behavior-alpha-14-intent-and-views: `azimuth run --lane commit` ends with failure when a Requirement has no `Reason:` line
#[test]
fn a_missing_reason_fails_the_commit_lane() {
    let repo = without_loan_reason();
    let document = repo.run_json(&["--lane", "commit"], 1);
    assert_eq!(document["outcome"], "failure", "{document:#}");
}

// behavior-alpha-14-intent-and-views: A Requirement in a file that the working tree did not change is reported as well
#[test]
fn a_requirement_in_an_unchanged_file_is_reported() {
    let repo = Repo::sample_with(|root| {
        let file = root.join(RETURNS_SPEC);
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains(FINE_REASON));
        std::fs::write(file, text.replace(FINE_REASON, "")).unwrap();
    });
    repo.replace(LENDING_SPEC, "one book lent to one borrower", "one book that one borrower holds");
    let line = repo.line_of(RETURNS_SPEC, "### Requirement: late-return-owes-a-fine");
    expect_one(&repo, RETURNS_SPEC, line, MISSING);
}

// behavior-alpha-14-intent-and-views: A Requirement with one `Reason:` line under its statement gives no finding
// behavior-alpha-14-intent-and-views: A Scenario with no `Reason:` line gives no finding
#[test]
fn guard_one_reason_under_the_statement_and_none_under_a_scenario_is_clean() {
    let repo = Repo::sample();
    assert!(repo.lint_findings(0).is_empty());
}

// behavior-alpha-14-intent-and-views: A Requirement with two `Reason:` lines gives no finding
#[test]
fn guard_two_reasons_are_clean() {
    let repo = Repo::sample();
    repo.replace(LENDING_SPEC, LOAN_REASON, &format!("{LOAN_REASON}Reason: the shelves are small.\n"));
    assert!(repo.lint_findings(0).is_empty());
}

// behavior-alpha-14-intent-and-views: A `Reason:` line separated from the statement by a blank line still counts
#[test]
fn guard_a_reason_after_a_blank_line_counts() {
    let repo = Repo::sample();
    repo.replace(LENDING_SPEC, LOAN_REASON, &format!("\n{LOAN_REASON}"));
    assert!(repo.lint_findings(0).is_empty());
}

// behavior-alpha-14-intent-and-views: `azimuth lint` reports a `Reason:` line under a Scenario heading in `intent.md`
#[test]
fn lint_reports_a_reason_under_a_scenario() {
    let repo = Repo::sample();
    repo.replace(LENDING_SPEC, "The desk lends it.\n", "The desk lends it.\nReason: a return frees a place.\n");
    let line = repo.line_of(LENDING_SPEC, "Reason: a return frees a place.");
    expect_one(&repo, LENDING_SPEC, line, "reason under scenario");
}

// behavior-alpha-14-intent-and-views: `azimuth lint` reports a `Reason:` line in `verification.md`
#[test]
fn lint_reports_a_reason_in_verification() {
    let repo = Repo::sample();
    repo.replace(
        LENDING_VERIFICATION,
        "### Requirement: loan-limit-holds\n",
        "### Requirement: loan-limit-holds\nReason: the limit is checked at the desk.\n",
    );
    let line = repo.line_of(LENDING_VERIFICATION, "Reason:");
    expect_one(&repo, LENDING_VERIFICATION, line, "reason outside intent");
}

// behavior-alpha-14-intent-and-views: `azimuth lint` reports a `Reason:` line in `realization.md`
#[test]
fn lint_reports_a_reason_in_realization() {
    let repo = Repo::sample();
    repo.write(
        LENDING_REALIZATION,
        "### Requirement: loan-limit-holds\nReason: the desk counts the loans.\nUnit: file desk/lending.txt, in all\n",
    );
    let line = repo.line_of(LENDING_REALIZATION, "Reason:");
    expect_one(&repo, LENDING_REALIZATION, line, "reason outside intent");
}

// behavior-alpha-14-intent-and-views: `azimuth lint` reports a `Reason:` line indented under a `- Choice:` in `realization.md`
#[test]
fn lint_reports_a_reason_indented_under_a_choice() {
    let repo = Repo::sample();
    repo.write(
        LENDING_REALIZATION,
        "### Requirement: loan-limit-holds\nUnit: file desk/lending.txt, in all\n- Choice: a loan is counted at the desk.\n  A count taken later could miss a loan.\n  Reason: the desk sees each loan as it is made.\n",
    );
    let line = repo.line_of(LENDING_REALIZATION, "Reason:");
    expect_one(&repo, LENDING_REALIZATION, line, "reason outside intent");
}

// behavior-alpha-14-intent-and-views: `Reason: unknown; the code behaved so when the baseline was taken` gives no finding
#[test]
fn guard_an_unknown_reason_is_clean() {
    let repo = Repo::sample();
    repo.replace(LENDING_SPEC, LOAN_REASON, "Reason: unknown; the code behaved so when the baseline was taken\n");
    assert!(repo.lint_findings(0).is_empty());
}

// behavior-alpha-14-intent-and-views: A line `Reasn: ...` under a Requirement is reported as one or two letters away from a declaration word
#[test]
fn lint_reports_reasn_as_a_near_miss_of_reason() {
    let repo = Repo::sample();
    repo.replace(LENDING_SPEC, LOAN_STATEMENT, &format!("{LOAN_STATEMENT}Reasn: the shelves are small.\n"));
    let line = repo.line_of(LENDING_SPEC, "Reasn:");
    let findings = repo.lint_findings(1);
    let found = findings_at(&findings, LENDING_SPEC, Some(line));
    assert_eq!(found.len(), 1, "{findings:#?}");
    assert!(found[0]["message"].as_str().unwrap().contains("Reason"), "{findings:#?}");
}

// behavior-alpha-14-intent-and-views: A use whose pattern's Requirement has a `Reason:` line, and that has none of its own, gives no finding
#[test]
fn guard_a_use_takes_the_reason_of_its_pattern() {
    let repo = with_pattern(Some(PATTERN_REASON), Some(None));
    assert!(repo.lint_findings(0).is_empty());
}

// behavior-alpha-14-intent-and-views: A use that adds a `Reason:` line of its own beside its pattern's gives no finding
#[test]
fn guard_a_use_may_add_a_reason_of_its_own() {
    let repo = with_pattern(Some(PATTERN_REASON), Some(Some(USE_REASON)));
    assert!(repo.lint_findings(0).is_empty());
}

// behavior-alpha-14-intent-and-views: A use with no `Reason:` line of its own, whose pattern gives none, is reported
#[test]
fn lint_reports_a_use_whose_assembled_requirement_has_no_reason() {
    let repo = with_pattern(None, Some(None));
    let line = repo.line_of(USE_INTENT, "### Requirement:");
    let findings = repo.lint_findings(1);
    let found = findings_at(&findings, USE_INTENT, Some(line));
    assert_eq!(found.len(), 1, "{findings:#?}");
    assert_eq!(found[0]["kind"], MISSING, "{findings:#?}");
}

// behavior-alpha-14-intent-and-views: `azimuth lint` reports a pattern's own Requirement with no `Reason:` line
#[test]
fn lint_reports_a_patterns_requirement_with_no_reason() {
    let repo = with_pattern(None, None);
    let line = repo.line_of(PATTERN_INTENT, "### Requirement:");
    expect_one(&repo, PATTERN_INTENT, line, MISSING);
}

// behavior-alpha-14-intent-and-views: `azimuth requirement show` prints the `Reason:` lines of a Requirement under its statement
#[test]
fn requirement_show_prints_the_reasons_above_the_first_scenario() {
    let repo = Repo::sample();
    repo.replace(LENDING_SPEC, LOAN_REASON, &format!("{LOAN_REASON}Reason: the shelves are small.\n"));
    let output = repo.azimuth(&["requirement", "show", LOAN_LIMIT]);
    output.expect_status(0);
    let text = output.stdout;
    let scenario = text.find("sixth-loan-is-refused").unwrap_or_else(|| panic!("no Scenario:\n{text}"));
    for reason in [LOAN_REASON.trim_end(), "Reason: the shelves are small."] {
        let at = text.find(reason).unwrap_or_else(|| panic!("{reason:?} is not printed:\n{text}"));
        assert!(at < scenario, "{reason:?} stands under a Scenario:\n{text}");
    }
}

// behavior-alpha-14-intent-and-views: `requirement-2` holds `reasons`, the texts of the `Reason:` lines without the word
#[test]
fn requirement_document_holds_the_texts_of_the_reasons() {
    let repo = Repo::sample();
    repo.replace(LENDING_SPEC, LOAN_REASON, &format!("{LOAN_REASON}Reason: the shelves are small.\n"));
    let document = show(&repo, LOAN_LIMIT);
    assert_eq!(
        document["reasons"],
        json!(["a borrower who keeps many books leaves none for the others.", "the shelves are small."]),
        "{document:#}"
    );
}

// behavior-alpha-14-intent-and-views: For a use, `reasons` holds the pattern's lines first and then the use's own
#[test]
fn requirement_document_of_a_use_holds_the_patterns_reasons_first() {
    let repo = with_pattern(Some(PATTERN_REASON), Some(Some(USE_REASON)));
    let document = show(&repo, "payout-creation-is-limited");
    assert_eq!(document["reasons"], json!([PATTERN_REASON, USE_REASON]), "{document:#}");
}

// behavior-alpha-14-intent-and-views: `azimuth change diff` lists a Requirement under `requirements.changed` when only its `Reason:` line changed
#[test]
fn guard_change_diff_lists_a_requirement_whose_reason_alone_changed() {
    let repo = Repo::sample();
    repo.git(&["checkout", "--quiet", "-b", "change"]);
    repo.replace(LENDING_SPEC, LOAN_REASON, "Reason: the shelves are small.\n");
    let output = repo.azimuth(&["change", "diff", "--json"]);
    output.expect_status(0);
    let document = output.json();
    assert_eq!(document["requirements"]["changed"], json!([LOAN_LIMIT]), "{document:#}");
}
