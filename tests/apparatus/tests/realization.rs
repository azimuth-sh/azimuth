//! The behaviors of step 9 of docs/increments/alpha-14-mechanisms.md: `realization.md` is read,
//! with its shared part, its entries, its choices and its roots, in areas with no structure
//! profile. It stands apart from `lint.rs` and `mechanisms.rs` because one file of the model is
//! the subject, in capabilities, mechanisms and patterns alike. The sample's one area is `all`,
//! which mounts the whole repository and has no structure profile.

use azimuth_tests::*;
use serde_json::Value;

#[path = "support/contexts_conditions.rs"]
mod contexts_conditions;
use contexts_conditions::component_table;

const LENDING: &str = "azimuth/capabilities/lending/realization.md";
const RETURNS: &str = "azimuth/capabilities/desk/returns/realization.md";

const CACHE_INTENT: &str = "azimuth/mechanisms/loan-count-cache/intent.md";
const CACHE_VERIFICATION: &str = "azimuth/mechanisms/loan-count-cache/verification.md";
const CACHE: &str = "azimuth/mechanisms/loan-count-cache/realization.md";

const COUNTED: &str = "returned-book-is-counted-within-a-minute";
const EXPIRES: &str = "cached-count-expires";

const ENTRY: &str = "### Requirement: loan-limit-holds\n";
const PRODUCT_UNIT: &str = "Unit: file desk/lending.txt, in all\n";

const CHOICE: &str = "- Choice: a loan is counted at the desk and not by a nightly job.
  A borrower over the limit must be refused at once,
  and a job that runs at night would answer a day late.
";

fn entry(lines: &str) -> String {
    format!("{ENTRY}{lines}")
}

/// The sample with a review required of the loan limit.
fn reviewed() -> Repo {
    let repo = Repo::sample();
    repo.replace(LENDING_VERIFICATION, ENTRY, &format!("{ENTRY}Review: required\n"));
    repo
}

/// The mechanism `loan-count-cache` with two Requirements and nothing else.
fn write_cache(repo: &Repo) {
    repo.write(
        CACHE_INTENT,
        &format!("# Mechanism: loan-count-cache\n\n### Requirement: {COUNTED}\nA returned book is counted within a minute.\n\n### Requirement: {EXPIRES}\nA cached count is dropped after a minute.\n"),
    );
}

#[track_caller]
fn expect_clean(repo: &Repo) {
    let findings = repo.lint_findings(0);
    assert!(findings.is_empty(), "{findings:#?}");
}

fn message(finding: &Value) -> &str {
    finding["message"].as_str().unwrap_or_default()
}

/// Lint has one finding, and it names the Requirement.
#[track_caller]
fn expect_no_root(repo: &Repo, requirement: &str) {
    let findings = repo.lint_findings(1);
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert!(message(&findings[0]).contains(requirement), "the finding does not name {requirement}: {findings:#?}");
}

/// Lint has one finding, at the line of the file that holds the words; returns its message.
#[track_caller]
fn expect_one_at(repo: &Repo, file: &str, words: &str) -> String {
    let line = repo.line_of(file, words);
    let findings = repo.lint_findings(1);
    assert_eq!(findings.len(), 1, "{words:?}: {findings:#?}");
    assert_eq!(findings_at(&findings, file, Some(line)).len(), 1, "no finding at line {line} of {file}: {findings:#?}");
    message(&findings[0]).to_string()
}

// A Requirement with no root

// behavior-alpha-14-mechanisms: `azimuth lint` reports a Requirement whose review is required and that has no root
#[test]
fn a_reviewed_requirement_with_no_root_is_a_finding() {
    let repo = reviewed();
    expect_no_root(&repo, LOAN_LIMIT);

    // A file with no entry for this Requirement gives it no root either.
    repo.write(LENDING, "The limit is counted at the desk.\n");
    expect_no_root(&repo, LOAN_LIMIT);
}

// behavior-alpha-14-mechanisms: A Requirement whose review is required only by a declaration at the top of its capability, and that has no root, is a lint finding
#[test]
fn a_review_required_at_the_top_of_the_capability_asks_for_a_root() {
    let repo = Repo::sample();
    let text = repo.read(LENDING_VERIFICATION);
    repo.write(LENDING_VERIFICATION, &format!("Review: required\n\n{text}"));
    expect_no_root(&repo, LOAN_LIMIT);
}

// behavior-alpha-14-mechanisms: A Requirement whose review is not required and that has no `realization.md` gives no finding
#[test]
fn a_requirement_with_no_required_review_needs_no_realization() {
    // The late fine requires Checks and no review, beside a loan limit that requires one.
    let repo = reviewed();
    let text = repo.read(RETURNS_VERIFICATION);
    repo.write(RETURNS_VERIFICATION, &format!("Checks: required\n\n{text}"));
    expect_no_root(&repo, LOAN_LIMIT);
}

// Roots

// behavior-alpha-14-mechanisms: An entry with a `Unit: file` line that names an existing file of its area is a root, and lint gives no finding
#[test]
fn a_file_unit_is_a_root() {
    let repo = reviewed();
    expect_no_root(&repo, LOAN_LIMIT);
    repo.write(LENDING, &entry(PRODUCT_UNIT));
    expect_clean(&repo);
}

// behavior-alpha-14-mechanisms: An entry with a `Unit: folder` line that names an existing folder of its area is a root, and lint gives no finding
#[test]
fn a_folder_unit_is_a_root() {
    let repo = reviewed();
    expect_no_root(&repo, LOAN_LIMIT);
    repo.write(LENDING, &entry("Unit: folder desk, in all\n"));
    expect_clean(&repo);
}

// behavior-alpha-14-mechanisms: An entry whose only lines are `Link:` and `Resource:` lines has no root
#[test]
fn links_and_resources_are_no_root() {
    let repo = reviewed();
    repo.append(PROJECT_FILE, &component_table("api", &["all"], "/internal/azimuth"));
    repo.write(LENDING, &entry("Link: route GET /api/loans, api to api\nResource: table loans, in all\n"));
    expect_no_root(&repo, LOAN_LIMIT);
    repo.append(LENDING, PRODUCT_UNIT);
    expect_clean(&repo);
}

// behavior-alpha-14-mechanisms: An entry whose only line is a `Search:` line has no root
#[test]
fn a_search_is_no_root() {
    let repo = reviewed();
    repo.write(LENDING, &entry("Search: text \"loan\" in desk/**\n"));
    expect_no_root(&repo, LOAN_LIMIT);
    repo.append(LENDING, PRODUCT_UNIT);
    expect_clean(&repo);
}

// behavior-alpha-14-mechanisms: An entry whose only content is a choice has no root
#[test]
fn a_choice_is_no_root() {
    let repo = reviewed();
    repo.write(LENDING, &entry(CHOICE));
    expect_no_root(&repo, LOAN_LIMIT);
    repo.append(LENDING, PRODUCT_UNIT);
    expect_clean(&repo);
}

// behavior-alpha-14-mechanisms: A `Unit:` line in the shared part of a mechanism is a root of every Requirement of that mechanism
#[test]
fn a_unit_in_a_mechanisms_shared_part_is_a_root_of_each_of_its_requirements() {
    let repo = Repo::sample();
    write_cache(&repo);
    repo.write(CACHE_VERIFICATION, "Review: required\n");
    let findings = repo.lint_findings(1);
    assert_eq!(findings.len(), 2, "{findings:#?}");
    for id in [COUNTED, EXPIRES] {
        assert!(findings.iter().any(|finding| message(finding).contains(id)), "no finding names {id}: {findings:#?}");
    }
    repo.write(CACHE, &format!("# Mechanism: loan-count-cache\n\n{PRODUCT_UNIT}"));
    expect_clean(&repo);
}

// Headings

// behavior-alpha-14-mechanisms: A Requirement heading in `realization.md` is read at any heading level
#[test]
fn a_requirement_heading_is_read_at_any_level() {
    let repo = reviewed();
    expect_no_root(&repo, LOAN_LIMIT);
    for level in ["#", "##", "####", "######"] {
        repo.write(LENDING, &format!("{level} Requirement: {LOAN_LIMIT}\n{PRODUCT_UNIT}"));
        let findings = repo.lint_findings(0);
        assert!(findings.is_empty(), "heading `{level}`: {findings:#?}");
    }
}

// behavior-alpha-14-mechanisms: A heading in `realization.md` that names no Requirement is a lint finding
#[test]
fn a_heading_that_names_no_requirement_is_a_finding() {
    for file in [LENDING, CACHE] {
        let repo = Repo::sample();
        write_cache(&repo);
        repo.write(file, &format!("# Mechanism: loan-count-cache\n\n### Requirement: renewal-keeps-the-count\n{PRODUCT_UNIT}"));
        let message = expect_one_at(&repo, file, "renewal-keeps-the-count");
        assert!(message.contains("renewal-keeps-the-count"), "{message}");
    }
}

// Names that match nothing

// behavior-alpha-14-mechanisms: `azimuth lint` reports a `Unit: file` line that matches no file
#[test]
fn a_file_unit_that_matches_no_file_is_a_finding() {
    // A folder is no file.
    for path in ["desk/renewals.txt", "desk"] {
        let repo = Repo::sample();
        repo.write(LENDING, &entry(&format!("Unit: file {path}, in all\n")));
        let message = expect_one_at(&repo, LENDING, "Unit: file");
        assert!(message.contains(path), "{message}");
    }

    // The file is in the repository and not under a mount of the area that the line names.
    let repo = Repo::sample();
    repo.append(PROJECT_FILE, "\n[[area]]\nname = \"bank\"\nrepository = \"library-desk\"\n");
    repo.append(REPOSITORY_FILE, "\n[[area]]\nname = \"bank\"\nmounts = []\n");
    expect_clean(&repo);
    repo.write(LENDING, &entry("Unit: file desk/lending.txt, in bank\n"));
    expect_one_at(&repo, LENDING, "Unit: file");
}

// behavior-alpha-14-mechanisms: `azimuth lint` reports a `Unit: folder` line that matches no folder
#[test]
fn a_folder_unit_that_matches_no_folder_is_a_finding() {
    // A file is no folder.
    for path in ["shelves", "desk/lending.txt"] {
        let repo = Repo::sample();
        repo.write(LENDING, &entry(&format!("Unit: folder {path}, in all\n")));
        let message = expect_one_at(&repo, LENDING, "Unit: folder");
        assert!(message.contains(path), "{message}");
    }
}

// Lines that name a kind

// behavior-alpha-14-mechanisms: In an area with no structure profile, a `Unit:` line that names a kind other than `file` or `folder` is a lint finding
#[test]
fn a_unit_of_a_profiles_kind_is_a_finding_without_a_profile() {
    let repo = Repo::sample();
    repo.write(LENDING, &entry("Unit: slice Lending/LendBook, in all\n"));
    expect_one_at(&repo, LENDING, "Unit: slice");
}

// behavior-alpha-14-mechanisms: In an area with no structure profile, a `Kind:` line is a lint finding
#[test]
fn a_kind_line_is_a_finding_without_a_profile() {
    let repo = Repo::sample();
    repo.write(LENDING, &entry("Kind: endpoint, in all\n"));
    expect_one_at(&repo, LENDING, "Kind: endpoint");
}

// behavior-alpha-14-mechanisms: The message of that finding says that the line names a kind, that the area has no structure profile, and to use a `file` or `folder` unit
#[test]
fn the_message_says_to_use_a_file_or_folder_unit() {
    for line in ["Unit: slice Lending/LendBook, in all", "Kind: endpoint, in all"] {
        let repo = Repo::sample();
        repo.write(LENDING, &entry(&format!("{line}\n")));
        let message = expect_one_at(&repo, LENDING, line);
        for words in ["names a kind", "no structure profile", "`file` or `folder` unit"] {
            assert!(message.contains(words), "{line}: the message does not say {words:?}: {message}");
        }
    }
}

// behavior-alpha-14-mechanisms: A line that names a kind where no structure profile is does not also get the finding for a name that matches nothing
#[test]
fn a_unit_of_a_profiles_kind_gets_one_finding_also_when_its_name_matches_nothing() {
    let repo = Repo::sample();
    repo.write(LENDING, &entry("Unit: slice desk/renewals.txt, in all\n"));
    let message = expect_one_at(&repo, LENDING, "Unit: slice");
    assert!(message.contains("no structure profile"), "the one finding is not the one about the kind: {message}");
}

// The shared part of a capability

// behavior-alpha-14-mechanisms: A `Unit:` line in the shared part of a capability's `realization.md` is a lint finding
#[test]
fn a_unit_in_a_capabilitys_shared_part_is_a_finding() {
    let repo = Repo::sample();
    repo.write(LENDING, &format!("{PRODUCT_UNIT}\n{}", entry(CHOICE)));
    expect_one_at(&repo, LENDING, "Unit: file");
}

// behavior-alpha-14-mechanisms: A `Kind:`, `Link:`, `Resource:`, `Mechanism:` or `Search:` line in the shared part of a capability's `realization.md` is a lint finding
#[test]
fn each_other_line_in_a_capabilitys_shared_part_is_a_finding() {
    for line in [
        "Kind: endpoint, in all",
        "Link: route GET /api/loans, api to api",
        "Resource: table loans, in all",
        "Mechanism: loan-count-cache",
        "Search: text \"loan\" in desk/**",
    ] {
        let repo = Repo::sample();
        write_cache(&repo);
        repo.append(PROJECT_FILE, &component_table("api", &["all"], "/internal/azimuth"));
        repo.write(LENDING, &format!("{line}\n\n{}", entry(CHOICE)));
        let number = repo.line_of(LENDING, line);
        let findings = repo.lint_findings(1);
        let found = findings_at(&findings, LENDING, Some(number));
        assert_eq!(found.len(), findings.len(), "{line}: a finding stands elsewhere: {findings:#?}");
        // A `Kind:` line also names a kind where no profile is, so the message tells the two apart.
        assert!(found.iter().any(|finding| message(finding).contains("shared part")), "{line}: {findings:#?}");
    }
}

// behavior-alpha-14-mechanisms: A choice in the shared part of a capability's `realization.md`, with its reason in the lines under it, gives no finding
#[test]
fn a_choice_with_its_reason_in_a_capabilitys_shared_part_gives_no_finding() {
    let repo = Repo::sample();
    let second = "- Choice: a day is counted from midnight.\n  The fine table is printed by day.\n";
    repo.write(LENDING, &format!("{CHOICE}\n{second}\n{}", entry(PRODUCT_UNIT)));
    expect_clean(&repo);
    repo.write(LENDING, &format!("{CHOICE}\n{second}Unit: folder desk, in all\n\n{}", entry(PRODUCT_UNIT)));
    expect_one_at(&repo, LENDING, "Unit: folder");
}

// The files of mechanisms and patterns

// behavior-alpha-14-mechanisms: The shared part of a mechanism's `realization.md` may hold choices and every line of an entry with no finding for their place
#[test]
fn a_mechanisms_shared_part_holds_choices_and_every_line_of_an_entry() {
    let repo = Repo::sample();
    write_cache(&repo);
    repo.write("azimuth/mechanisms/return-queue/intent.md", "# Mechanism: return-queue\n\nReturns wait in a queue.\n");
    repo.append(PROJECT_FILE, &component_table("api", &["all"], "/internal/azimuth"));
    let shared = format!(
        "# Mechanism: loan-count-cache\n\n{CHOICE}{PRODUCT_UNIT}Link: route GET /api/loans, api to api\nResource: table loans, in all\nMechanism: return-queue\nSearch: text \"loan\" in desk/**\n"
    );
    repo.write(CACHE, &shared);
    expect_clean(&repo);

    // The `Kind:` line gets the finding for its area and none for its place.
    repo.append(CACHE, "Kind: endpoint, in all\n");
    let message = expect_one_at(&repo, CACHE, "Kind: endpoint");
    assert!(message.contains("no structure profile"), "{message}");
}

// behavior-alpha-14-mechanisms: A mechanism's `realization.md` that opens with `# Mechanism: <name>`, a shared part and no entry is read with no finding
#[test]
fn a_mechanisms_realization_with_a_shared_part_and_no_entry_is_read() {
    let repo = Repo::sample();
    write_cache(&repo);
    repo.write(CACHE, &format!("# Mechanism: loan-count-cache\n\n{CHOICE}{PRODUCT_UNIT}"));
    expect_clean(&repo);
    repo.status_json();

    repo.replace(CACHE, "desk/lending.txt", "desk/renewals.txt");
    expect_one_at(&repo, CACHE, "desk/renewals.txt");
}

// behavior-alpha-14-mechanisms: A pattern's `realization.md` with the Requirement heading, `Unit:` lines and choices is read with no finding
#[test]
fn a_patterns_realization_with_units_and_choices_is_read() {
    let repo = Repo::sample();
    repo.write(
        "azimuth/patterns/limits/limit-per-borrower/intent.md",
        "### Requirement: borrower-is-limited\nA borrower holds no more than the limit.\n\n#### Scenario: request-over-the-limit-is-refused\nA borrower at the limit asks once more and is refused.\n",
    );
    repo.write(
        "azimuth/patterns/limits/limit-per-borrower/realization.md",
        &format!("### Requirement: borrower-is-limited\n{PRODUCT_UNIT}Unit: folder desk, in all\n{CHOICE}"),
    );
    expect_clean(&repo);
    repo.status_json();
}

// Declarations

// behavior-alpha-14-mechanisms: A `Checks:` or `Review:` line under a Requirement heading in `realization.md` is a reading error
#[test]
fn checks_or_review_under_a_heading_of_realization_is_a_reading_error() {
    for (file, heading) in [(LENDING, LOAN_LIMIT), (CACHE, COUNTED)] {
        for line in ["Checks: required", "Review: required"] {
            let repo = Repo::sample();
            write_cache(&repo);
            repo.write(file, &format!("# Mechanism: loan-count-cache\n\n### Requirement: {heading}\n{PRODUCT_UNIT}{line}\n"));
            let number = repo.line_of(file, line);
            let document = repo.expect_reading_error(Some(file), Some(number));
            let errors = document["errors"].as_array().cloned().unwrap_or_default();
            assert!(errors.iter().any(|error| message(error).contains("verification.md")), "{line} in {file}: the message does not say where the line belongs: {document:#}");
        }
    }
}

/// `azimuth status` stops at the line, in the `realization.md` that holds it, and says the file
/// where the line has a meaning.
#[track_caller]
fn expect_misplaced(repo: &Repo, file: &str, line: &str, belongs: &str) {
    let number = repo.line_of(file, line);
    let document = repo.expect_reading_error(Some(file), Some(number));
    let errors = document["errors"].as_array().cloned().unwrap_or_default();
    let said = errors
        .iter()
        .any(|error| error["file"] == file && error["line"].as_u64() == Some(number) && message(error).contains(belongs));
    assert!(said, "{line} in {file}: the message does not name {belongs}: {document:#}");
}

/// The line under a Requirement heading, in a capability's file and in a mechanism's.
#[track_caller]
fn expect_misplaced_under_a_heading(line: &str, belongs: &str) {
    for (file, opening, heading) in [(LENDING, "", LOAN_LIMIT), (CACHE, "# Mechanism: loan-count-cache\n\n", COUNTED)] {
        let repo = Repo::sample();
        write_cache(&repo);
        repo.write(file, &format!("{opening}### Requirement: {heading}\n{PRODUCT_UNIT}{line}\n"));
        expect_misplaced(&repo, file, line, belongs);
    }
}

// behavior-alpha-14-mechanisms: A `Reuse:`, `Suite:`, `Focus:`, `Context:`, `Pattern:` or `Fill:` line in `realization.md` is a reading error
#[test]
fn a_reuse_line_under_a_heading_of_realization_is_a_reading_error() {
    expect_misplaced_under_a_heading("Reuse: never, the probe reads the running cluster", "verification.md");
}

// behavior-alpha-14-mechanisms: A `Reuse:`, `Suite:`, `Focus:`, `Context:`, `Pattern:` or `Fill:` line in `realization.md` is a reading error
#[test]
fn a_suite_line_under_a_heading_of_realization_is_a_reading_error() {
    expect_misplaced_under_a_heading("Suite: desk-checks", "verification.md");
}

// behavior-alpha-14-mechanisms: A `Reuse:`, `Suite:`, `Focus:`, `Context:`, `Pattern:` or `Fill:` line in `realization.md` is a reading error
#[test]
fn a_focus_line_under_a_heading_of_realization_is_a_reading_error() {
    expect_misplaced_under_a_heading("Focus: two loans at the same moment", "verification.md");
}

// behavior-alpha-14-mechanisms: A `Reuse:`, `Suite:`, `Focus:`, `Context:`, `Pattern:` or `Fill:` line in `realization.md` is a reading error
#[test]
fn a_context_line_under_a_heading_of_realization_is_a_reading_error() {
    expect_misplaced_under_a_heading("Context: at the desk", "intent.md");
}

// behavior-alpha-14-mechanisms: A `Reuse:`, `Suite:`, `Focus:`, `Context:`, `Pattern:` or `Fill:` line in `realization.md` is a reading error
#[test]
fn a_pattern_line_under_a_heading_of_realization_is_a_reading_error() {
    expect_misplaced_under_a_heading("Pattern: limits/limit-per-borrower", "intent.md");
}

// behavior-alpha-14-mechanisms: A `Reuse:`, `Suite:`, `Focus:`, `Context:`, `Pattern:` or `Fill:` line in `realization.md` is a reading error
#[test]
fn a_fill_line_under_a_heading_of_realization_is_a_reading_error() {
    expect_misplaced_under_a_heading("Fill: limit = five loans", "intent.md");
}

// behavior-alpha-14-mechanisms: A `Reuse:`, `Suite:`, `Focus:`, `Context:`, `Pattern:` or `Fill:` line in `realization.md` is a reading error
#[test]
fn a_misplaced_declaration_in_the_shared_part_of_realization_is_a_reading_error() {
    for (file, opening) in [(LENDING, ""), (CACHE, "# Mechanism: loan-count-cache\n\n")] {
        for (line, belongs) in [("Suite: desk-checks", "verification.md"), ("Context: at the desk", "intent.md")] {
            let repo = Repo::sample();
            write_cache(&repo);
            repo.write(file, &format!("{opening}{line}\n{CHOICE}"));
            expect_misplaced(&repo, file, line, belongs);
        }
    }
}

// Changes

/// The `change-2` document of an edit made on a branch from the last commit.
fn diff_of(repo: &Repo, edit: impl FnOnce(&Repo)) -> Value {
    repo.git(&["checkout", "--quiet", "-b", "change"]);
    edit(repo);
    let output = repo.azimuth(&["change", "diff", "--json"]);
    output.expect_status(0);
    let document = output.json();
    assert_eq!(document["format"], "change-2", "{document:#}");
    document
}

// behavior-alpha-14-mechanisms: A change to the `realization.md` of a mechanism makes the class at least B
#[test]
fn a_change_to_a_mechanisms_realization_is_class_b() {
    let repo = Repo::sample();
    write_cache(&repo);
    repo.write(CACHE, &format!("# Mechanism: loan-count-cache\n\n{PRODUCT_UNIT}"));
    repo.commit_all("the loan count cache");
    let document = diff_of(&repo, |repo| repo.append(CACHE, CHOICE));
    assert_eq!(document["class"], "B", "{document:#}");
}

// behavior-alpha-14-mechanisms: A change to `realization.md` alone puts no Requirement on the changed list of `change-2`
#[test]
fn a_change_to_realization_alone_changes_no_requirement() {
    let repo = Repo::sample();
    write_cache(&repo);
    repo.write(LENDING, &entry(PRODUCT_UNIT));
    repo.write(CACHE, &format!("# Mechanism: loan-count-cache\n\n{PRODUCT_UNIT}"));
    repo.commit_all("the realizations");
    let document = diff_of(&repo, |repo| {
        repo.write(LENDING, &format!("{CHOICE}\n{}", entry("Unit: folder desk, in all\n")));
        repo.append(CACHE, &format!("\n### Requirement: {COUNTED}\n{CHOICE}{PRODUCT_UNIT}"));
        repo.write(RETURNS, &format!("### Requirement: {LATE_FINE}\nUnit: file desk/returns.txt, in all\n"));
    });
    assert_eq!(document["class"], "B", "{document:#}");
    for list in ["added", "changed", "removed"] {
        assert_eq!(document["requirements"][list], json!([]), "`requirements.{list}`: {document:#}");
    }
}
