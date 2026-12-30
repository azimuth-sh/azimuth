//! Group "`azimuth run --lane commit`" of docs/increments/1.md.

use azimuth_tests::*;

#[path = "support/contexts_conditions.rs"]
mod contexts_conditions;
use contexts_conditions::*;

fn commit_lane(repo: &Repo, status: i32) -> serde_json::Value {
    let document = repo.run_json(&["--lane", "commit"], status);
    assert_eq!(document["lane"], "commit", "{document:#}");
    document
}

fn all_requested(repo: &Repo) {
    let requested = repo.requested_checks();
    for check in ALL_CHECKS {
        assert!(requested.contains(check), "{check} was not run: {requested:?}");
    }
}

// behavior: With no server it reads no stored result and runs every Check
#[test]
fn the_commit_lane_runs_every_check() {
    let repo = Repo::sample();
    repo.run_json(&[], 0);
    repo.clear_log();
    let document = commit_lane(&repo, 0);
    all_requested(&repo);
    for check in ALL_CHECKS {
        assert_eq!(state_of(&document, check), "passed", "{document:#}");
    }
}

// behavior: A result file placed in the store beforehand has no effect
#[test]
fn a_planted_pass_has_no_effect() {
    let repo = Repo::sample();
    repo.replace(LATE_FINE_TESTS, "outcome: passed", "outcome: failed");
    repo.run_json(&[], 1);
    // Forge the stored fail into a pass, as code under test could in a CI job. The forged record
    // is well formed, which the local lane shows by keeping it.
    repo.rewrite_records(|record| {
        if record["body"]["outcome"] == "failed" {
            record["body"]["outcome"] = json!("passed");
            record["body"]["tests"][0]["outcome"] = json!("passed");
        }
    });
    let status = repo.status_json();
    assert_eq!(status_checks(&status)[LATE_RETURN]["state"], "kept", "the forged pass is not a readable record: {status:#}");
    repo.clear_log();
    let document = commit_lane(&repo, 1);
    all_requested(&repo);
    assert_eq!(state_of(&document, LATE_RETURN), "failed", "{document:#}");
}

// behavior: It runs a Check with `Reuse: never`
#[test]
fn the_commit_lane_runs_a_never_reused_check() {
    let repo = Repo::sample();
    repo.replace(
        RETURNS_VERIFICATION,
        "  A return on the due date or earlier records no fine.\n",
        "  A return on the due date or earlier records no fine.\n  Reuse: never, the desk reads today's date\n",
    );
    let document = commit_lane(&repo, 0);
    assert_eq!(state_of(&document, ON_TIME_RETURN), "passed", "{document:#}");
    assert!(repo.requested_checks().contains(ON_TIME_RETURN));
}

// behavior: It runs lint first, and its output names lint as its first step
#[test]
fn the_commit_lane_names_lint_first() {
    let repo = Repo::sample();
    let output = repo.azimuth(&["run", "--lane", "commit"]);
    output.expect_status(0);
    // Progress may go to either stream, so the first line of each is looked at.
    let first_line = |text: &str| text.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or_default().to_lowercase();
    assert!(
        first_line(&output.stdout).contains("lint") || first_line(&output.stderr).contains("lint"),
        "the first line of the lane is not about lint:\n{}",
        output.text()
    );
    let document = commit_lane(&repo, 0);
    assert!(has(&document, "findings"), "the commit lane document has no findings: {document:#}");
}

fn with_a_finding() -> Repo {
    let repo = Repo::sample();
    repo.replace(
        LOAN_LIMIT_TESTS,
        "# Check: returned-book-frees-a-slot\n",
        "# Check: returned-book-frees-a-slot\n# Check: renewal-counts-as-one-loan\n",
    );
    repo
}

// behavior: It ends with failure on a finding that stops the merge
#[test]
fn the_commit_lane_fails_on_a_finding() {
    let repo = with_a_finding();
    let document = commit_lane(&repo, 1);
    assert_eq!(document["outcome"], "failure");
    assert_eq!(count(&document["findings"]), 1, "{document:#}");
    for finding in document["findings"].as_array().unwrap() {
        entry_has_kind_file_line_message(finding);
    }
}

// behavior: It ends with failure when any Check is failed or owed
#[test]
fn the_commit_lane_fails_on_a_failed_check() {
    let repo = Repo::sample();
    repo.replace(LATE_FINE_TESTS, "outcome: passed", "outcome: failed");
    let document = commit_lane(&repo, 1);
    assert_eq!(state_of(&document, LATE_RETURN), "failed");
}

// behavior: It ends with failure when any Check is failed or owed
#[test]
fn the_commit_lane_fails_on_an_owed_check() {
    let repo = Repo::sample();
    repo.need_facility("absent");
    let document = commit_lane(&repo, 1);
    for check in ALL_CHECKS {
        assert_eq!(state_of(&document, check), "owed", "{document:#}");
    }
    let local = repo.run_json(&[], 0);
    assert_eq!(local["outcome"], "success", "the same state passes the local lane");
}

// behavior: With a finding that stops the merge it still runs every Check, and ends with failure
#[test]
fn a_finding_does_not_stop_the_checks_of_the_commit_lane() {
    let repo = with_a_finding();
    let document = commit_lane(&repo, 1);
    all_requested(&repo);
    for check in ALL_CHECKS {
        assert_eq!(state_of(&document, check), "passed", "{document:#}");
    }
}

// behavior: On a reading error it stops before any Check runs
#[test]
fn the_commit_lane_stops_on_a_reading_error() {
    let repo = Repo::sample();
    repo.replace(LENDING_SPEC, "#### Scenario: sixth-loan-is-refused", "#### Scenario:");
    let output = repo.azimuth(&["run", "--lane", "commit", "--json"]);
    output.expect_status(2);
    assert_eq!(output.json()["format"], "error-1");
    assert!(repo.adapter_starts().is_empty());
    assert!(repo.probe_starts().is_empty());
}

// Conditions in the model: `docs/increments/contexts-conditions.md`.

/// A Requirement of its own, with no Scenario and so no Check, carries the finding. Every Check
/// of the sample stays free of it, so only the finding can fail the lane.
fn with_a_condition_finding() -> Repo {
    let repo = payouts();
    repo.append(
        PAYOUTS_SPEC,
        "\n### Requirement: payout-is-logged\nContext: payouts.speed=true\nEvery approved payout is written to the ledger.\nReason: the ledger is what finance trusts.\n",
    );
    repo
}

// behavior-contexts-conditions: A condition finding fails the commit lane
#[test]
fn a_condition_finding_fails_the_commit_lane_although_every_check_passes() {
    let repo = with_a_condition_finding();
    let document = commit_lane(&repo, 1);
    assert_eq!(document["outcome"], "failure", "{document:#}");
    let findings = document["findings"].as_array().cloned().unwrap_or_default();
    assert!(!findings_at(&findings, PAYOUTS_SPEC, None).is_empty(), "no finding names the specification: {document:#}");
    for finding in &findings {
        entry_has_kind_file_line_message(finding);
    }
    let requested = repo.requested_checks();
    for check in all_checks() {
        assert_eq!(state_of(&document, check), "passed", "{document:#}");
        assert!(requested.contains(check), "the lane skipped {check}");
    }
}

// Structure lint in the commit lane: step 16 of docs/increments/alpha-14-structure.md.

const CORE_RULE: &str = "only-tests-apparatus-and-global-units-reference-an-operation";

const TEST_KIND: &str = "\n[[kind]]\nname = \"test\"\nrole = \"test\"\nmatch = { path = \"tests/{Name}.txt\" }\nunit_name = \"{Name}\"\n";

/// The sample with the component `desk`, whose slice `Return` references the slice `Lend` at line 3,
/// which breaks the core rule. A test reaches both, so no other rule on code is broken. `managed`
/// is the key of the profile, and `rules` its further tables.
fn desk_with_a_structure_finding(managed: &str, rules: &str) -> Repo {
    let profile = format!("{managed}\n{}\n{GRAPH_KINDS}{TEST_KIND}{rules}", graph_builder_table("--document ../graph.json"));
    let repo = Repo::desk_with_profile(&profile, &[]);
    let unit = |name: &str, kind: &str, role: &str, folder: &str| {
        json!({ "name": name, "kind": kind, "role": role,
            "files": [{ "file": format!("{folder}/{name}.txt"), "first_line": 1, "last_line": 9 }] })
    };
    let reference = |from: &str, to: &str, folder: &str| {
        json!({ "from": from, "to": to, "file": format!("{folder}/{from}.txt"), "line": 3 })
    };
    repo.write_graph(
        "graph.json",
        &graph_document(json!({
            "units": [unit("Lend", "slice", "operation", "desk"), unit("Return", "slice", "operation", "desk"),
                unit("Reach", "test", "test", "tests")],
            "references": [reference("Return", "Lend", "desk"), reference("Reach", "Lend", "tests"),
                reference("Reach", "Return", "tests")]
        })),
    );
    repo
}

fn findings_of(document: &serde_json::Value) -> Vec<serde_json::Value> {
    document["findings"].as_array().cloned().unwrap_or_else(|| panic!("no findings list: {document:#}"))
}

/// The one structure finding of a document.
fn structure_finding(document: &serde_json::Value) -> serde_json::Value {
    let found: Vec<serde_json::Value> = findings_of(document).into_iter().filter(|finding| finding["kind"] == "structure").collect();
    assert_eq!(found.len(), 1, "not one structure finding: {document:#}");
    found[0].clone()
}

// behavior-alpha-14-structure: `azimuth run --lane commit` runs `azimuth lint` and then `azimuth structure lint`
#[test]
fn the_commit_lane_runs_lint_and_then_structure_lint() {
    let repo = desk_with_a_structure_finding("managed = [\".\"]", "");
    repo.replace(
        LOAN_LIMIT_TESTS,
        "# Check: returned-book-frees-a-slot\n",
        "# Check: returned-book-frees-a-slot\n# Check: renewal-counts-as-one-loan\n",
    );
    let document = commit_lane(&repo, 1);
    assert!(!repo.graph_builder_starts().is_empty(), "structure lint did not run");
    let findings = findings_of(&document);
    let kinds: Vec<bool> = findings.iter().map(|finding| finding["kind"] == "structure").collect();
    assert_eq!(kinds, [false, true], "the finding of lint, then the one of structure lint: {document:#}");
}

// behavior-alpha-14-structure: A structure finding inside a managed folder makes the commit lane end with failure, also when `azimuth lint` passes
#[test]
fn a_structure_finding_in_a_managed_folder_fails_the_commit_lane() {
    let repo = desk_with_a_structure_finding("managed = [\"desk\"]", "");
    repo.azimuth(&["lint"]).expect_status(0);
    let document = commit_lane(&repo, 1);
    assert_eq!(document["outcome"], "failure", "{document:#}");
    for check in ALL_CHECKS {
        assert_eq!(state_of(&document, check), "passed", "{document:#}");
    }
    assert_eq!(structure_finding(&document)["file"], "desk/Return.txt", "{document:#}");
    assert_eq!(findings_of(&document).len(), 1, "{document:#}");
}

// behavior-alpha-14-structure: A structure finding that only warns leaves the outcome of the commit lane unchanged
#[test]
fn a_structure_warning_leaves_the_commit_lane_as_it_was() {
    const WARNS: &str = "\n[[rule]]\nid = \"slices-use-no-slice\"\nsays = \"A slice uses no slice.\"\nlevel = \"warn\"\nforbidden = { reference = { from = { kind = \"slice\" }, to = { kind = \"slice\" } } }\n";
    // Outside the managed folders, the core rule and the rule both only warn.
    let outside = desk_with_a_structure_finding("", WARNS);
    let document = commit_lane(&outside, 0);
    assert_eq!(document["outcome"], "success", "{document:#}");
    let findings = findings_of(&document);
    assert_eq!(findings.len(), 2, "the warnings are not shown: {document:#}");
    assert!(findings.iter().all(|finding| finding["stops_merge"] == false), "{document:#}");

    // Inside one, a rule declared `level = "warn"` still only warns. The reference registers, so the
    // core rule says nothing about it.
    let inside = desk_with_a_structure_finding("managed = [\".\"]", WARNS);
    let graph = inside.beside("graph.json");
    let mut printed: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&graph).unwrap()).unwrap();
    printed["references"][0]["registers"] = json!(true);
    inside.write_graph("graph.json", &printed);
    let document = commit_lane(&inside, 0);
    assert_eq!(document["outcome"], "success", "{document:#}");
    assert_eq!(structure_finding(&document)["rule"], "slices-use-no-slice", "{document:#}");
}

// behavior-alpha-14-structure: In `run-1` of the commit lane a structure finding stands in `findings` with `kind` `structure`
#[test]
fn a_structure_finding_stands_in_the_findings_of_run_1() {
    let document = commit_lane(&desk_with_a_structure_finding("managed = [\".\"]", ""), 1);
    let finding = structure_finding(&document);
    entry_has_kind_file_line_message(&finding);
    assert_eq!(finding["file"], "desk/Return.txt", "{document:#}");
    assert_eq!(finding["line"], 3, "{document:#}");
    assert!(
        finding["message"].as_str().is_some_and(|message| message.contains("Only tests, apparatus and global units reference an operation.")),
        "{document:#}"
    );
}

// behavior-alpha-14-structure: Such an entry of `run-1` holds `rule` and `stops_merge`
#[test]
fn a_structure_finding_of_run_1_holds_its_rule_and_whether_it_stops_the_merge() {
    let document = commit_lane(&desk_with_a_structure_finding("managed = [\".\"]", ""), 1);
    let finding = structure_finding(&document);
    assert_eq!(finding["rule"], CORE_RULE, "{document:#}");
    assert_eq!(finding["stops_merge"], true, "{document:#}");
}

// behavior-alpha-14-structure: `azimuth run` with no lane runs no structure lint
#[test]
fn a_run_with_no_lane_runs_no_structure_lint() {
    let repo = desk_with_a_structure_finding("managed = [\".\"]", "");
    let document = repo.run_json(&[], 0);
    assert!(!has(&document, "findings"), "{document:#}");
    assert_eq!(repo.graph_builder_starts().len(), 1, "the local lane ran more than the planning read");
}
