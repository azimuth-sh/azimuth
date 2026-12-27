//! The behaviors of step 10 of docs/increments/alpha-14-mechanisms.md about link ends, and about
//! the `Link:` and `Resource:` lines that no structure profile can hold against code. It stands
//! apart from `realization.rs` because the subject is a line against the components that the
//! project file declares. The sample's desk has a `website` with two sides, an `api`, and a
//! `bank` that nobody in the project builds. No area has a structure profile.

use azimuth_tests::*;
use serde_json::Value;

#[path = "support/contexts_conditions.rs"]
mod contexts_conditions;
use contexts_conditions::{component_table, component_without_report};

const LENDING: &str = "azimuth/capabilities/lending/realization.md";
const CACHE_INTENT: &str = "azimuth/mechanisms/loan-count-cache/intent.md";
const CACHE: &str = "azimuth/mechanisms/loan-count-cache/realization.md";

fn desk() -> Repo {
    let repo = Repo::sample();
    repo.append(PROJECT_FILE, "\n[[area]]\nname = \"bank\"\nrepository = \"library-desk\"\n");
    repo.append(REPOSITORY_FILE, "\n[[area]]\nname = \"bank\"\nmounts = []\n");
    repo.append(PROJECT_FILE, &format!("{}sides = [\"browser\", \"server\"]\n", component_table("website", &["all"], "/internal/azimuth")));
    repo.append(PROJECT_FILE, &component_table("api", &["all"], "/internal/azimuth"));
    repo.append(PROJECT_FILE, &component_without_report("bank", &["bank"]));
    repo
}

fn entry(line: &str) -> String {
    format!("### Requirement: {LOAN_LIMIT}\n{line}\n")
}

fn message(finding: &Value) -> &str {
    finding["message"].as_str().unwrap_or_default()
}

#[track_caller]
fn expect_clean(line: &str) {
    let repo = desk();
    repo.write(LENDING, &entry(line));
    let findings = repo.lint_findings(0);
    assert!(findings.is_empty(), "{line}: {findings:#?}");
}

/// Lint has one finding, at the line of the file, and its message names each of the words.
#[track_caller]
fn expect_one_at(repo: &Repo, file: &str, line: &str, words: &[&str]) {
    let number = repo.line_of(file, line);
    let findings = repo.lint_findings(1);
    assert_eq!(findings.len(), 1, "{line}: {findings:#?}");
    assert_eq!(findings_at(&findings, file, Some(number)).len(), 1, "no finding at line {number} of {file}: {findings:#?}");
    for word in words {
        assert!(message(&findings[0]).contains(word), "{line}: the message does not name {word}: {findings:#?}");
    }
}

#[track_caller]
fn expect_finding(line: &str, words: &[&str]) {
    let repo = desk();
    repo.write(LENDING, &entry(line));
    expect_one_at(&repo, LENDING, line, words);
}

// behavior-alpha-14-mechanisms: A `Link: route <address>, <from> to <to>` line whose two ends are declared components gives no finding
#[test]
fn a_link_between_declared_components_is_in_order() {
    expect_clean("Link: route GET /api/loans, website to api");
    expect_clean("Link: route POST /api/loans/{id}/return, api to website");
}

// behavior-alpha-14-mechanisms: `azimuth lint` reports a `Link:` line whose from end names a component that the project file does not declare
#[test]
fn a_from_end_that_names_no_component_is_a_finding() {
    expect_finding("Link: route GET /api/loans, kiosk to api", &["kiosk"]);
    expect_finding("Link: route GET /api/loans, kiosk (browser) to api", &["kiosk"]);

    let repo = desk();
    repo.write(CACHE_INTENT, "# Mechanism: loan-count-cache\n\nThe desk keeps the counts.\n");
    let line = "Link: route GET /api/loans, kiosk to api";
    repo.write(CACHE, &format!("# Mechanism: loan-count-cache\n\n{line}\n"));
    expect_one_at(&repo, CACHE, line, &["kiosk"]);
}

// behavior-alpha-14-mechanisms: `azimuth lint` reports a `Link:` line whose to end names a component that the project file does not declare
#[test]
fn a_to_end_that_names_no_component_is_a_finding() {
    expect_finding("Link: route GET /api/loans, website to kiosk", &["kiosk"]);
    expect_finding("Link: route GET /api/loans, website (server) to kiosk (server)", &["kiosk"]);
}

// behavior-alpha-14-mechanisms: `azimuth lint` reports a `Link:` line whose end names a side that the component does not declare in `sides`
#[test]
fn a_side_that_its_component_does_not_declare_is_a_finding() {
    expect_finding("Link: route GET /api/loans, website (mobile) to api", &["website", "mobile"]);
    expect_finding("Link: route GET /api/loans, api to website (mobile)", &["website", "mobile"]);
    // A component with no `sides` has none, and another component's side is not its own.
    expect_finding("Link: route GET /api/loans, website to api (browser)", &["api", "browser"]);
}

// behavior-alpha-14-mechanisms: A link end with a declared side, written `website (browser)`, gives no finding
#[test]
fn a_declared_side_is_in_order_at_either_end() {
    expect_clean("Link: route GET /api/loans, website (browser) to api");
    expect_clean("Link: route GET /api/loans, website (server) to api");
    expect_clean("Link: route GET /loans, api to website (server)");
}

// behavior-alpha-14-mechanisms: A link end that is a declared external component gives no finding
#[test]
fn an_external_component_may_be_either_end() {
    expect_clean("Link: route POST /charges, api to bank");
    expect_clean("Link: route POST /api/fines/paid, bank to api");
}

// behavior-alpha-14-mechanisms: Where no structure profile reads the area, a `Link:` line that no code bears out gives no finding
#[test]
fn a_link_that_no_code_bears_out_is_left_to_the_reviewer() {
    let repo = desk();
    for path in ["desk/lending.txt", "desk/returns.txt"] {
        assert!(!repo.read(path).contains("/api/nowhere"));
    }
    repo.write(LENDING, &entry("Unit: file desk/lending.txt, in all\nLink: route DELETE /api/nowhere, website to api"));
    let findings = repo.lint_findings(0);
    assert!(findings.is_empty(), "{findings:#?}");
}

// behavior-alpha-14-mechanisms: Where no structure profile reads the area, a `Resource:` line that no code defines or uses gives no finding
#[test]
fn a_resource_that_no_code_defines_or_uses_is_left_to_the_reviewer() {
    // The second area mounts no file at all.
    expect_clean("Resource: table nowhere, in all");
    expect_clean("Resource: table nowhere, in bank");
}
