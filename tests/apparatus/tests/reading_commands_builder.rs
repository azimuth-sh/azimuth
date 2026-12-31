//! Step 31 of docs/increments/alpha-14-planning.md: the reading commands and lint run the graph
//! builders. The builder is `test-graph-builder`, which prints the document a test wrote. A test
//! that needs a builder that fails later removes that document, and the builder ends with a failure.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

use azimuth_tests::*;
use serde_json::Value;

const APPROVES: &str = "approves-a-pending-payout";
const REFUNDS: &str = "refunds-a-paid-payout";
/// Sorts first and uses nothing, so it is the floor Check of `api-tests`.
const GUARD: &str = "a-api-answers";
const REQUIREMENT: &str = "payouts-are-safe";

const PROFILE: &str = "azimuth/structure/api.toml";
const APPROVE_SLICE: &str = "api/slices/ApprovePayout.txt";
const REFUND_SLICE: &str = "api/slices/RefundPayout.txt";
/// Apparatus of the tests that stands outside `api/tests`, the folder of the suite.
const CLIENT: &str = "api/harness/PayoutsClient.txt";

const READING_API: &str = "reading the code of area api";

const KINDS: [(&str, &str, &str, &str); 3] = [
    ("slice", "slices", "operation", "txt"),
    ("harness", "harness", "apparatus", "txt"),
    ("test", "tests", "test", "test"),
];

// The repository

fn text_of_nine_lines(name: &str) -> String {
    (1..=9).map(|line| format!("{name}, line {line}\n")).collect()
}

fn unit(name: &str, kind: &str, file: &str, lines: u64) -> Value {
    let role = KINDS.iter().find(|(known, ..)| *known == kind).expect("the kind").2;
    json!({ "name": name, "kind": kind, "role": role, "files": [{ "file": file, "first_line": 1, "last_line": lines }] })
}

fn api_document() -> Value {
    let mut units = vec![unit("PayoutsClient", "harness", CLIENT, 9)];
    let mut offers = Vec::new();
    for (name, file, action) in [("ApprovePayout", APPROVE_SLICE, "approve"), ("RefundPayout", REFUND_SLICE, "refund")] {
        units.push(unit(name, "slice", file, 9));
        offers.push(json!({ "unit": name, "kind": "route", "address": format!("POST /api/payouts/{{id}}/{action}"), "file": file, "line": 4 }));
    }
    let mut needs = Vec::new();
    let mut tests = Vec::new();
    let mut references = Vec::new();
    for (name, action, client) in [("ApiAnswers", None, false), ("ApproveTests", Some("approve"), true), ("RefundTests", Some("refund"), false)] {
        let file = format!("api/tests/{name}.test");
        units.push(unit(name, "test", &file, 3));
        let mut test_needs = Vec::new();
        let mut test_references = Vec::new();
        if let Some(action) = action {
            let address = format!("api: POST /api/payouts/{{id}}/{action}");
            needs.push(json!({ "unit": name, "kind": "route", "address": address, "file": file, "line": 2 }));
            test_needs.push(address);
        }
        if client {
            references.push(json!({ "from": name, "to": "PayoutsClient", "member": "Run", "file": file, "line": 2 }));
            test_references.push(json!({ "to": "PayoutsClient", "member": "Run" }));
        }
        tests.push(json!({ "unit": name, "file": file, "first_line": 1, "last_line": 3,
            "references": test_references, "needs": test_needs, "unread": [] }));
    }
    graph_document(json!({ "units": units, "offers": offers, "needs": needs, "references": references, "tests": tests, "unreadable": [] }))
}

fn profile(area: &str, command: &str) -> String {
    let kinds: String = KINDS
        .iter()
        .map(|(kind, folder, role, extension)| {
            format!("\n[[kind]]\nname = \"{kind}\"\nrole = \"{role}\"\nmatch = {{ path = \"**/{folder}/{{Name}}.{extension}\" }}\nunit_name = \"{{Name}}\"\n")
        })
        .collect();
    format!("managed = [\"{area}\"]\n\n[builder]\ncommand = \"{command}\"\n{kinds}")
}

/// The product `payouts` with the component `api`, its suite `api-tests` of three Checks, and
/// these further areas, each a component of its name. A further area has a structure profile when
/// its flag says so.
fn payouts_with(further: &[(&str, bool)]) -> Repo {
    let repo = Repo::in_new_folder("payouts", "main");
    let mut project = format!("cli = \"{}\"\n\n[[repository]]\nname = \"payouts\"\ntarget = \"main\"\n", cli_version());
    let mut repository = "model_repository = \"payouts\"\nname = \"payouts\"\n".to_string();
    project.push_str("\n[[area]]\nname = \"model\"\nrepository = \"payouts\"\n");
    repository.push_str("\n[[area]]\nname = \"model\"\nmounts = [\"azimuth\"]\n");
    for (area, profiled) in std::iter::once(("api", true)).chain(further.iter().copied()) {
        project.push_str(&format!("\n[[component]]\nname = \"{area}\"\nareas = [\"{area}\"]\n"));
        project.push_str(&format!("\n[[area]]\nname = \"{area}\"\nrepository = \"payouts\"\n"));
        repository.push_str(&format!("\n[[area]]\nname = \"{area}\"\nmounts = [\"{area}\"]\n"));
        repo.write(&format!("{area}/readme.md"), "the code of the area\n");
        if !profiled {
            continue;
        }
        repository.push_str(&format!("profile = \"azimuth/structure/{area}.toml\"\n"));
        let graph = repo.beside(&format!("{area}.json"));
        repo.write(&format!("azimuth/structure/{area}.toml"), &profile(area, &format!("test-graph-builder --document {}", graph.display())));
        let document = if area == "api" { api_document() } else { graph_document(json!({ "units": [] })) };
        repo.write_graph(&format!("{area}.json"), &document);
    }
    project.push_str("\n[[suite]]\nname = \"api-tests\"\narea = \"api\"\npath = \"api/tests\"\nadapter = \"text-suite-adapter\"\nmarker = \"# Check: <id>\"\nneeds = []\nstarts = [\"api\"]\n");
    for (file, name) in [(APPROVE_SLICE, "ApprovePayout"), (REFUND_SLICE, "RefundPayout"), (CLIENT, "PayoutsClient")] {
        repo.write(file, &text_of_nine_lines(name));
    }
    let mut intent = format!("# Payouts\n\nA payout sends money to a person.\n\n### Requirement: {REQUIREMENT}\nA payout is sent once.\nReason: a second payout loses money.\n");
    let mut verification = format!("### Requirement: {REQUIREMENT}\n");
    for (check, test) in [(GUARD, "ApiAnswers"), (APPROVES, "ApproveTests"), (REFUNDS, "RefundTests")] {
        repo.write(&format!("api/tests/{test}.test"), &format!("# Check: {check}\ntest: {check}\noutcome: passed\n"));
        intent.push_str(&format!("\n#### Scenario: {check}\nThe payout is handled.\n"));
        verification.push_str(&format!("#### Scenario: {check}\n- Check: {check}\n  Suite: api-tests\n  The payout is handled.\n\n"));
    }
    repo.write("azimuth/capabilities/payouts/intent.md", &intent);
    repo.write("azimuth/capabilities/payouts/verification.md", &verification);
    repo.write(PROJECT_FILE, &project);
    repo.write(REPOSITORY_FILE, &repository);
    repo.commit_all("the payouts project");
    repo
}

fn payouts() -> Repo {
    payouts_with(&[])
}

/// The payouts after a run that keeps every Check, with the log of that run cleared.
fn kept_payouts() -> Repo {
    let repo = payouts();
    let run = repo.azimuth(&["run", "--json"]);
    assert_eq!(owed(&repo), BTreeSet::new(), "not every Check is kept after the run:\n{}", run.text());
    repo.clear_log();
    repo
}

/// The payouts whose builder writes a word to standard error and ends with status 1.
fn payouts_with_a_failing_builder() -> Repo {
    let repo = payouts();
    repo.replace(PROFILE, "api.json", "api.json --fail broken");
    repo.commit_all("the builder of api fails");
    repo
}

/// The payouts on a branch with a commit that changes one file.
fn payouts_with_a_change_of(repo: Repo, file: &str) -> Repo {
    repo.git(&["checkout", "--quiet", "-b", "change"]);
    repo.append(file, "one more line\n");
    repo.commit_all("change one file");
    repo
}

fn print_another_format(repo: &Repo) {
    let mut document = api_document();
    document["format"] = "graph-2".into();
    repo.write_graph("api.json", &document);
}

fn refuse_a_key(repo: &Repo) {
    let mut document = api_document();
    document["errors"] = json!([{ "file": PROFILE, "line": 1, "message": "the builder knows no key `solutoin`" }]);
    repo.write_graph("api.json", &document);
}

// What the core says

fn owed(repo: &Repo) -> BTreeSet<String> {
    let status = repo.status_json();
    let checks = status_checks(&status);
    assert!(!checks.is_empty(), "status lists no Check: {status:#}");
    checks.into_iter().filter(|(_, check)| check["state"] != "kept").map(|(id, _)| id).collect()
}

fn ran(repo: &Repo, args: &[&str]) -> Output {
    let output = repo.azimuth(args);
    output.expect_status(0);
    output
}

fn starts_of(repo: &Repo, args: &[&str]) -> Vec<Value> {
    ran(repo, args);
    repo.graph_builder_starts()
}

fn value_after(start: &Value, flag: &str) -> String {
    let args = strings_of(&start["args"]);
    let at = args.iter().position(|arg| arg == flag).unwrap_or_else(|| panic!("no `{flag}`: {start:#}"));
    args[at + 1].clone()
}

fn cache_of(repo: &Repo, args: &[&str]) -> String {
    repo.clear_log();
    let starts = starts_of(repo, args);
    let start = starts.first().unwrap_or_else(|| panic!("azimuth {args:?} started no builder"));
    value_after(start, "--cache")
}

fn reading_lines(output: &Output) -> Vec<String> {
    let mut lines: Vec<String> = output.stderr.lines().filter(|line| line.starts_with("reading the code of area")).map(str::to_string).collect();
    lines.sort();
    lines
}

fn expect_the_fault_of_the_builder(output: &Output) {
    let named = output.stderr.lines().any(|line| line.contains(PROFILE) && line.contains("the graph builder"));
    assert!(named, "no line of standard error names the fault of the builder of api:\n{}", output.text());
}

// Which commands start the builder

// behavior-alpha-14-planning: `azimuth status` starts the graph builder of each structure profile with a `[builder]`
#[test]
fn guard_status_starts_the_builder_of_each_profile() {
    let repo = payouts_with(&[("worker", true)]);
    let mut areas: Vec<String> = starts_of(&repo, &["status"]).iter().map(|start| value_after(start, "--area")).collect();
    areas.sort();
    assert_eq!(areas, vec!["api", "worker"]);
}

// behavior-alpha-14-planning: `azimuth requirement show` starts it
#[test]
fn guard_requirement_show_starts_the_builder() {
    let repo = payouts();
    assert_eq!(starts_of(&repo, &["requirement", "show", REQUIREMENT]).len(), 1);
}

// behavior-alpha-14-planning: `azimuth check show` starts it
#[test]
fn guard_check_show_starts_the_builder() {
    let repo = payouts();
    assert_eq!(starts_of(&repo, &["check", "show", APPROVES]).len(), 1);
}

// behavior-alpha-14-planning: `azimuth lint` starts it
#[test]
fn lint_starts_the_builder() {
    let repo = payouts();
    assert_eq!(starts_of(&repo, &["lint"]).len(), 1);
}

// behavior-alpha-14-planning: `azimuth change diff` starts the graph builder
#[test]
fn change_diff_starts_the_builder() {
    let repo = payouts_with_a_change_of(payouts(), APPROVE_SLICE);
    assert!(!starts_of(&repo, &["change", "diff"]).is_empty());
}

// behavior-alpha-14-planning: `azimuth run` starts the graph builder that a structure profile names
#[test]
fn guard_run_starts_the_builder_of_the_profile() {
    let repo = payouts();
    assert!(!starts_of(&repo, &["run"]).is_empty());
}

// The cache

// behavior-alpha-14-planning: The builder that a reading command starts gets the same `--cache` folder as that of `azimuth structure units`
#[test]
fn guard_status_gives_the_builder_the_cache_folder_of_structure_units() {
    let repo = payouts();
    assert_eq!(cache_of(&repo, &["status"]), cache_of(&repo, &["structure", "units"]));
}

// behavior-alpha-14-planning: The builder that a reading command starts gets the same `--cache` folder as that of `azimuth structure units`
#[test]
fn change_diff_gives_the_builder_the_cache_folder_of_structure_units() {
    let repo = payouts_with_a_change_of(payouts(), APPROVE_SLICE);
    assert_eq!(cache_of(&repo, &["change", "diff"]), cache_of(&repo, &["structure", "units"]));
}

// behavior-alpha-14-planning: The builder that a reading command starts gets the same `--cache` folder as that of `azimuth structure units`
#[test]
fn lint_gives_the_builder_the_cache_folder_of_structure_units() {
    let repo = payouts();
    assert_eq!(cache_of(&repo, &["lint"]), cache_of(&repo, &["structure", "units"]));
}

// Nothing runs

// behavior-alpha-14-planning: `azimuth status` starts no test and no adapter
#[test]
fn guard_status_starts_no_adapter_beside_the_builder() {
    let repo = payouts();
    ran(&repo, &["status"]);
    let others: Vec<Value> = repo.log_entries().into_iter().filter(|entry| entry["program"] != "test-graph-builder").collect();
    assert!(others.is_empty(), "{others:#?}");
}

// behavior-alpha-14-planning: `azimuth status` needs no network
#[test]
fn guard_status_with_a_builder_needs_no_network() {
    let repo = payouts();
    let closed = "http://127.0.0.1:9";
    let output = repo.azimuth_with_env(&["status", "--json"], &[("https_proxy", closed), ("HTTPS_PROXY", closed), ("ALL_PROXY", closed)]);
    output.expect_status(0);
}

// The line on standard error

// behavior-alpha-14-planning: While the builder runs, a command prints "reading the code of area api" on standard error
#[test]
fn status_prints_the_line_while_the_builder_runs() {
    let repo = payouts();
    let script = repo.beside("wait-builder.sh");
    let release = repo.beside("release");
    let printed = repo.beside("stderr.txt");
    fs::write(&script, "tries=0\nwhile [ ! -e \"$1\" ] && [ \"$tries\" -lt 600 ]; do sleep 0.1; tries=$((tries + 1)); done\ncat \"$2\"\n").unwrap();
    let command = format!("sh {} {} {}", script.display(), release.display(), repo.beside("api.json").display());
    repo.write(PROFILE, &profile("api", &command));
    repo.commit_all("a builder that waits");

    let mut status = repo.azimuth_command(&["status"]);
    status.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::from(fs::File::create(&printed).unwrap()));
    let mut child = status.spawn().expect("azimuth starts");
    let started = Instant::now();
    let mut seen = false;
    while !seen && started.elapsed() < Duration::from_secs(20) && child.try_wait().unwrap().is_none() {
        std::thread::sleep(Duration::from_millis(20));
        seen = fs::read_to_string(&printed).unwrap().lines().any(|line| line == READING_API);
    }
    fs::write(&release, "").unwrap();
    child.wait().unwrap();
    assert!(seen, "no `{READING_API}` while the builder ran:\n{}", fs::read_to_string(&printed).unwrap());
}

// behavior-alpha-14-planning: While the builder runs, a command prints "reading the code of area api" on standard error
#[test]
fn requirement_show_prints_the_line() {
    let repo = payouts();
    assert_eq!(reading_lines(&ran(&repo, &["requirement", "show", REQUIREMENT])), vec![READING_API]);
}

// behavior-alpha-14-planning: While the builder runs, a command prints "reading the code of area api" on standard error
#[test]
fn check_show_prints_the_line() {
    let repo = payouts();
    assert_eq!(reading_lines(&ran(&repo, &["check", "show", APPROVES])), vec![READING_API]);
}

// behavior-alpha-14-planning: While the builder runs, a command prints "reading the code of area api" on standard error
#[test]
fn lint_prints_the_line() {
    let repo = payouts();
    assert_eq!(reading_lines(&ran(&repo, &["lint"])), vec![READING_API]);
}

// behavior-alpha-14-planning: While the builder runs, a command prints "reading the code of area api" on standard error
#[test]
fn change_diff_prints_the_line() {
    let repo = payouts_with_a_change_of(payouts(), APPROVE_SLICE);
    assert_eq!(reading_lines(&ran(&repo, &["change", "diff"])), vec![READING_API]);
}

// behavior-alpha-14-planning: While the builder runs, a command prints "reading the code of area api" on standard error
#[test]
fn structure_lint_prints_the_line() {
    let repo = payouts();
    let output = repo.azimuth(&["structure", "lint"]);
    assert_eq!(reading_lines(&output), vec![READING_API], "{}", output.text());
}

// behavior-alpha-14-planning: With two areas it prints one such line for each
#[test]
fn two_areas_give_one_line_each() {
    let repo = payouts_with(&[("worker", true)]);
    assert_eq!(reading_lines(&ran(&repo, &["status"])), vec![READING_API, "reading the code of area worker"]);
}

// behavior-alpha-14-planning: With `--json`, standard output holds the same one document and nothing from that line
#[test]
fn guard_status_json_holds_the_document_alone() {
    let repo = payouts();
    let output = ran(&repo, &["status", "--json"]);
    assert_eq!(output.json()["format"], "status-2", "{}", output.text());
    assert!(!output.stdout.contains("reading the code"), "{}", output.stdout);
}

// behavior-alpha-14-planning: With an area that has no structure profile, no line for it is printed and no builder is started for it
#[test]
fn guard_an_area_with_no_profile_gets_no_line() {
    let repo = payouts_with(&[("website", false)]);
    let output = ran(&repo, &["status"]);
    assert!(!output.stderr.contains("area website"), "{}", output.stderr);
}

// behavior-alpha-14-planning: With an area that has no structure profile, no line for it is printed and no builder is started for it
#[test]
fn guard_an_area_with_no_profile_gets_no_builder() {
    let repo = payouts_with(&[("website", false)]);
    let areas: Vec<String> = starts_of(&repo, &["status"]).iter().map(|start| value_after(start, "--area")).collect();
    assert_eq!(areas, vec!["api"]);
}

// A builder that fails

// behavior-alpha-14-planning: When the builder fails, `azimuth status` still answers, and the Checks of the suites that use the area are owed
#[test]
fn guard_a_failing_builder_owes_the_checks_of_the_suite() {
    let repo = kept_payouts();
    fs::remove_file(repo.beside("api.json")).unwrap();
    assert_eq!(owed(&repo), set_of(&[GUARD, APPROVES, REFUNDS]));
}

// behavior-alpha-14-planning: It names the fault of the builder
#[test]
fn status_names_the_fault_of_the_builder() {
    let repo = payouts_with_a_failing_builder();
    expect_the_fault_of_the_builder(&ran(&repo, &["status"]));
}

// behavior-alpha-14-planning: It names the fault of the builder
#[test]
fn status_json_names_the_fault_of_the_builder_on_standard_error() {
    let repo = payouts_with_a_failing_builder();
    expect_the_fault_of_the_builder(&ran(&repo, &["status", "--json"]));
}

// behavior-alpha-14-planning: It names the fault of the builder
#[test]
fn requirement_show_names_the_fault_of_the_builder() {
    let repo = payouts_with_a_failing_builder();
    expect_the_fault_of_the_builder(&ran(&repo, &["requirement", "show", REQUIREMENT]));
}

// behavior-alpha-14-planning: It names the fault of the builder
#[test]
fn check_show_names_the_fault_of_the_builder() {
    let repo = payouts_with_a_failing_builder();
    expect_the_fault_of_the_builder(&ran(&repo, &["check", "show", APPROVES]));
}

// behavior-alpha-14-planning: It names the fault of the builder
#[test]
fn change_diff_names_the_fault_of_the_builder() {
    let repo = payouts_with_a_change_of(payouts_with_a_failing_builder(), APPROVE_SLICE);
    expect_the_fault_of_the_builder(&ran(&repo, &["change", "diff"]));
}

// behavior-alpha-14-planning: It ends with status 0
#[test]
fn guard_status_with_a_failing_builder_ends_with_status_0() {
    let repo = payouts_with_a_failing_builder();
    repo.azimuth(&["status"]).expect_status(0);
}

// behavior-alpha-14-planning: With a builder that fails, `azimuth lint` names the fault
#[test]
fn lint_names_the_fault_of_the_builder() {
    let repo = payouts_with_a_failing_builder();
    expect_the_fault_of_the_builder(&repo.azimuth(&["lint"]));
}

// behavior-alpha-14-planning: When a builder fails, `azimuth lint` names the fault and ends as its findings say
#[test]
fn lint_json_names_the_fault_on_standard_error() {
    let repo = payouts_with_a_failing_builder();
    let output = repo.azimuth(&["lint", "--json"]);
    assert_eq!(output.json()["format"], "lint-1", "{}", output.text());
    expect_the_fault_of_the_builder(&output);
}

// behavior-alpha-14-planning: When a builder fails, `azimuth lint` names the fault and ends as its findings say
#[test]
fn guard_lint_with_a_failing_builder_and_no_finding_ends_with_status_0() {
    let repo = payouts_with_a_failing_builder();
    repo.azimuth(&["lint"]).expect_status(0);
}

// behavior-alpha-14-planning: When a builder fails, `azimuth lint` names the fault and ends as its findings say
#[test]
fn guard_lint_with_a_failing_builder_and_a_stopping_finding_ends_with_status_1() {
    let repo = payouts_with_a_failing_builder();
    repo.append("api/tests/RefundTests.test", "# Check: no-such-check\n");
    repo.azimuth(&["lint"]).expect_status(1);
}

// behavior-alpha-14-planning: When a builder fails, `azimuth structure lint` ends with status 2
#[test]
fn guard_structure_lint_with_a_failing_builder_ends_with_status_2() {
    let repo = payouts_with_a_failing_builder();
    repo.azimuth(&["structure", "lint"]).expect_status(2);
}

// behavior-alpha-14-planning: A builder that prints no document makes `azimuth status` answer with the global fallback
#[test]
fn guard_a_builder_that_prints_no_document_owes_every_check() {
    let repo = kept_payouts();
    fs::write(repo.beside("api.json"), "").unwrap();
    assert_eq!(owed(&repo), set_of(&[GUARD, APPROVES, REFUNDS]));
}

// behavior-alpha-14-planning: A document of another format than `graph-1` stops `azimuth status` with status 2
#[test]
fn another_format_stops_status() {
    let repo = payouts();
    print_another_format(&repo);
    repo.azimuth(&["status"]).expect_status(2);
}

// behavior-alpha-14-planning: A document of another format than `graph-1` stops `azimuth status` with status 2
#[test]
fn another_format_stops_requirement_show() {
    let repo = payouts();
    print_another_format(&repo);
    repo.azimuth(&["requirement", "show", REQUIREMENT]).expect_status(2);
}

// behavior-alpha-14-planning: A document of another format than `graph-1` stops `azimuth status` with status 2
#[test]
fn another_format_stops_check_show() {
    let repo = payouts();
    print_another_format(&repo);
    repo.azimuth(&["check", "show", APPROVES]).expect_status(2);
}

// behavior-alpha-14-planning: A document of another format than `graph-1` stops `azimuth status` with status 2
#[test]
fn another_format_stops_lint() {
    let repo = payouts();
    print_another_format(&repo);
    repo.azimuth(&["lint"]).expect_status(2);
}

// behavior-alpha-14-planning: A document of another format than `graph-1` stops `azimuth status` with status 2
#[test]
fn another_format_stops_change_diff() {
    let repo = payouts_with_a_change_of(payouts(), APPROVE_SLICE);
    print_another_format(&repo);
    repo.azimuth(&["change", "diff"]).expect_status(2);
}

// behavior-alpha-14-planning: A key that the builder refuses stops `azimuth status` with status 2
#[test]
fn guard_a_refused_key_stops_status() {
    let repo = payouts();
    refuse_a_key(&repo);
    repo.azimuth(&["status"]).expect_status(2);
}

// behavior-alpha-14-planning: A key that the builder refuses stops `azimuth status` with status 2
#[test]
fn a_refused_key_stops_lint() {
    let repo = payouts();
    refuse_a_key(&repo);
    repo.azimuth(&["lint"]).expect_status(2);
}

// behavior-alpha-14-planning: A key that the builder refuses stops `azimuth status` with status 2
#[test]
fn a_refused_key_stops_change_diff() {
    let repo = payouts_with_a_change_of(payouts(), APPROVE_SLICE);
    refuse_a_key(&repo);
    repo.azimuth(&["change", "diff"]).expect_status(2);
}

// What a run asks for

// behavior-alpha-14-planning: `azimuth run` asks each launch only for the Checks that the code part owes, so after an edit of one slice it does not ask for a Check that does not reach it
#[test]
fn guard_run_after_an_edit_of_one_slice_asks_for_its_check_alone() {
    let repo = kept_payouts();
    repo.append(REFUND_SLICE, "one more line\n");
    ran(&repo, &["run"]);
    assert_eq!(repo.requested_checks(), set_of(&[REFUNDS]));
}

// behavior-alpha-14-planning: The adapter that `azimuth run` starts is the command that the project file names, and `azimuth run` downloads nothing
#[test]
fn guard_run_with_a_builder_starts_the_named_adapter_and_downloads_nothing() {
    let mut repo = payouts();
    let bin = repo.beside("bin");
    fs::create_dir_all(&bin).unwrap();
    fs::copy(binaries_dir().join("text-suite-adapter"), bin.join("payouts-runner")).unwrap();
    repo.set_env("PATH", &format!("{}:{}", bin.display(), repo.path_without("dotnet")));
    repo.replace(PROJECT_FILE, "adapter = \"text-suite-adapter\"", "adapter = \"payouts-runner\"");
    let closed = "http://127.0.0.1:9";
    let output = repo.azimuth_with_env(&["run", "--json"], &[("https_proxy", closed), ("HTTPS_PROXY", closed), ("ALL_PROXY", closed)]);
    output.expect_status(0);
    let starts = repo.adapter_starts();
    assert!(!starts.is_empty(), "{}", output.text());
    for start in starts {
        assert!(start["argv0"].as_str().unwrap_or_default().ends_with("payouts-runner"), "{start:#}");
    }
    assert!(files_under(&repo.beside("home")).is_empty(), "run wrote into the home folder");
}

// Another repository

const CLI_PROFILE: &str = "azimuth/structure/cli.toml";

/// The model repository and `payouts-cli`, whose area has a structure profile. Each names the
/// other's checkout.
fn workspace_with_a_profiled_checkout() -> Workspace {
    let workspace = Workspace::new();
    workspace.model_names_cli();
    let graph = workspace.cli.beside("cli.json");
    workspace.cli.write(CLI_PROFILE, &profile("cli", &format!("test-graph-builder --document {}", graph.display())));
    workspace.cli.replace(REPOSITORY_FILE, "mounts = [\".\"]\n", &format!("mounts = [\".\"]\nprofile = \"{CLI_PROFILE}\"\n"));
    workspace.cli.commit_all("a structure profile for the cli");
    let file = "suites/cli-checks/show.test";
    workspace.cli.write_graph(
        "cli.json",
        &graph_document(json!({
            "units": [unit("ShowTests", "test", file, 2)],
            "tests": [{ "unit": "ShowTests", "file": file, "first_line": 1, "last_line": 2, "references": [], "needs": [], "unread": [] }],
        })),
    );
    workspace
}

fn canonical(path: &Path) -> std::path::PathBuf {
    fs::canonicalize(path).unwrap()
}

// behavior-alpha-14-planning: Status in one repository starts the graph builder of a checkout that `.azimuth/checkouts.toml` names, for the Checks of that repository
#[test]
fn status_starts_the_builder_of_a_named_checkout_in_that_checkout() {
    let workspace = workspace_with_a_profiled_checkout();
    let starts = starts_of(&workspace.model, &["status"]);
    let folders: Vec<_> = starts.iter().map(|start| canonical(Path::new(start["cwd"].as_str().unwrap_or_default()))).collect();
    assert_eq!(folders, vec![canonical(workspace.cli.root())], "{starts:#?}");
}

// behavior-alpha-14-planning: Status in one repository starts the graph builder of a checkout that `.azimuth/checkouts.toml` names, for the Checks of that repository
#[test]
fn status_in_the_model_repository_keeps_a_check_that_the_checkout_kept() {
    let workspace = workspace_with_a_profiled_checkout();
    ran(&workspace.cli, &["run"]);
    let status = workspace.model.status_json();
    assert_eq!(status_checks(&status)[CLI_SHOWS_A_PAYOUT]["state"], "kept", "{status:#}");
}

// The class of apparatus

fn class_of_a_change(file: &str) -> String {
    let repo = payouts_with_a_change_of(payouts(), file);
    let output = ran(&repo, &["change", "diff", "--json"]);
    output.json()["class"].as_str().unwrap_or_default().to_string()
}

// behavior-alpha-14-planning: An edit of apparatus outside a suite's folder makes the change class C
#[test]
fn an_edit_of_apparatus_outside_the_suite_folder_is_class_c() {
    assert_eq!(class_of_a_change(CLIENT), "C");
}

// behavior-alpha-14-planning: An edit of apparatus outside a suite's folder makes the change class C
#[test]
fn guard_an_edit_of_a_slice_stays_class_a() {
    assert_eq!(class_of_a_change(APPROVE_SLICE), "A");
}

// The class of a file in doubt

/// The payouts whose builder of `api` names one file as one it could not read.
fn payouts_with_an_unreadable_file(file: &str) -> Repo {
    let repo = payouts();
    let mut document = api_document();
    document["unreadable"] = json!([{ "file": file, "reason": "the file ends in the middle of a type" }]);
    repo.write_graph("api.json", &document);
    repo
}

fn class_of_a_change_in(repo: Repo, file: &str) -> String {
    let repo = payouts_with_a_change_of(repo, file);
    let output = ran(&repo, &["change", "diff", "--json"]);
    output.json()["class"].as_str().unwrap_or_default().to_string()
}

// behavior-alpha-14-planning: When the builder of an area fails, an edit of a file of that area makes the change at least class C
#[test]
fn an_edit_of_a_slice_of_an_area_whose_builder_fails_is_class_c() {
    let repo = payouts_with_a_change_of(payouts_with_a_failing_builder(), APPROVE_SLICE);
    let output = repo.azimuth(&["change", "diff", "--json"]);
    output.expect_status(0);
    expect_the_fault_of_the_builder(&output);
    assert_eq!(output.json()["class"], "C", "{}", output.text());
}

// behavior-alpha-14-planning: When the builder of an area fails, an edit of a file of that area makes the change at least class C
#[test]
fn guard_an_edit_of_a_slice_stays_class_a_when_the_builder_of_another_area_fails() {
    let repo = payouts_with(&[("worker", true)]);
    fs::remove_file(repo.beside("worker.json")).unwrap();
    assert_eq!(class_of_a_change_in(repo, APPROVE_SLICE), "A");
}

// behavior-alpha-14-planning: An edit of a file that a builder could not read makes the change at least class C
#[test]
fn an_edit_of_a_slice_that_the_builder_could_not_read_is_class_c() {
    assert_eq!(class_of_a_change_in(payouts_with_an_unreadable_file(APPROVE_SLICE), APPROVE_SLICE), "C");
}

// behavior-alpha-14-planning: An edit of a file that a builder could not read makes the change at least class C
#[test]
fn guard_an_edit_of_a_slice_stays_class_a_when_the_builder_could_not_read_another_file() {
    assert_eq!(class_of_a_change_in(payouts_with_an_unreadable_file(REFUND_SLICE), APPROVE_SLICE), "A");
}
