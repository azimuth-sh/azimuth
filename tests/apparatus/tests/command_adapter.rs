//! The command adapter, `azimuth command-adapter`: which files of a suite's folder it takes, how
//! it runs them, what their exit codes and output become, and what it gives them. The rows are
//! those of step 19 in `docs/increments/alpha-14-structure.md`.
//!
//! The probes are shell scripts that a test writes into the folder `probes/payouts` of the sample
//! and commits. A script writes what it saw into a `records/` folder outside the repository, named
//! to it by `RECORDS`, so that running it changes no input of a Check.
//!
//! The design gives no form for the name of a test in the report, so a test is found by the Check
//! ids it carries.

use std::path::{Path, PathBuf};
use std::time::Duration;

use azimuth_tests::*;
use serde_json::Value;

const SUITE: &str = "probes/payouts";
const MARKER: &str = "# Check: <id>";
const ADAPTER_NAME: &str = "azimuth-command-adapter";

const UNAPPROVED: &str = "no-payout-is-sent-unapproved";
const WAITS: &str = "payout-waits-for-review";
const SENT: &str = "payout-is-sent";

/// The sample with a suite `probes` of the command adapter and one Check for each id.
fn probes_with_marker(marker: &str, checks: &[&str]) -> Repo {
    let mut repo = Repo::sample();
    let mut specification = "# Payouts\n\nMoney leaves the product when it is approved.\n\n### Requirement: payouts-follow-their-rules\nA payout follows its rules.\nReason: the rules bind the product.\n".to_string();
    let mut verification = "### Requirement: payouts-follow-their-rules\n".to_string();
    for check in checks {
        specification.push_str(&format!(
            "\n#### Scenario: {check}\nA payout follows one rule.\n"
        ));
        verification.push_str(&format!(
            "#### Scenario: {check}\n- Check: {check}\n  Suite: probes\n  The probe asks the running product.\n\n"
        ));
    }
    repo.write("azimuth/capabilities/payouts/intent.md", &specification);
    repo.write(
        "azimuth/capabilities/payouts/verification.md",
        &verification,
    );
    repo.append(
        PROJECT_FILE,
        &format!(
            "\n[[suite]]\nname = \"probes\"\narea = \"all\"\npath = \"{SUITE}\"\nadapter = \"azimuth command-adapter\"\nmarker = \"{marker}\"\nneeds = []\n"
        ),
    );
    let records = repo.beside("records");
    std::fs::create_dir_all(&records).unwrap();
    repo.set_env("RECORDS", records.to_str().unwrap());
    repo
}

fn probes(checks: &[&str]) -> Repo {
    probes_with_marker(MARKER, checks)
}

/// A file of the suite's folder with the marker comment lines of `checks`, then `body`.
fn file_with(repo: &Repo, name: &str, checks: &[&str], body: &str, mode: u32) {
    let markers: String = checks
        .iter()
        .map(|check| format!("# Check: {check}\n"))
        .collect();
    let path = format!("{SUITE}/{name}");
    repo.write(&path, &format!("#!/bin/sh\n{markers}{body}\n"));
    set_mode(&repo.path(&path), mode);
}

fn probe(repo: &Repo, name: &str, checks: &[&str], body: &str) {
    file_with(repo, name, checks, body, 0o755);
}

fn recorded(repo: &Repo, file: &str) -> Option<String> {
    std::fs::read_to_string(repo.beside("records").join(file))
        .ok()
        .map(|text| text.trim_end_matches('\n').to_string())
}

/// `azimuth check run <id> --json`, which must end with `status`; returns the entry of the Check.
fn run_check(repo: &Repo, check: &str, status: i32) -> Value {
    let output = repo.azimuth(&["check", "run", check, "--json"]);
    output.expect_status(status);
    let document = output.json();
    assert_eq!(document["format"], "run-1", "{document:#}");
    checks_by_id(&document)
        .get(check)
        .unwrap_or_else(|| panic!("no Check {check}:\n{document:#}\n{}", output.stderr))
        .clone()
}

fn assert_passed(repo: &Repo, check: &str) {
    let entry = run_check(repo, check, 0);
    assert_eq!(entry["state"], "passed", "{entry:#}");
}

/// The adapter itself, started as the core starts it: in the suite's folder, with one request on
/// standard input. Returns the report and what it wrote on standard error.
fn launch(repo: &Repo, checks: &[&str], condition: Value, components: Value) -> (Value, String) {
    let request = json!({
        "format": "adapter-request-1",
        "verb": "run",
        "suite": SUITE,
        "marker_key": "Check",
        "marker": MARKER,
        "checks": checks,
        "condition": condition,
        "components": components,
    });
    let mut command = repo.azimuth_command(&["command-adapter"]);
    command.current_dir(repo.path(SUITE));
    let output = run_with_time_limit(
        command,
        Duration::from_secs(120),
        Some(&request.to_string()),
    );
    output.expect_status(0);
    let report = output.json();
    assert_eq!(report["format"], "adapter-report-1", "{report:#}");
    (report, output.stderr)
}

fn report_of(repo: &Repo, checks: &[&str]) -> (Value, String) {
    launch(repo, checks, json!({}), json!([]))
}

/// The one test of the report that carries the Check.
fn test_of<'a>(report: &'a Value, check: &str) -> &'a Value {
    let found: Vec<&Value> = report["tests"]
        .as_array()
        .unwrap_or_else(|| panic!("a report without `tests`:\n{report:#}"))
        .iter()
        .filter(|test| strings_of(&test["checks"]).iter().any(|id| id == check))
        .collect();
    assert_eq!(found.len(), 1, "tests of {check}:\n{report:#}");
    found[0]
}

// behavior-alpha-14-structure: A suite with `adapter = "azimuth command-adapter"` is run by the command adapter
// behavior-alpha-14-structure: `azimuth run` runs an executable file in the suite's folder that carries the marker of an owed Check
// behavior-alpha-14-structure: The marker of such a file is a comment line in the file
#[test]
fn run_runs_the_marked_executable_file_of_a_suite_of_the_command_adapter() {
    let repo = probes(&[UNAPPROVED]);
    // The marker is a comment line in the middle of the file, not at a fixed place.
    probe(
        &repo,
        "unapproved.sh",
        &[],
        &format!("# Asks for payouts that were sent without an approval.\n# Check: {UNAPPROVED}\necho ran > \"$RECORDS/unapproved\""),
    );
    repo.commit_all("a probe");
    assert_eq!(repo.check_show(UNAPPROVED)["state"], "owed");

    let document = repo.run_json(&[], 0);

    assert_eq!(
        recorded(&repo, "unapproved").as_deref(),
        Some("ran"),
        "{document:#}"
    );
    assert_eq!(state_of(&document, UNAPPROVED), "passed", "{document:#}");
    let suite = document["suites"]
        .as_array()
        .unwrap()
        .iter()
        .find(|suite| suite["name"] == "probes")
        .unwrap_or_else(|| panic!("no suite `probes`:\n{document:#}"));
    assert_eq!(suite["launch"], "ok", "{document:#}");
}

// behavior-alpha-14-structure: A suite that uses the command adapter runs with nothing installed beside the CLI
#[test]
fn a_suite_of_the_command_adapter_runs_with_only_the_cli_on_the_machine() {
    let repo = probes(&[UNAPPROVED]);
    probe(&repo, "unapproved.sh", &[UNAPPROVED], "exit 0");
    repo.commit_all("a probe");
    let alone = repo.beside("only-the-cli");
    std::fs::create_dir_all(&alone).unwrap();
    let cli = alone.join("azimuth");
    std::fs::copy(binaries_dir().join("azimuth"), &cli).unwrap();

    // No `azimuth` and no adapter is on this PATH, only the system's own programs.
    let output = repo.azimuth_from(
        &cli,
        &["check", "run", UNAPPROVED, "--json"],
        &[("PATH", "/usr/bin:/bin")],
    );

    output.expect_status(0);
    assert_eq!(
        state_of(&output.json(), UNAPPROVED),
        "passed",
        "{}",
        output.text()
    );
}

// behavior-alpha-14-structure: The run request holds `marker`, the suite's marker form, beside `marker_key`
#[test]
fn the_run_request_holds_the_marker_form_beside_the_marker_key() {
    let repo = Repo::sample();
    repo.run_json(&[], 0);
    let runs = repo.adapter_runs();
    assert!(!runs.is_empty(), "the adapter was not asked to run");
    for run in runs {
        assert_eq!(run["request"]["marker"], "# Check: <id>", "{run:#}");
        assert_eq!(run["request"]["marker_key"], "Check", "{run:#}");
    }
}

// behavior-alpha-14-structure: A suite whose marker form is its own, such as `-- Check: <id>`, has its files found by that form
#[test]
fn files_are_found_by_the_suites_own_marker_form() {
    let repo = probes_with_marker("-- Check: <id>", &[UNAPPROVED, WAITS]);
    probe(
        &repo,
        "unapproved.sh",
        &[],
        &format!("# -- Check: {UNAPPROVED}\necho ran > \"$RECORDS/own-form\""),
    );
    // This file has the usual form only, which is no marker in this suite.
    probe(
        &repo,
        "waits.sh",
        &[WAITS],
        "echo ran > \"$RECORDS/usual-form\"",
    );
    repo.commit_all("probes");

    assert_passed(&repo, UNAPPROVED);

    assert_eq!(recorded(&repo, "own-form").as_deref(), Some("ran"));
    assert_eq!(recorded(&repo, "usual-form"), None);
}

// behavior-alpha-14-structure: An executable file with a marker in a subfolder of the suite's folder is run
// behavior-alpha-14-structure: A file runs with the suite's folder as its working folder
// behavior-alpha-14-structure: A file runs with no arguments
#[test]
fn a_file_in_a_subfolder_runs_in_the_suites_folder_with_no_arguments() {
    let repo = probes(&[UNAPPROVED]);
    probe(
        &repo,
        "approvals/sent/unapproved.sh",
        &[UNAPPROVED],
        "pwd -P > \"$RECORDS/folder\"\necho $# > \"$RECORDS/arguments\"",
    );
    repo.commit_all("a probe in a subfolder");

    assert_passed(&repo, UNAPPROVED);

    let folder = recorded(&repo, "folder").expect("the file did not run");
    assert_eq!(
        PathBuf::from(folder),
        repo.path(SUITE).canonicalize().unwrap()
    );
    assert_eq!(recorded(&repo, "arguments").as_deref(), Some("0"));
}

// behavior-alpha-14-structure: A file with a marker that is not executable is not run
#[test]
fn a_marked_file_that_is_not_executable_is_not_run() {
    let repo = probes(&[UNAPPROVED, WAITS]);
    probe(&repo, "unapproved.sh", &[UNAPPROVED], "exit 0");
    file_with(
        &repo,
        "waits.sh",
        &[WAITS],
        "echo ran > \"$RECORDS/not-executable\"",
        0o644,
    );
    repo.commit_all("probes");

    // The other file of the suite runs, so the adapter did look at this folder.
    assert_passed(&repo, UNAPPROVED);
    let entry = run_check(&repo, WAITS, 1);

    assert_eq!(recorded(&repo, "not-executable"), None);
    assert_eq!(entry["state"], "owed", "{entry:#}");
}

// behavior-alpha-14-structure: An executable file with no marker is not run
#[test]
fn an_executable_file_with_no_marker_is_not_run() {
    let repo = probes(&[UNAPPROVED]);
    probe(&repo, "unapproved.sh", &[UNAPPROVED], "exit 0");
    probe(&repo, "helper.sh", &[], "echo ran > \"$RECORDS/unmarked\"");
    repo.commit_all("a probe and a helper");

    assert_passed(&repo, UNAPPROVED);
    let (report, _) = report_of(&repo, &[UNAPPROVED]);

    assert_eq!(recorded(&repo, "unmarked"), None);
    assert_eq!(
        report["tests"].as_array().map(Vec::len),
        Some(1),
        "{report:#}"
    );
}

// behavior-alpha-14-structure: A file that ends with exit code 0 gives a passed test
#[test]
fn exit_code_0_gives_a_passed_test() {
    let repo = probes(&[UNAPPROVED]);
    probe(&repo, "unapproved.sh", &[UNAPPROVED], "exit 0");
    repo.commit_all("a probe");

    let (report, _) = report_of(&repo, &[UNAPPROVED]);

    assert_eq!(
        test_of(&report, UNAPPROVED)["outcome"],
        "passed",
        "{report:#}"
    );
    assert_passed(&repo, UNAPPROVED);
}

// behavior-alpha-14-structure: A file that ends with exit code 2 gives a test that is not run, and its Check is not passed
// behavior-alpha-14-structure: What a file that ended with 2 printed on standard output is the `reason` of its test in the adapter's report
// behavior-alpha-14-structure: It is the `detail` of the Check
// behavior-alpha-14-structure: What a file printed on standard error is not part of the reason, and it goes to the adapter's standard error
#[test]
fn exit_code_2_gives_a_test_that_is_not_run_with_what_it_printed_as_the_reason() {
    let repo = probes(&[UNAPPROVED]);
    probe(
        &repo,
        "unapproved.sh",
        &[UNAPPROVED],
        "printf 'the API does not answer'\necho 'curl gave up after three tries' >&2\nexit 2",
    );
    repo.commit_all("a probe");

    let (report, stderr) = report_of(&repo, &[UNAPPROVED]);
    let test = test_of(&report, UNAPPROVED);
    assert_eq!(test["outcome"], "not_run", "{report:#}");
    let reason = test["reason"]
        .as_str()
        .unwrap_or_else(|| panic!("no `reason`:\n{report:#}"));
    assert!(reason.contains("the API does not answer"), "{report:#}");
    assert!(!reason.contains("curl gave up"), "{report:#}");
    assert!(
        stderr.contains("curl gave up after three tries"),
        "{stderr}"
    );

    let entry = run_check(&repo, UNAPPROVED, 1);
    assert_eq!(entry["state"], "owed", "{entry:#}");
    assert_eq!(entry["reason"], "no result", "{entry:#}");
    let detail = entry["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("the API does not answer"), "{entry:#}");
    assert!(!detail.contains("curl gave up"), "{entry:#}");
}

// behavior-alpha-14-structure: A file that ends with any other exit code gives a failed test
#[test]
fn any_other_exit_code_gives_a_failed_test() {
    let repo = probes(&[UNAPPROVED, WAITS, SENT]);
    probe(&repo, "unapproved.sh", &[UNAPPROVED], "exit 1");
    probe(&repo, "waits.sh", &[WAITS], "exit 3");
    probe(&repo, "sent.sh", &[SENT], "exit 127");
    repo.commit_all("probes");

    let (report, _) = report_of(&repo, &[UNAPPROVED, WAITS, SENT]);

    for check in [UNAPPROVED, WAITS, SENT] {
        assert_eq!(test_of(&report, check)["outcome"], "failed", "{report:#}");
        let entry = run_check(&repo, check, 1);
        assert_eq!(entry["state"], "failed", "{entry:#}");
    }
}

// behavior-alpha-14-structure: `azimuth run` lists one test for each file, also for a file with the markers of two Checks
#[test]
fn a_file_with_the_markers_of_two_checks_is_one_test() {
    let repo = probes(&[UNAPPROVED, WAITS, SENT]);
    probe(&repo, "approvals.sh", &[UNAPPROVED, WAITS], "exit 0");
    probe(&repo, "sent.sh", &[SENT], "exit 0");
    repo.commit_all("probes");

    repo.run_json(&[], 0);

    let tests_of = |check: &str| {
        let shown = repo.check_show(check);
        shown["tests"]
            .as_array()
            .unwrap_or_else(|| panic!("no `tests`:\n{shown:#}"))
            .iter()
            .map(|test| test["name"].as_str().unwrap().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(tests_of(UNAPPROVED).len(), 1);
    assert_eq!(tests_of(UNAPPROVED), tests_of(WAITS));
    assert_eq!(tests_of(SENT).len(), 1);
    assert_ne!(tests_of(SENT), tests_of(UNAPPROVED));
    let (report, _) = report_of(&repo, &[UNAPPROVED, WAITS, SENT]);
    assert_eq!(
        report["tests"].as_array().map(Vec::len),
        Some(2),
        "{report:#}"
    );
}

// behavior-alpha-14-structure: A result of the command adapter records the CLI's version as the adapter's version
// behavior-alpha-14-structure: A result of the command adapter records the adapter's name `azimuth-command-adapter`
#[test]
fn a_result_records_the_adapters_name_and_the_clis_version() {
    let repo = probes(&[UNAPPROVED]);
    probe(&repo, "unapproved.sh", &[UNAPPROVED], "exit 0");
    repo.commit_all("a probe");

    assert_passed(&repo, UNAPPROVED);

    let record = repo.result_of(UNAPPROVED);
    assert_eq!(
        record["body"]["method"]["adapter"],
        json!({ "name": ADAPTER_NAME, "version": cli_version() }),
        "{record:#}"
    );
}

// behavior-alpha-14-structure: A file gets `AZIMUTH_CONTEXT`
#[test]
fn a_file_gets_azimuth_context() {
    let repo = probes(&[UNAPPROVED]);
    probe(
        &repo,
        "unapproved.sh",
        &[UNAPPROVED],
        "printf '%s' \"$AZIMUTH_CONTEXT\" > \"$RECORDS/context\"",
    );
    repo.commit_all("a probe");

    launch(
        &repo,
        &[UNAPPROVED],
        json!({ "payouts.instant": "true" }),
        json!([]),
    );

    let context = recorded(&repo, "context").expect("the file did not run");
    let context: Value =
        serde_json::from_str(&context).unwrap_or_else(|error| panic!("{context:?}: {error}"));
    assert_eq!(context, json!({ "payouts.instant": "true" }));
}

// behavior-alpha-14-structure: A file gets `AZIMUTH_READS`
#[test]
fn a_file_gets_azimuth_reads() {
    let repo = probes(&[UNAPPROVED]);
    probe(
        &repo,
        "unapproved.sh",
        &[UNAPPROVED],
        "printf '%s' \"$AZIMUTH_READS\" > \"$RECORDS/reads\"\ntest -d \"$AZIMUTH_READS\" && echo folder > \"$RECORDS/kind\"",
    );
    repo.commit_all("a probe");

    report_of(&repo, &[UNAPPROVED]);

    let folder = recorded(&repo, "reads").expect("the file did not run");
    assert!(Path::new(&folder).is_absolute(), "{folder:?}");
    assert_eq!(recorded(&repo, "kind").as_deref(), Some("folder"));
}

/// Writes one read of the component `api`, as the code that starts it would.
fn write_read(file: &str) -> String {
    format!(
        "printf '%s' '{{\"name\":\"api\",\"phase\":\"start\",\"report\":{{\"format\":1,\"component\":\"api\",\"applying\":\"possible\",\"note\":\"{file}\"}}}}' > \"$AZIMUTH_READS/{file}.json\""
    )
}

// behavior-alpha-14-structure: The reads that a file writes into the folder of `AZIMUTH_READS` are in the report
// behavior-alpha-14-structure: The report holds the reads of a file that ran before the last one
#[test]
fn the_report_holds_the_reads_of_every_file() {
    let repo = probes(&[UNAPPROVED, WAITS]);
    // One file ends at once and the other a second later, so one of them ran before the last one
    // in whatever order the adapter starts them.
    probe(&repo, "unapproved.sh", &[UNAPPROVED], &write_read("first"));
    probe(
        &repo,
        "waits.sh",
        &[WAITS],
        &format!("sleep 1\n{}", write_read("second")),
    );
    repo.commit_all("probes that start a component");

    let (report, _) = launch(
        &repo,
        &[UNAPPROVED, WAITS],
        json!({}),
        json!([{ "name": "api", "report": "/internal/azimuth" }]),
    );

    let api = report["components"]
        .as_array()
        .and_then(|components| {
            components
                .iter()
                .find(|component| component["name"] == "api")
        })
        .unwrap_or_else(|| panic!("no component `api`:\n{report:#}"));
    let mut notes: Vec<&str> = api["reads"]
        .as_array()
        .unwrap_or_else(|| panic!("no `reads`:\n{report:#}"))
        .iter()
        .filter_map(|read| read["report"]["note"].as_str())
        .collect();
    notes.sort();
    assert_eq!(notes, ["first", "second"], "{report:#}");
}
