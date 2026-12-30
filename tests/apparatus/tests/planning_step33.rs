//! Step 33 of docs/increments/alpha-14-planning.md: the order in which `azimuth run` runs the owed
//! Checks. The builder is `test-graph-builder`, which prints the document a test wrote.
//!
//! The order is read from what the adapter was asked, launch by launch. Each test keeps every Check
//! by one run, changes files and runs again. The Checks are declared, and their ids sort, against
//! the order that is expected, and where the rank does not turn on duration the Check expected
//! first takes the longest, so that no simpler order gives the expected one.

use azimuth_tests::*;
use serde_json::Value;

const APPROVAL: &str = "approval-is-recorded";
const CANCEL: &str = "cancel-is-recorded";
const REFUND: &str = "refund-is-recorded";
const SENDING: &str = "sending-is-recorded";
/// Its test reaches nothing and its id sorts first, so the floor of its suite lands on it.
const FLOOR: &str = "a-api-answers";

const UNIT_TEXT: &str = "first line\nsecond line\nthird line\n";

const APPROVE_SLICE: &str = "api/Payouts/ApprovePayout.txt";
const CANCEL_SLICE: &str = "api/Payouts/CancelPayout.txt";
const APPROVAL_POLICY: &str = "api/Policies/ApprovalPolicy.txt";
const REFUND_POLICY: &str = "api/Policies/RefundPolicy.txt";
const LEDGER: &str = "api/Shared/PayoutLedger.txt";
const EXPORT: &str = "api/Shared/PayoutExport.txt";
const MIDDLEWARE: &str = "api/Root/AuthMiddleware.txt";

const KINDS: [(&str, &str, &str); 5] = [
    ("slice", "Payouts", "operation"),
    ("policy", "Policies", "private"),
    ("shared", "Shared", "shared"),
    ("root", "Root", "global"),
    ("test", "tests", "test"),
];

/// Each unit with its area and kind.
const UNITS: [(&str, &str, &str); 9] = [
    ("api", "slice", "ApprovePayout"),
    ("api", "slice", "CancelPayout"),
    ("api", "slice", "RefundPayout"),
    ("api", "policy", "ApprovalPolicy"),
    ("api", "policy", "RefundPolicy"),
    ("api", "shared", "PayoutLedger"),
    ("api", "shared", "PayoutExport"),
    ("api", "root", "AuthMiddleware"),
    ("worker", "slice", "SendPayouts"),
];

/// Who uses what among the units of `api`.
const REFERENCES: [(&str, &str); 3] = [
    ("ApprovePayout", "ApprovalPolicy"),
    ("RefundPayout", "RefundPolicy"),
    ("CancelPayout", "PayoutLedger"),
];

/// A Check and its tests, one for each duration, each in its own file.
struct Case {
    check: &'static str,
    area: &'static str,
    reaches: Option<&'static str>,
    durations: &'static [u64],
}

fn case(check: &'static str, reaches: &'static str, durations: &'static [u64]) -> Case {
    Case { check, area: "api", reaches: Some(reaches), durations }
}

fn approval(durations: &'static [u64]) -> Case {
    case(APPROVAL, "ApprovePayout", durations)
}

fn cancel(durations: &'static [u64]) -> Case {
    case(CANCEL, "CancelPayout", durations)
}

fn refund(durations: &'static [u64]) -> Case {
    case(REFUND, "RefundPayout", durations)
}

fn sending(durations: &'static [u64]) -> Case {
    Case { check: SENDING, area: "worker", reaches: Some("SendPayouts"), durations }
}

fn floor_case() -> Case {
    Case { check: FLOOR, area: "api", reaches: None, durations: &[1] }
}

fn test_name(check: &str, index: usize) -> String {
    format!("{}_{index}", check.replace('-', "_"))
}

fn test_file(case: &Case, index: usize) -> String {
    format!("{}/tests/{}.txt", case.area, test_name(case.check, index))
}

fn test_text(check: &str, index: usize, duration: u64) -> String {
    format!("test: {}\n# Check: {check}\nduration: {duration}\noutcome: passed\n", test_name(check, index))
}

fn file_of(area: &str, kind: &str, name: &str) -> String {
    let folder = KINDS.iter().find(|(known, ..)| *known == kind).expect("a kind").1;
    format!("{area}/{folder}/{name}.txt")
}

fn document(area: &str, cases: &[Case]) -> Value {
    let mut units = Vec::new();
    let mut references = Vec::new();
    for (_, kind, name) in UNITS.iter().filter(|(of, ..)| *of == area) {
        let role = KINDS.iter().find(|(known, ..)| known == kind).expect("a kind").2;
        let file = file_of(area, kind, name);
        units.push(json!({ "name": name, "kind": kind, "role": role,
            "files": [{ "file": file, "first_line": 1, "last_line": 3 }] }));
        for (_, to) in REFERENCES.iter().filter(|(from, _)| from == name) {
            references.push(json!({ "from": name, "to": to, "member": "Run", "file": file, "line": 2 }));
        }
    }
    let mut tests = Vec::new();
    for case in cases.iter().filter(|case| case.area == area) {
        for index in 0..case.durations.len() {
            let name = test_name(case.check, index);
            let file = test_file(case, index);
            units.push(json!({ "name": name, "kind": "test", "role": "test",
                "files": [{ "file": file, "first_line": 1, "last_line": 4 }] }));
            let mut own = Vec::new();
            if let Some(used) = case.reaches {
                own.push(json!({ "to": used, "member": "Run" }));
                references.push(json!({ "from": name, "to": used, "member": "Run", "file": file, "line": 2 }));
            }
            tests.push(json!({ "unit": name, "file": file, "first_line": 1, "last_line": 4,
                "references": own, "needs": [], "unread": [] }));
        }
    }
    graph_document(json!({
        "units": units,
        "references": references,
        "needs": [],
        "offers": [],
        "tests": tests,
        "unread": [],
        "unclaimed": [],
        "unreadable": [],
    }))
}

/// The components `api` and `worker`, each with a managed area and a suite, `api-tests` before
/// `worker-tests`. Committed, and no Check has run.
fn payouts(cases: &[Case]) -> Repo {
    let repo = Repo::in_new_folder("payouts", "main");
    let mut project = format!("cli = \"{}\"\n\n[[repository]]\nname = \"payouts\"\ntarget = \"main\"\n", cli_version());
    project.push_str("\n[[area]]\nname = \"model\"\nrepository = \"payouts\"\n");
    let mut repository = "model_repository = \"payouts\"\nname = \"payouts\"\n\n[[area]]\nname = \"model\"\nmounts = [\"azimuth\"]\n".to_string();
    for area in ["api", "worker"] {
        project.push_str(&format!("\n[[component]]\nname = \"{area}\"\nareas = [\"{area}\"]\n"));
        project.push_str(&format!("\n[[area]]\nname = \"{area}\"\nrepository = \"payouts\"\n"));
        project.push_str(&format!(
            "\n[[suite]]\nname = \"{area}-tests\"\narea = \"{area}\"\npath = \"{area}/tests\"\nadapter = \"text-suite-adapter\"\nmarker = \"# Check: <id>\"\nneeds = []\nstarts = [\"{area}\"]\nloads = []\n"
        ));
        repository.push_str(&format!(
            "\n[[area]]\nname = \"{area}\"\nmounts = [\"{area}\"]\nprofile = \"azimuth/structure/{area}.toml\"\n"
        ));
        for (_, kind, name) in UNITS.iter().filter(|(of, ..)| *of == area) {
            repo.write(&file_of(area, kind, name), UNIT_TEXT);
        }
        let graph = repo.beside(&format!("{area}.json"));
        let kinds: String = KINDS
            .iter()
            .map(|(kind, folder, role)| {
                format!("\n[[kind]]\nname = \"{kind}\"\nrole = \"{role}\"\nmatch = {{ path = \"**/{folder}/{{Name}}.txt\" }}\nunit_name = \"{{Name}}\"\n")
            })
            .collect();
        repo.write(
            &format!("azimuth/structure/{area}.toml"),
            &format!("managed = [\"{area}\"]\n\n{}{kinds}", graph_builder_table(&format!("--document {}", graph.display()))),
        );
        repo.write_graph(&format!("{area}.json"), &document(area, cases));
    }
    repo.write("api/notes.txt", UNIT_TEXT);
    let mut intent = "# Payouts\n\nMoney that a seller is owed.\n\n### Requirement: payouts-are-handled\nThe product handles a payout.\nReason: a seller waits for the money.\n".to_string();
    let mut verification = "### Requirement: payouts-are-handled\n".to_string();
    for case in cases {
        let check = case.check;
        for (index, duration) in case.durations.iter().enumerate() {
            repo.write(&test_file(case, index), &test_text(check, index, *duration));
        }
        intent.push_str(&format!("\n#### Scenario: {check}\nA payout is asked for.\nThe product answers.\n"));
        verification.push_str(&format!(
            "#### Scenario: {check}\n- Check: {check}\n  Suite: {}-tests\n  The product answers for {check}.\n\n",
            case.area
        ));
    }
    repo.write("azimuth/capabilities/payouts/intent.md", &intent);
    repo.write("azimuth/capabilities/payouts/verification.md", &verification);
    repo.write(PROJECT_FILE, &project);
    repo.write(REPOSITORY_FILE, &repository);
    repo.write(".azimuth/.gitignore", "*\n");
    repo.commit_all("the payouts product");
    repo
}

/// The repository with a verified pass for every Check.
fn kept(cases: &[Case]) -> Repo {
    let repo = payouts(cases);
    repo.run_json(&[], 0);
    repo
}

/// A change of a file that holds the text of a unit.
fn edit(repo: &Repo, file: &str) {
    repo.replace(file, "second line", "another second line");
}

fn change_test(repo: &Repo, check: &str) {
    repo.append(&format!("api/tests/{}.txt", test_name(check, 0)), "# one more line\n");
}

fn change_claim(repo: &Repo, check: &str) {
    repo.replace(
        "azimuth/capabilities/payouts/verification.md",
        &format!("The product answers for {check}."),
        &format!("The product answers in time for {check}."),
    );
}

/// Stores a failing result for the Check on the current tree.
fn fail(repo: &Repo, check: &str) {
    // The adapter knows a test by its file and its name.
    let test = test_name(check, 0);
    let output = repo.azimuth_with_env(&["check", "run", check], &[("TEXT_ADAPTER_FAIL", &format!("{test}.{test}"))]);
    output.expect_status(1);
}

fn forget_results(repo: &Repo, check: &str) {
    let results = repo.results_of(check);
    assert!(!results.is_empty(), "no result of `{check}` to remove");
    for (path, _) in results {
        std::fs::remove_file(path).expect("a result can be removed");
    }
}

/// Makes the stored result of the Check differ from the current one in that part alone.
fn age_part(repo: &Repo, check: &str, part: &str) {
    fn other(digest: &str) -> String {
        let (scheme, hex) = digest.split_once(':').expect("a digest names its scheme");
        format!("{scheme}:{}", "0".repeat(hex.len()))
    }
    repo.rewrite_records(|record| {
        if record["subjects"][0]["name"] != check {
            return;
        }
        let stored = record["body"]["parts"][part].as_str().unwrap_or_else(|| panic!("no part `{part}`: {record:#}")).to_string();
        record["body"]["parts"][part] = other(&stored).into();
        let fingerprint = record["body"]["fingerprint"].as_str().expect("a fingerprint").to_string();
        record["body"]["fingerprint"] = other(&fingerprint).into();
    });
    let changed = repo.check_show(check)["parts_changed"].clone();
    assert_eq!(changed, json!([part]), "the fixture ages one part");
}

/// Runs the local lane, and gives the Checks in the order the adapter was asked for them.
fn run_order(repo: &Repo) -> Vec<String> {
    repo.clear_log();
    repo.run_json(&[], 0);
    repo.adapter_runs().iter().flat_map(|entry| strings_of(&entry["request"]["checks"])).collect()
}

// Checks that failed last time

// behavior-alpha-14-planning: `azimuth run` ranks a Check whose last result failed before every other owed Check
#[test]
fn a_failed_check_runs_before_changed_operations_and_global_edits() {
    let repo = kept(&[approval(&[1]), cancel(&[2]), refund(&[90])]);
    fail(&repo, REFUND);
    edit(&repo, MIDDLEWARE);
    edit(&repo, CANCEL_SLICE);
    assert_eq!(run_order(&repo), [REFUND, CANCEL, APPROVAL]);
}

// behavior-alpha-14-planning: `azimuth run` ranks a Check whose last result failed before every other owed Check
#[test]
fn a_failed_check_runs_before_a_check_that_never_ran() {
    let repo = kept(&[approval(&[1]), refund(&[90])]);
    fail(&repo, REFUND);
    edit(&repo, MIDDLEWARE);
    forget_results(&repo, APPROVAL);
    assert_eq!(run_order(&repo), [REFUND, APPROVAL]);
}

// behavior-alpha-14-planning: `azimuth run` ranks a Check whose last result failed before every other owed Check
#[test]
fn a_check_that_passed_after_it_failed_is_not_ranked_as_failed() {
    let repo = kept(&[approval(&[1]), cancel(&[90])]);
    fail(&repo, APPROVAL);
    edit(&repo, MIDDLEWARE);
    repo.azimuth(&["check", "run", APPROVAL]).expect_status(0);
    repo.replace(MIDDLEWARE, "another second line", "a later second line");
    edit(&repo, CANCEL_SLICE);
    assert_eq!(run_order(&repo), [CANCEL, APPROVAL]);
}

// behavior-alpha-14-planning: `azimuth run` ranks a Check whose last result failed before every other owed Check
#[test]
fn the_launch_of_a_failed_check_starts_before_the_launch_of_another_suite() {
    let repo = kept(&[approval(&[1]), sending(&[90])]);
    fail(&repo, SENDING);
    edit(&repo, APPROVE_SLICE);
    edit(&repo, "worker/Payouts/SendPayouts.txt");
    assert_eq!(run_order(&repo), [SENDING, APPROVAL]);
}

// Its own operation or test

// behavior-alpha-14-planning: It ranks a Check whose own operation or test changed next
#[test]
fn a_changed_operation_runs_before_a_changed_helper() {
    let repo = kept(&[approval(&[1]), cancel(&[90])]);
    edit(&repo, APPROVAL_POLICY);
    edit(&repo, CANCEL_SLICE);
    assert_eq!(run_order(&repo), [CANCEL, APPROVAL]);
}

// behavior-alpha-14-planning: It ranks a Check whose own operation or test changed next
#[test]
fn a_changed_test_runs_before_a_changed_helper() {
    let repo = kept(&[approval(&[1]), cancel(&[90])]);
    edit(&repo, APPROVAL_POLICY);
    change_test(&repo, CANCEL);
    assert_eq!(run_order(&repo), [CANCEL, APPROVAL]);
}

// behavior-alpha-14-planning: It ranks a Check whose own operation or test changed next
#[test]
fn a_check_with_a_changed_operation_and_helper_ranks_by_the_operation() {
    let repo = kept(&[approval(&[1]), cancel(&[90])]);
    edit(&repo, APPROVAL_POLICY);
    edit(&repo, CANCEL_SLICE);
    edit(&repo, LEDGER);
    assert_eq!(run_order(&repo), [CANCEL, APPROVAL]);
}

// behavior-alpha-14-planning: A Check whose claim changed ranks with the Checks whose own operation or test changed
#[test]
fn a_changed_claim_runs_before_a_changed_helper() {
    let repo = kept(&[approval(&[1]), cancel(&[90])]);
    edit(&repo, APPROVAL_POLICY);
    change_claim(&repo, CANCEL);
    assert_eq!(run_order(&repo), [CANCEL, APPROVAL]);
}

// behavior-alpha-14-planning: A Check whose claim changed ranks with the Checks whose own operation or test changed
#[test]
fn a_changed_claim_and_a_changed_operation_stand_in_one_group() {
    let repo = kept(&[approval(&[90]), cancel(&[2]), refund(&[1])]);
    edit(&repo, APPROVE_SLICE);
    change_claim(&repo, CANCEL);
    edit(&repo, REFUND_POLICY);
    assert_eq!(run_order(&repo), [CANCEL, APPROVAL, REFUND]);
}

// A referenced helper

// behavior-alpha-14-planning: It ranks a Check whose referenced helper changed after those
#[test]
fn a_changed_helper_runs_after_a_changed_operation_and_before_a_global_edit() {
    let repo = kept(&[approval(&[1]), cancel(&[50]), refund(&[90])]);
    edit(&repo, MIDDLEWARE);
    edit(&repo, "api/Payouts/RefundPayout.txt");
    edit(&repo, LEDGER);
    assert_eq!(run_order(&repo), [REFUND, CANCEL, APPROVAL]);
}

// behavior-alpha-14-planning: A Check whose changed shared unit it references ranks in the third group
#[test]
fn a_referenced_shared_unit_ranks_before_a_global_edit_alone() {
    let repo = kept(&[approval(&[1]), cancel(&[90])]);
    edit(&repo, MIDDLEWARE);
    edit(&repo, LEDGER);
    assert_eq!(run_order(&repo), [CANCEL, APPROVAL]);
}

// Global code and the rest

// behavior-alpha-14-planning: It ranks a Check touched only through global or shared units last
#[test]
fn a_check_touched_only_by_global_code_runs_after_one_with_a_changed_policy() {
    let repo = kept(&[approval(&[1]), refund(&[90])]);
    edit(&repo, MIDDLEWARE);
    edit(&repo, REFUND_POLICY);
    assert_eq!(run_order(&repo), [REFUND, APPROVAL]);
}

// behavior-alpha-14-planning: A Check whose only changed parts are global, other, floor, environment or method ranks last
#[test]
fn a_file_in_no_unit_ranks_after_a_changed_helper() {
    let repo = kept(&[approval(&[1]), refund(&[90])]);
    edit(&repo, "api/notes.txt");
    edit(&repo, REFUND_POLICY);
    assert_eq!(run_order(&repo), [REFUND, APPROVAL]);
}

// behavior-alpha-14-planning: A Check whose only changed parts are global, other, floor, environment or method ranks last
#[test]
fn the_floor_ranks_after_a_changed_helper() {
    let repo = kept(&[floor_case(), refund(&[90])]);
    edit(&repo, EXPORT);
    edit(&repo, REFUND_POLICY);
    assert_eq!(run_order(&repo), [REFUND, FLOOR]);
}

// behavior-alpha-14-planning: A Check whose only changed parts are global, other, floor, environment or method ranks last
#[test]
fn a_changed_environment_ranks_after_a_changed_helper() {
    let repo = kept(&[approval(&[1]), refund(&[90])]);
    age_part(&repo, APPROVAL, "environment");
    edit(&repo, REFUND_POLICY);
    assert_eq!(run_order(&repo), [REFUND, APPROVAL]);
}

// behavior-alpha-14-planning: A Check whose only changed parts are global, other, floor, environment or method ranks last
#[test]
fn a_changed_method_ranks_after_a_changed_helper() {
    let repo = kept(&[approval(&[1]), refund(&[90])]);
    age_part(&repo, APPROVAL, "method");
    edit(&repo, REFUND_POLICY);
    assert_eq!(run_order(&repo), [REFUND, APPROVAL]);
}

// Inside a group

// behavior-alpha-14-planning: Inside a group, a Check that never ran comes first
#[test]
fn a_check_that_never_ran_comes_before_a_quick_one_of_its_group() {
    let repo = kept(&[approval(&[1]), cancel(&[90])]);
    change_test(&repo, APPROVAL);
    forget_results(&repo, CANCEL);
    assert_eq!(run_order(&repo), [CANCEL, APPROVAL]);
}

// behavior-alpha-14-planning: A Check with no result ranks in the second group, before the Checks of that group that ran
#[test]
fn a_check_with_no_result_ranks_after_a_failed_one_and_before_the_rest_of_the_second_group() {
    let repo = kept(&[approval(&[1]), cancel(&[2]), refund(&[90]), sending(&[1])]);
    fail(&repo, REFUND);
    edit(&repo, MIDDLEWARE);
    edit(&repo, APPROVE_SLICE);
    forget_results(&repo, CANCEL);
    assert_eq!(run_order(&repo), [REFUND, CANCEL, APPROVAL]);
}

// behavior-alpha-14-planning: A Check with no result ranks in the second group, before the Checks of that group that ran
#[test]
fn a_check_with_no_result_ranks_before_a_changed_helper() {
    let repo = kept(&[approval(&[1]), cancel(&[90])]);
    edit(&repo, APPROVAL_POLICY);
    forget_results(&repo, CANCEL);
    assert_eq!(run_order(&repo), [CANCEL, APPROVAL]);
}

// behavior-alpha-14-planning: Among the Checks of a group that ran, the one whose tests took the shortest time comes first
#[test]
fn the_quicker_check_of_a_group_comes_first() {
    let repo = kept(&[approval(&[90]), cancel(&[50]), refund(&[10])]);
    edit(&repo, MIDDLEWARE);
    assert_eq!(run_order(&repo), [REFUND, CANCEL, APPROVAL]);
}

// behavior-alpha-14-planning: Among the Checks of a group that ran, the one whose tests took the shortest time comes first
#[test]
fn the_time_of_a_check_is_the_sum_of_its_tests() {
    let repo = kept(&[approval(&[30, 30]), cancel(&[50])]);
    edit(&repo, MIDDLEWARE);
    assert_eq!(run_order(&repo), [CANCEL, APPROVAL]);
}

// behavior-alpha-14-planning: Among the Checks of a group that ran, the one whose tests took the shortest time comes first
#[test]
fn the_time_of_a_check_is_that_of_its_latest_result() {
    let repo = kept(&[approval(&[10]), cancel(&[50])]);
    repo.replace(&format!("api/tests/{}.txt", test_name(APPROVAL, 0)), "duration: 10", "duration: 90");
    repo.azimuth(&["check", "run", APPROVAL]).expect_status(0);
    edit(&repo, MIDDLEWARE);
    assert_eq!(run_order(&repo), [CANCEL, APPROVAL]);
}

// behavior-alpha-14-planning: Between two Checks of equal time, the id that sorts first comes first
#[test]
fn equal_times_are_ordered_by_id() {
    let repo = kept(&[refund(&[20]), cancel(&[20]), approval(&[20])]);
    edit(&repo, MIDDLEWARE);
    assert_eq!(run_order(&repo), [APPROVAL, CANCEL, REFUND]);
}

// Order only

// behavior-alpha-14-planning: Ranking changes the order only: the same Checks run, and none is kept by it
#[test]
fn guard_every_owed_check_runs_and_a_kept_one_does_not() {
    let repo = kept(&[approval(&[90]), cancel(&[1]), refund(&[50])]);
    edit(&repo, APPROVAL_POLICY);
    edit(&repo, CANCEL_SLICE);
    repo.clear_log();
    let document = repo.run_json(&[], 0);
    let states = checks_by_id(&document);
    let got: Vec<&str> = [APPROVAL, CANCEL, REFUND].iter().map(|check| states[*check]["state"].as_str().expect("a state")).collect();
    let asked: Vec<String> = repo.requested_checks().into_iter().collect();
    assert_eq!((got, asked), (vec!["passed", "passed", "kept"], vec![APPROVAL.to_string(), CANCEL.to_string()]), "{document:#}");
}
