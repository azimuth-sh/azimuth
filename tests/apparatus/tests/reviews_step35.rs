//! Step 35 of docs/increments/alpha-14-reviews.md: what a review watches without a structure
//! profile, and `azimuth review brief`. The examples are the invented payouts product on the
//! sample, whose area `all` has no structure profile.
//!
//! The list proposes `review-brief-1` with one entry for each part, and says what a part holds but
//! not how several sections or several searches nest inside one entry. So the tests walk the entry:
//! every object with `file` and `first_line` is a section of a model file, every list under `files`
//! holds files, and every object with `search` holds one search and its result.

use std::collections::BTreeSet;

use azimuth_tests::*;
use serde_json::Value;

const APPROVAL: &str = "payout-is-approved-only-by-finance";
const LISTED: &str = "approvals-are-listed";
const EXPORTED: &str = "payout-is-exported";
const USE: &str = "payout-creation-is-rate-limited";
const CACHED: &str = "a-changed-limit-is-used-within-a-minute";
const EXPIRED: &str = "a-cached-limit-expires";
const FALLBACK: &str = "limits-are-read-without-the-cache";

const PAYOUTS_REALIZATION: &str = "azimuth/capabilities/payouts/realization.md";
const INTENT: &str = "azimuth/capabilities/payouts/approval/intent.md";
const VERIFICATION: &str = "azimuth/capabilities/payouts/approval/verification.md";
const REALIZATION: &str = "azimuth/capabilities/payouts/approval/realization.md";
const CACHE_INTENT: &str = "azimuth/mechanisms/limit-cache/intent.md";
const CACHE_REALIZATION: &str = "azimuth/mechanisms/limit-cache/realization.md";
const FALLBACK_REALIZATION: &str = "azimuth/mechanisms/limit-cache/cache-fallback/realization.md";
const PATTERN_INTENT: &str = "azimuth/patterns/rate-limiting/intent.md";
const PATTERN_VERIFICATION: &str = "azimuth/patterns/rate-limiting/verification.md";

const APPROVE_TESTS: &str = "suites/api-tests/approve.test";
const REFUSE_TESTS: &str = "suites/api-tests/refuse.test";
const LIST_TESTS: &str = "suites/api-tests/list.test";

const PARTS_OF_A_REVIEW: [&str; 10] = [
    "requirement", "entry", "shared", "owned", "mechanisms", "resources", "searches", "tests", "measuring",
    "verification",
];

const CODE_QUESTIONS: [&str; 4] = [
    "Are the roots complete?",
    "Does the code follow each choice?",
    "Does the code do anything the Requirement does not ask for?",
    "Does the code do what each Scenario says?",
];

const FOCUS: &str = "can a support agent approve a payout by any other path?";
const SECOND_FOCUS: &str = "can an approved payout change its amount?";

const APPROVAL_ENTRY: &str = "### Requirement: payout-is-approved-only-by-finance
Unit: file src/Auth/ApprovalPolicy.cs, in all
Unit: folder src/Approvals, in all
Mechanism: limit-cache
Mechanism: approval-log
";

fn marker(check: &str) -> String {
    format!("test: {check}\n# Check: {check}\noutcome: passed\n")
}

fn write_capability(repo: &Repo) {
    repo.write("azimuth/capabilities/payouts/intent.md", "# Payouts\n\nPayouts sends money to partners.\n");
    repo.write(PAYOUTS_REALIZATION, "- Choice: every payout keeps its amount in cents.\n  A fraction would be rounded twice.\n");
    repo.write(
        INTENT,
        "# Approval

Finance approves each payout.

### Requirement: payout-is-approved-only-by-finance
Only a person of finance approves a payout.
Reason: a payout that anyone approves can be theft.

#### Scenario: finance-approval-is-accepted
A person of finance approves a payout. It is approved.

#### Scenario: support-approval-is-refused
A support agent approves a payout. It is refused.

### Requirement: approvals-are-listed
Finance sees every approval.
Reason: an approval must be found later.

#### Scenario: approval-appears-in-the-list
A payout is approved. The list names it.

### Requirement: payout-is-exported
Finance exports the payouts of a month.
Reason: the books are closed from the export.

#### Scenario: month-is-exported
Finance asks for a month. The file holds its payouts.
",
    );
    repo.write(
        VERIFICATION,
        &format!(
            "### Requirement: payout-is-approved-only-by-finance
Review: required
Focus: {FOCUS}

#### Scenario: finance-approval-is-accepted
- Check: finance-approval-is-accepted
  Suite: api-tests
  Reuse: never, the approval reads today's date
  Through the API, finance approves a payout and reads it approved.

#### Scenario: support-approval-is-refused
- Check: support-approval-is-refused
  Suite: api-tests
  Through the API, a support agent's approval answers 403.

### Requirement: approvals-are-listed
Review: required

#### Scenario: approval-appears-in-the-list
- Check: approval-appears-in-the-list
  Suite: api-tests
  Through the API, an approved payout stands in the list.

### Requirement: payout-is-exported
Review: required
"
        ),
    );
    repo.write(
        REALIZATION,
        &format!(
            "- Choice: the approval policy decides every approval.
  A slice that checks the role by itself would drift from the policy.

{APPROVAL_ENTRY}
### Requirement: approvals-are-listed
Unit: file src/Lists/ApprovalList.cs, in all

### Requirement: payout-is-exported
Unit: file src/Export/Export.cs, in all
"
        ),
    );
    repo.write("azimuth/capabilities/refunds/intent.md", "# Refunds\n\nA refund returns money.\n");
    repo.write("azimuth/capabilities/refunds/realization.md", "- Choice: a refund is a new payment.\n  A payment is never edited.\n");
}

fn write_mechanism(repo: &Repo, name: &str, requirements: &[&str], shared: &str) {
    let title = name.rsplit('/').next().unwrap_or(name);
    let mut intent = format!("# Mechanism: {title}\n\nThe mechanism {title} serves the payouts.\n");
    let mut verification = String::new();
    for id in requirements {
        intent.push_str(&format!(
            "\n### Requirement: {id}\nThe promise of {id}.\nReason: a payout relies on it.\n\n#### Scenario: {id}-is-shown\nThe promise is seen.\n"
        ));
        verification.push_str(&format!("### Requirement: {id}\nReview: required\n"));
    }
    repo.write(&format!("azimuth/mechanisms/{name}/intent.md"), &intent);
    repo.write(&format!("azimuth/mechanisms/{name}/verification.md"), &verification);
    repo.write(&format!("azimuth/mechanisms/{name}/realization.md"), &format!("# Mechanism: {title}\n{shared}"));
}

fn write_mechanisms(repo: &Repo) {
    write_mechanism(
        repo,
        "limit-cache",
        &[CACHED, EXPIRED],
        "Unit: file src/Limits/CachedLimits.cs, in all\n\n- Choice: the limits are kept in memory for a minute.\n  A lock would cost a round trip.\n",
    );
    write_mechanism(
        repo,
        "limit-cache/cache-fallback",
        &[FALLBACK],
        "Unit: file src/Limits/Fallback.cs, in all\n\n- Choice: a missing cache reads the database.\n  A refused payout costs more than a slow one.\n",
    );
    write_mechanism(repo, "approval-log", &["each-approval-is-logged"], "Unit: file src/Log/ApprovalLog.cs, in all\n");
    write_mechanism(repo, "mail-queue", &["mail-is-sent-later"], "Unit: file src/Mail/Queue.cs, in all\n");
}

fn write_pattern(repo: &Repo) {
    repo.write(
        PATTERN_INTENT,
        "Term: caller. whoever sends requests

### Requirement: requests-are-rate-limited
A *caller* may make a limited number of requests.
Reason: one caller must not slow every other caller.

#### Scenario: request-over-the-limit-is-refused
A *caller* makes one request too many. It is refused.
",
    );
    repo.write(
        PATTERN_VERIFICATION,
        "### Requirement: requests-are-rate-limited
#### Scenario: request-over-the-limit-is-refused
A request beyond the limit of a *caller* is refused.
",
    );
    repo.write(
        "azimuth/capabilities/payouts/creation/intent.md",
        "### Requirement: payout-creation-is-rate-limited\nPattern: rate-limiting\nFill: caller. a partner\n",
    );
    repo.write(
        "azimuth/capabilities/payouts/creation/verification.md",
        "### Requirement: payout-creation-is-rate-limited
Review: required

#### Scenario: request-over-the-limit-is-refused
- Check: create-payout-over-the-limit-is-refused
  Suite: api-tests
",
    );
    repo.write(
        "azimuth/capabilities/payouts/creation/realization.md",
        "### Requirement: payout-creation-is-rate-limited\nUnit: file src/Payouts/CreatePayout.cs, in all\n",
    );
}

/// The sample with the capability `payouts/approval`, its mechanisms, one use of a pattern and the
/// code the roots name, committed.
fn payouts() -> Repo {
    let repo = Repo::sample();
    repo.add_text_suite("api-tests", "");
    repo.replace(PROJECT_FILE, "name = \"api-tests\"\n", "name = \"api-tests\"\nabout = \"The API from its build, on a real Postgres.\"\n");
    write_capability(&repo);
    write_mechanisms(&repo);
    write_pattern(&repo);
    for file in [
        "src/Auth/ApprovalPolicy.cs",
        "src/Approvals/Queue.cs",
        "src/Approvals/rules/Limit.cs",
        "src/Lists/ApprovalList.cs",
        "src/Export/Export.cs",
        "src/Limits/CachedLimits.cs",
        "src/Limits/Fallback.cs",
        "src/Log/ApprovalLog.cs",
        "src/Mail/Queue.cs",
        "src/Payouts/CreatePayout.cs",
    ] {
        repo.write(file, &format!("// {file}\n"));
    }
    repo.write("src/Payouts/ApprovePayout.cs", "class ApprovePayout\n");
    repo.write("src/Payouts/ImportPayouts.cs", "// calls ApprovePayout for each row\n");
    repo.write("src/Payouts/GetPayout.cs", "class GetPayout\n");
    repo.write("docs/notes.txt", "ApprovePayout is the slice of an approval\n");
    repo.write(
        "src/Program.cs",
        "var app = builder.Build();\n    app.UseAuthentication();  \n    appXUseNothing();\napp.UseAuthorization();\n",
    );
    repo.write(APPROVE_TESTS, &marker("finance-approval-is-accepted"));
    repo.write(REFUSE_TESTS, &marker("support-approval-is-refused"));
    repo.write(LIST_TESTS, &marker("approval-appears-in-the-list"));
    repo.write("suites/api-tests/creation.test", &marker("create-payout-over-the-limit-is-refused"));
    repo.commit_all("the payouts product");
    repo
}

/// Adds lines to the entry of the approval, above its `Mechanism:` lines, and commits.
fn add_to_entry(repo: &Repo, lines: &str) {
    repo.replace(REALIZATION, "Mechanism: limit-cache\n", &format!("{lines}Mechanism: limit-cache\n"));
    repo.commit_all("a line in the entry");
}

fn brief_in(repo: &Repo, args: &[&str]) -> Value {
    let mut all = vec!["review", "brief"];
    all.extend_from_slice(args);
    all.push("--json");
    let output = repo.azimuth(&all);
    output.expect_status(0);
    let document = output.json();
    assert_eq!(document["format"], "review-brief-1", "{document:#}");
    document
}

fn brief(repo: &Repo, requirement: &str) -> Value {
    brief_in(repo, &[requirement])
}

fn brief_text(repo: &Repo, requirement: &str) -> String {
    let output = repo.azimuth(&["review", "brief", requirement]);
    output.expect_status(0);
    output.stdout
}

fn part<'a>(document: &'a Value, name: &str) -> &'a Value {
    document["watches"]
        .as_array()
        .and_then(|parts| parts.iter().find(|entry| entry["part"] == name))
        .unwrap_or_else(|| panic!("no part `{name}`: {document:#}"))
}

/// Every object inside a value, the value itself included.
fn objects(value: &Value) -> Vec<&serde_json::Map<String, Value>> {
    match value {
        Value::Object(map) => std::iter::once(map).chain(map.values().flat_map(objects)).collect(),
        Value::Array(items) => items.iter().flat_map(objects).collect(),
        _ => Vec::new(),
    }
}

/// The text of each section of a model file that a part names.
fn sections(repo: &Repo, part: &Value) -> Vec<(String, String)> {
    objects(part)
        .into_iter()
        .filter(|object| object.contains_key("first_line"))
        .map(|object| {
            let file = object["file"].as_str().unwrap_or_else(|| panic!("a section has a file: {part:#}"));
            let first = object["first_line"].as_u64().unwrap_or_default() as usize;
            let last = object["last_line"].as_u64().unwrap_or_default() as usize;
            assert!(first >= 1 && last >= first, "{part:#}");
            let text: Vec<String> = repo.read(file).lines().skip(first - 1).take(last - first + 1).map(str::to_string).collect();
            (file.to_string(), text.join("\n"))
        })
        .collect()
}

/// The text of the sections of one file in a part, which must hold at least one.
fn section_of(repo: &Repo, document: &Value, name: &str, file: &str) -> String {
    let found: Vec<String> = sections(repo, part(document, name))
        .into_iter()
        .filter(|(path, _)| path == file)
        .map(|(_, text)| text)
        .collect();
    assert!(!found.is_empty(), "part `{name}` has no section of {file}: {document:#}");
    found.join("\n")
}

#[track_caller]
fn assert_holds(text: &str, wanted: &[&str], unwanted: &[&str]) {
    for piece in wanted {
        assert!(text.contains(piece), "{piece:?} is missing from:\n{text}");
    }
    for piece in unwanted {
        assert!(!text.contains(piece), "{piece:?} does not belong in:\n{text}");
    }
}

fn files_of(document: &Value, name: &str) -> BTreeSet<String> {
    objects(part(document, name))
        .into_iter()
        .filter_map(|object| object.get("files"))
        .flat_map(strings_of)
        .collect()
}

fn searches(document: &Value) -> Vec<(String, Vec<String>)> {
    objects(part(document, "searches"))
        .into_iter()
        .filter(|object| object.contains_key("search"))
        .map(|object| {
            let search = object["search"].as_str().unwrap_or_default().to_string();
            assert!(object.get("result").is_some_and(Value::is_array), "no `result` list: {document:#}");
            let mut result = strings_of(&object["result"]);
            result.sort();
            (search, result)
        })
        .collect()
}

fn result_of(document: &Value, expression: &str) -> Vec<String> {
    let found = searches(document).into_iter().find(|(search, _)| search.contains(expression));
    assert!(found.is_some(), "no search with {expression:?}: {document:#}");
    found.map(|(_, result)| result).unwrap_or_default()
}

fn list_of(document: &Value, field: &str) -> Vec<String> {
    let items = document[field].as_array().unwrap_or_else(|| panic!("no list `{field}`: {document:#}"));
    items.iter().map(|item| item.as_str().unwrap_or_else(|| panic!("`{field}` holds texts: {document:#}")).to_string()).collect()
}

// behavior-alpha-14-reviews: `azimuth review brief <requirement>` prints what the review of the Requirement watches, the questions of a round and its `Focus:` questions
#[test]
fn the_brief_prints_what_is_watched_the_questions_and_the_focus() {
    let repo = payouts();
    let text = brief_text(&repo, APPROVAL);
    assert_holds(
        &text,
        &[
            &format!("review of {APPROVAL}, round 1"),
            "watches",
            "payouts/approval/intent.md",
            "payouts/approval/realization.md",
            "payouts/approval/verification.md",
            "ApprovalPolicy.cs",
            "approve.test",
            "questions",
            "Focus:",
            FOCUS,
        ],
        &["list.test"],
    );
    for question in CODE_QUESTIONS {
        assert_holds(&text, &[question], &[]);
    }
}

// behavior-alpha-14-reviews: With `--json`, `azimuth review brief` prints one `review-brief-1` document
#[test]
fn the_json_brief_is_one_review_brief_document() {
    let repo = payouts();
    let document = brief(&repo, APPROVAL);
    assert_eq!(document["requirement"], APPROVAL, "{document:#}");
    assert_eq!(document["round"], 1, "{document:#}");
    assert!(document.get("reviewer").is_none(), "{document:#}");
    let mut names: Vec<&str> = document["watches"].as_array().into_iter().flatten().filter_map(|entry| entry["part"].as_str()).collect();
    names.sort_unstable();
    let mut expected = PARTS_OF_A_REVIEW.to_vec();
    expected.sort_unstable();
    assert_eq!(names, expected, "{document:#}");
    for empty in ["resources", "searches", "measuring"] {
        let keys: Vec<&String> = part(&document, empty).as_object().into_iter().flat_map(|map| map.keys()).collect();
        assert_eq!(keys, ["part"], "{document:#}");
    }
    assert_no_null(&document, "review-brief-1");
    let named = brief_in(&repo, &[APPROVAL, "--reviewer", "reviewer-1"]);
    assert_eq!(named["reviewer"], "reviewer-1", "{named:#}");
    assert_eq!(named["round"], 1, "{named:#}");
}

// behavior-alpha-14-reviews: The brief lists the Requirement and its Scenarios in `intent.md`, as raw text
#[test]
fn the_requirement_and_its_scenarios_are_watched_as_text() {
    let repo = payouts();
    let document = brief(&repo, APPROVAL);
    let text = section_of(&repo, &document, "requirement", INTENT);
    assert_holds(
        &text,
        &[
            "### Requirement: payout-is-approved-only-by-finance",
            "Only a person of finance approves a payout.",
            "#### Scenario: finance-approval-is-accepted",
            "#### Scenario: support-approval-is-refused",
            "A support agent approves a payout. It is refused.",
        ],
        &["approvals-are-listed", "payout-is-exported"],
    );
}

// behavior-alpha-14-reviews: The brief lists the Requirement's entry in `realization.md`, as raw text
#[test]
fn the_entry_of_the_requirement_is_watched_as_text() {
    let repo = payouts();
    let document = brief(&repo, APPROVAL);
    let text = section_of(&repo, &document, "entry", REALIZATION);
    assert_holds(&text, &[APPROVAL_ENTRY.trim_end()], &["the approval policy decides", "approvals-are-listed", "ApprovalList"]);
}

// behavior-alpha-14-reviews: The brief lists the shared part of the entry's `realization.md`
#[test]
fn the_shared_part_of_the_entry_file_is_watched() {
    let repo = payouts();
    let document = brief(&repo, APPROVAL);
    let text = section_of(&repo, &document, "shared", REALIZATION);
    assert_holds(&text, &["the approval policy decides every approval", "would drift from the policy"], &["### Requirement:", "Unit:"]);
}

// behavior-alpha-14-reviews: The brief lists the shared part of the `realization.md` of each capability above the Requirement's capability
#[test]
fn the_shared_part_of_each_capability_above_is_watched() {
    let repo = payouts();
    let document = brief(&repo, APPROVAL);
    let text = section_of(&repo, &document, "shared", PAYOUTS_REALIZATION);
    assert_holds(&text, &["every payout keeps its amount in cents"], &[]);
    let whole: String = sections(&repo, part(&document, "shared")).into_iter().map(|(_, text)| text).collect();
    assert_holds(&whole, &[], &["a refund is a new payment"]);
}

// behavior-alpha-14-reviews: For a Requirement of a nested mechanism, the brief lists the shared part of each mechanism above it
#[test]
fn a_nested_mechanism_watches_the_shared_part_of_each_mechanism_above() {
    let repo = payouts();
    let document = brief(&repo, FALLBACK);
    let own = section_of(&repo, &document, "shared", FALLBACK_REALIZATION);
    assert_holds(&own, &["a missing cache reads the database"], &[]);
    let above = section_of(&repo, &document, "shared", CACHE_REALIZATION);
    assert_holds(&above, &["the limits are kept in memory for a minute"], &[]);
}

// behavior-alpha-14-reviews: The brief lists the Requirement's section of `verification.md`, with its Checks, their claims, suites and `Reuse:` lines, and its `Focus:` lines
#[test]
fn the_section_of_verification_is_watched() {
    let repo = payouts();
    let document = brief(&repo, APPROVAL);
    let text = section_of(&repo, &document, "verification", VERIFICATION);
    assert_holds(
        &text,
        &[
            "- Check: finance-approval-is-accepted",
            "- Check: support-approval-is-refused",
            "Through the API, finance approves a payout and reads it approved.",
            "a support agent's approval answers 403",
            "Suite: api-tests",
            "Reuse: never, the approval reads today's date",
            &format!("Focus: {FOCUS}"),
        ],
        &["approval-appears-in-the-list"],
    );
}

// behavior-alpha-14-reviews: The brief lists each file that holds a marker of a Check of the Requirement
#[test]
fn each_file_with_a_marker_of_a_check_is_watched() {
    let repo = payouts();
    let document = brief(&repo, APPROVAL);
    assert_eq!(files_of(&document, "tests"), set_of(&[APPROVE_TESTS, REFUSE_TESTS]), "{document:#}");
}

// behavior-alpha-14-reviews: A test file that holds markers only of other Requirements' Checks is not in the brief
#[test]
fn a_test_file_of_other_checks_only_is_not_watched() {
    let repo = payouts();
    let document = brief(&repo, APPROVAL);
    let all = all_strings(&document);
    for other in [LIST_TESTS, "suites/api-tests/creation.test"] {
        assert!(!all.iter().any(|text| text.contains(other)), "{other}: {document:#}");
    }
    assert!(files_of(&document, "tests").contains(APPROVE_TESTS), "{document:#}");
}

// behavior-alpha-14-reviews: The brief lists the Requirements and Scenarios of each mechanism that a `Mechanism:` line of the entry names
#[test]
fn the_requirements_of_each_named_mechanism_are_watched() {
    let repo = payouts();
    let document = brief(&repo, APPROVAL);
    let cache = section_of(&repo, &document, "mechanisms", CACHE_INTENT);
    assert_holds(&cache, &[CACHED, EXPIRED, &format!("#### Scenario: {CACHED}-is-shown"), &format!("#### Scenario: {EXPIRED}-is-shown")], &[]);
    let log = section_of(&repo, &document, "mechanisms", "azimuth/mechanisms/approval-log/intent.md");
    assert_holds(&log, &["each-approval-is-logged", "#### Scenario: each-approval-is-logged-is-shown"], &[]);
    let whole: String = sections(&repo, part(&document, "mechanisms")).into_iter().map(|(_, text)| text).collect();
    assert_holds(&whole, &[], &["mail-is-sent-later"]);
}

// behavior-alpha-14-reviews: For a use of a pattern, the brief lists the Scenarios and claims that the use takes from the pattern
#[test]
fn a_use_watches_the_scenarios_and_claims_of_its_pattern() {
    let repo = payouts();
    let document = brief(&repo, USE);
    let intent = section_of(&repo, &document, "pattern", PATTERN_INTENT);
    assert_holds(&intent, &["#### Scenario: request-over-the-limit-is-refused", "makes one request too many"], &[]);
    let claims = section_of(&repo, &document, "pattern", PATTERN_VERIFICATION);
    assert_holds(&claims, &["A request beyond the limit of a *caller* is refused."], &[]);
    let other = brief(&repo, APPROVAL);
    assert!(
        !other["watches"].as_array().into_iter().flatten().any(|entry| entry["part"] == "pattern"),
        "{other:#}"
    );
}

// behavior-alpha-14-reviews: In an area with no structure profile, the brief lists under owned code the file that a `Unit: file` line names
#[test]
fn a_file_unit_puts_its_file_into_owned_code() {
    let repo = payouts();
    let document = brief(&repo, APPROVAL);
    let owned = files_of(&document, "owned");
    assert!(owned.contains("src/Auth/ApprovalPolicy.cs"), "{document:#}");
    for other in ["src/Lists/ApprovalList.cs", "src/Payouts/GetPayout.cs", "src/Limits/CachedLimits.cs"] {
        assert!(!owned.contains(other), "{other}: {document:#}");
    }
}

// behavior-alpha-14-reviews: In an area with no structure profile, the brief lists under owned code every file of the folder that a `Unit: folder` line names
#[test]
fn a_folder_unit_puts_every_file_of_the_folder_into_owned_code() {
    let repo = payouts();
    let document = brief(&repo, APPROVAL);
    assert_eq!(
        files_of(&document, "owned"),
        set_of(&["src/Auth/ApprovalPolicy.cs", "src/Approvals/Queue.cs", "src/Approvals/rules/Limit.cs"]),
        "{document:#}"
    );
}

// behavior-alpha-14-reviews: The brief lists the files that a `Unit: file` line in the shared part of a mechanism names, for each Requirement of the mechanism
#[test]
fn a_unit_of_a_mechanisms_shared_part_is_owned_by_each_of_its_requirements() {
    let repo = payouts();
    for requirement in [CACHED, EXPIRED] {
        let document = brief(&repo, requirement);
        assert_eq!(files_of(&document, "owned"), set_of(&["src/Limits/CachedLimits.cs"]), "{document:#}");
    }
}

// behavior-alpha-14-reviews: A `Link:` or `Resource:` line puts no file into owned code
#[test]
fn a_link_or_resource_line_puts_no_file_into_owned_code() {
    let repo = payouts();
    repo.append(PROJECT_FILE, "\n[[component]]\nname = \"desk\"\nareas = [\"all\"]\n");
    add_to_entry(&repo, "Link: route GET /src/Payouts/GetPayout.cs, desk to desk\nResource: table src/Payouts/GetPayout.cs, in all\n");
    let document = brief(&repo, APPROVAL);
    assert_eq!(
        files_of(&document, "owned"),
        set_of(&["src/Auth/ApprovalPolicy.cs", "src/Approvals/Queue.cs", "src/Approvals/rules/Limit.cs"]),
        "{document:#}"
    );
}

// behavior-alpha-14-reviews: For a `Search: text` line the brief lists the files whose lines match the expression, among the files that the glob names
#[test]
fn a_text_search_lists_the_matching_files_among_those_of_the_glob() {
    let repo = payouts();
    add_to_entry(&repo, "Search: text \"Approve[P]ayout\\b\" in src/**\n");
    let document = brief(&repo, APPROVAL);
    assert_eq!(
        result_of(&document, "Approve[P]ayout"),
        ["src/Payouts/ApprovePayout.cs", "src/Payouts/ImportPayouts.cs"],
        "{document:#}"
    );
}

// behavior-alpha-14-reviews: For a `Search: lines` line the brief lists each matching line with its file
#[test]
fn a_lines_search_lists_each_matching_line_with_its_file() {
    let repo = payouts();
    add_to_entry(&repo, "Search: lines \"app\\.Use\" in src/Program.cs\n");
    let document = brief(&repo, APPROVAL);
    assert_eq!(
        result_of(&document, "app\\.Use"),
        ["src/Program.cs: app.UseAuthentication();", "src/Program.cs: app.UseAuthorization();"],
        "{document:#}"
    );
}

/// The payouts workspace whose repository `payouts-cli` holds the areas `cli` and `tools`, with a
/// token in the model repository and in both areas. `lines` become the entry of
/// `payouts-are-listed`.
fn across_repositories(lines: &str) -> Workspace {
    let workspace = Workspace::new();
    workspace.declare_cli_area("tools");
    workspace.mount_in_cli(&[("cli", &["cli", "suites", "azimuth"]), ("tools", &["tools"])]);
    workspace.cli.write("cli/token.txt", "read PAYOUTS_TOKEN here\n");
    workspace.cli.write("tools/token.txt", "PAYOUTS_TOKEN of the tools\n");
    workspace.cli.commit_all("the token is read");
    workspace.model.write("cli/model.txt", "PAYOUTS_TOKEN of the model repository\n");
    workspace.model.write(CHECKOUTS_FILE, &format!("{CODE_REPOSITORY} = \"../{CODE_REPOSITORY}\"\n"));
    workspace.model.write(
        "azimuth/capabilities/payouts/realization.md",
        &format!("### Requirement: payouts-are-listed\nUnit: file api/payouts.txt, in api\n{lines}"),
    );
    workspace.model.replace(
        "azimuth/capabilities/payouts/verification.md",
        "### Requirement: payouts-are-listed\n",
        "### Requirement: payouts-are-listed\nReview: required\n",
    );
    workspace.model.commit_all("the search of the token");
    workspace
}

const LISTING: &str = "payouts-are-listed";

fn ends_of(result: &[String], wanted: &[&str]) -> bool {
    result.len() == wanted.len() && result.iter().zip(wanted).all(|(found, wanted)| found.ends_with(wanted))
}

// behavior-alpha-14-reviews: A `Search: text` line that ends with `, in cli` searches the repository of the area `cli` from its root
#[test]
fn a_text_search_in_an_area_searches_the_repository_of_the_area_from_its_root() {
    let workspace = across_repositories("Search: text \"PAYOUTS_TOKEN\" in cli/**, in cli\n");
    let document = brief(&workspace.model, LISTING);
    let result = result_of(&document, "PAYOUTS_TOKEN");
    assert!(ends_of(&result, &["cli/token.txt"]), "{document:#}");
}

// behavior-alpha-14-reviews: Such a search keeps only the files of the area `cli`, also where its glob matches files of another area
#[test]
fn a_search_in_an_area_keeps_only_the_files_of_that_area() {
    let workspace = across_repositories("Search: text \"PAYOUTS_TOKEN\" in **, in cli\n");
    let document = brief(&workspace.model, LISTING);
    let result = result_of(&document, "PAYOUTS_TOKEN");
    assert!(result.iter().any(|file| file.ends_with("cli/token.txt")), "{document:#}");
    assert!(!result.iter().any(|file| file.contains("tools/") || file.contains("model.txt")), "{document:#}");
}

// behavior-alpha-14-reviews: A `Search: lines` line may end with `, in <area>` too
#[test]
fn a_lines_search_may_name_an_area() {
    let workspace = across_repositories("Search: lines \"PAYOUTS_TOKEN\" in **, in cli\n");
    let document = brief(&workspace.model, LISTING);
    let result = result_of(&document, "PAYOUTS_TOKEN");
    assert!(ends_of(&result, &["cli/token.txt: read PAYOUTS_TOKEN here"]), "{document:#}");
}

// behavior-alpha-14-reviews: A text search without `, in <area>` searches the repository that holds the model, also when the command runs in a code repository
#[test]
fn a_search_without_an_area_searches_the_model_repository_also_from_a_code_repository() {
    let workspace = across_repositories("Search: text \"PAYOUTS_TOKEN\" in cli/**\n");
    let document = brief(&workspace.cli, LISTING);
    let result = result_of(&document, "PAYOUTS_TOKEN");
    assert!(ends_of(&result, &["cli/model.txt"]), "{document:#}");
}

const BAD_SEARCH: &str = "Search: ApprovePayout";

/// The product with a `Search:` line in none of the three forms, and `file:line` of that line.
fn bad_search() -> (Repo, String) {
    let repo = payouts();
    add_to_entry(&repo, &format!("{BAD_SEARCH}\n"));
    let place = format!("{REALIZATION}:{}", repo.line_of(REALIZATION, BAD_SEARCH));
    (repo, place)
}

// behavior-alpha-14-reviews: A `Search:` line in none of the three forms is a reading error: `azimuth review brief` prints the file and the line and ends with status 2
#[test]
fn a_search_line_in_no_form_is_a_reading_error_of_the_brief() {
    let (repo, place) = bad_search();
    let output = repo.azimuth(&["review", "brief", APPROVAL]);
    output.expect_status(2);
    assert_holds(&output.text(), &[&place], &[]);
}

fn errors_of(repo: &Repo, args: &[&str]) -> Vec<Value> {
    let output = repo.azimuth(args);
    output.expect_status(2);
    let document = output.json();
    assert_eq!(document["format"], "error-1", "{document:#}");
    document["errors"].as_array().cloned().unwrap_or_default()
}

// behavior-alpha-14-reviews: `azimuth status` and `azimuth lint` stop on that line with the same message
#[test]
fn status_and_lint_stop_on_the_search_line_with_the_same_message() {
    let (repo, _) = bad_search();
    let line = repo.line_of(REALIZATION, BAD_SEARCH);
    let status = errors_of(&repo, &["status", "--json"]);
    assert_eq!(status.len(), 1, "{status:#?}");
    assert_eq!(status[0]["file"], REALIZATION, "{status:#?}");
    assert_eq!(status[0]["line"], line, "{status:#?}");
    assert_eq!(errors_of(&repo, &["lint", "--json"]), status);
    assert_eq!(errors_of(&repo, &["review", "brief", APPROVAL, "--json"]), status);
}

// behavior-alpha-14-reviews: A search whose expression matches no line gives an empty result and no error
#[test]
fn a_search_that_matches_nothing_gives_an_empty_result() {
    let repo = payouts();
    add_to_entry(&repo, "Search: lines \"NothingSaysThis\" in src/**\nSearch: text \"NorThis\" in src/**\n");
    let document = brief(&repo, APPROVAL);
    assert!(result_of(&document, "NothingSaysThis").is_empty(), "{document:#}");
    assert!(result_of(&document, "NorThis").is_empty(), "{document:#}");
}

// behavior-alpha-14-reviews: The brief lists the four questions of the code part
#[test]
fn the_brief_lists_the_four_questions_of_the_code_part() {
    let repo = payouts();
    let document = brief(&repo, APPROVAL);
    let questions = list_of(&document, "questions");
    assert_eq!(questions.len(), 5, "{document:#}");
    let code: Vec<&String> = questions.iter().filter(|question| CODE_QUESTIONS.contains(&question.as_str())).collect();
    assert_eq!(code.len(), 4, "{document:#}");
}

// behavior-alpha-14-reviews: The four questions are "Are the roots complete?", "Does the code follow each choice?", "Does the code do anything the Requirement does not ask for?" and "Does the code do what each Scenario says?"
#[test]
fn the_four_questions_are_worded_as_the_design_words_them() {
    let repo = payouts();
    let document = brief(&repo, APPROVAL);
    let questions = list_of(&document, "questions");
    assert_eq!(questions.iter().take(4).map(String::as_str).collect::<Vec<_>>(), CODE_QUESTIONS, "{document:#}");
}

// behavior-alpha-14-reviews: The brief asks the fourth question also for a Requirement whose Scenarios have no Check
#[test]
fn the_scenario_question_is_asked_also_without_checks() {
    let repo = payouts();
    let document = brief(&repo, EXPORTED);
    assert!(files_of(&document, "tests").is_empty(), "{document:#}");
    assert!(list_of(&document, "questions").iter().any(|question| question == CODE_QUESTIONS[3]), "{document:#}");
}

// behavior-alpha-14-reviews: The brief lists the question of the Checks part, whether the Checks, their controls and their Challenges are adequate for the Requirement
#[test]
fn the_brief_lists_the_question_of_the_checks_part() {
    let repo = payouts();
    let document = brief(&repo, APPROVAL);
    let questions = list_of(&document, "questions");
    let checks = questions.last().cloned().unwrap_or_default();
    assert_holds(&checks, &["Checks", "controls", "Challenges", "adequate", "Requirement"], &[]);
}

// behavior-alpha-14-reviews: The brief lists the question of a `Focus:` line after the five questions
#[test]
fn a_focus_question_stands_after_the_five_questions() {
    let repo = payouts();
    let document = brief(&repo, APPROVAL);
    assert_eq!(list_of(&document, "focus"), [FOCUS], "{document:#}");
    assert!(!list_of(&document, "questions").iter().any(|question| question.contains(FOCUS)), "{document:#}");
    let text = brief_text(&repo, APPROVAL);
    let focus = text.find(FOCUS).unwrap_or_else(|| panic!("no focus question:\n{text}"));
    for question in list_of(&document, "questions") {
        let at = text.find(&question).unwrap_or_else(|| panic!("{question:?} is missing:\n{text}"));
        assert!(at < focus, "{question:?} stands after the Focus question:\n{text}");
    }
}

// behavior-alpha-14-reviews: With two `Focus:` lines the brief lists two questions
#[test]
fn two_focus_lines_give_two_questions() {
    let repo = payouts();
    repo.replace(VERIFICATION, &format!("Focus: {FOCUS}\n"), &format!("Focus: {FOCUS}\nFocus: {SECOND_FOCUS}\n"));
    repo.commit_all("a second question");
    let document = brief(&repo, APPROVAL);
    let mut focus = list_of(&document, "focus");
    focus.sort();
    let mut expected = vec![FOCUS, SECOND_FOCUS];
    expected.sort_unstable();
    assert_eq!(focus, expected, "{document:#}");
}

// behavior-alpha-14-reviews: A `Focus:` question is listed as well as the five questions, never in place of one
#[test]
fn a_focus_question_replaces_none_of_the_five() {
    let repo = payouts();
    let with = brief(&repo, APPROVAL);
    let without = brief(&repo, LISTED);
    assert!(list_of(&without, "focus").is_empty(), "{without:#}");
    assert_eq!(list_of(&without, "questions").len(), 5, "{without:#}");
    assert_eq!(list_of(&with, "questions"), list_of(&without, "questions"), "{with:#}");
    assert_eq!(list_of(&with, "focus"), [FOCUS], "{with:#}");
}

// behavior-alpha-14-reviews: `azimuth review brief` takes the id of a Requirement of a mechanism
#[test]
fn the_brief_takes_the_id_of_a_requirement_of_a_mechanism() {
    let repo = payouts();
    let document = brief(&repo, CACHED);
    assert_eq!(document["requirement"], CACHED, "{document:#}");
    let text = section_of(&repo, &document, "requirement", CACHE_INTENT);
    assert_holds(&text, &[&format!("### Requirement: {CACHED}")], &[EXPIRED]);
}

/// A project with the area `api`, which has no structure profile, and the area `website`, whose
/// graph builder fails.
fn beside_a_failing_builder() -> Repo {
    let repo = Repo::in_new_folder("payouts", "main");
    let mut project = format!("cli = \"{}\"\n\n[[repository]]\nname = \"payouts\"\ntarget = \"main\"\n", cli_version());
    let mut repository = "model_repository = \"payouts\"\nname = \"payouts\"\n".to_string();
    for area in ["api", "website"] {
        project.push_str(&format!("\n[[area]]\nname = \"{area}\"\nrepository = \"payouts\"\n\n[[component]]\nname = \"{area}\"\nareas = [\"{area}\"]\n"));
        repository.push_str(&format!("\n[[area]]\nname = \"{area}\"\nmounts = [\"{area}\"]\n"));
        repo.write(&format!("{area}/readme.txt"), "the code of the area\n");
    }
    repository.push_str("profile = \"azimuth/structure/website.toml\"\n");
    repo.write("azimuth/structure/website.toml", &format!("{}\n{GRAPH_KINDS}", graph_builder_table("--fail broken")));
    repo.write(PROJECT_FILE, &project);
    repo.write(REPOSITORY_FILE, &repository);
    repo.write("azimuth/capabilities/payouts/intent.md", "### Requirement: payouts-are-kept\nA payout is kept.\nReason: money is traced.\n");
    repo.write("azimuth/capabilities/payouts/verification.md", "Review: required\n");
    repo.write("azimuth/capabilities/payouts/realization.md", "### Requirement: payouts-are-kept\nUnit: file api/readme.txt, in api\n");
    repo.commit_all("payouts beside a website");
    repo
}

// behavior-alpha-14-reviews: The brief of a Requirement whose areas have no structure profile starts no graph builder and needs none
#[test]
fn a_brief_over_areas_with_no_profile_starts_no_graph_builder() {
    let repo = beside_a_failing_builder();
    repo.azimuth(&["structure", "units"]).expect_status(2);
    assert!(!repo.graph_builder_starts().is_empty(), "the builder of the fixture is live");
    repo.clear_log();
    let document = brief(&repo, "payouts-are-kept");
    assert_eq!(files_of(&document, "owned"), set_of(&["api/readme.txt"]), "{document:#}");
    assert!(repo.graph_builder_starts().is_empty(), "{:#?}", repo.graph_builder_starts());
}

// behavior-alpha-14-reviews: On a reading error `azimuth review brief` prints the error, prints no brief and ends with status 2
#[test]
fn a_reading_error_prints_no_brief() {
    let repo = payouts();
    repo.replace(REALIZATION, "Mechanism: limit-cache\n", "Suite: api-tests\nMechanism: limit-cache\n");
    let place = format!("{REALIZATION}:{}", repo.line_of(REALIZATION, "Suite: api-tests"));
    let output = repo.azimuth(&["review", "brief", APPROVAL]);
    output.expect_status(2);
    assert_holds(&output.text(), &[&place], &["review of ", "questions"]);
    let errors = errors_of(&repo, &["review", "brief", APPROVAL, "--json"]);
    assert!(errors.iter().any(|error| error["file"] == REALIZATION), "{errors:#?}");
}
