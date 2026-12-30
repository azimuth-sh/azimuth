//! Step 44 of docs/increments/alpha-14-intent-and-views.md: `stops_merge` in `lint-1`.

use azimuth_tests::*;

const UNKNOWN_CHECK: &str = "renewal-counts-as-one-loan";
const TRACKED: &str = ".azimuth/fake-pass.json";
const LOAN_REASON: &str = "Reason: a borrower who keeps many books leaves none for the others.\n";

/// The findings of a tree that breaks three unrelated rules, so that they come from different
/// parts of lint: a marker, the model and a tracked file. None is about a view.
fn findings_of_several_kinds() -> Vec<serde_json::Value> {
    let repo = Repo::sample();
    repo.replace(
        LOAN_LIMIT_TESTS,
        "# Check: returned-book-frees-a-slot\n",
        &format!("# Check: returned-book-frees-a-slot\n# Check: {UNKNOWN_CHECK}\n"),
    );
    repo.replace(LENDING_SPEC, LOAN_REASON, "");
    repo.write(TRACKED, "{}\n");
    repo.git(&["add", "-f", TRACKED]);
    let findings = repo.lint_findings(1);
    for file in [LOAN_LIMIT_TESTS, LENDING_SPEC, TRACKED] {
        assert!(!findings_at(&findings, file, None).is_empty(), "no finding at {file}: {findings:#?}");
    }
    findings
}

// behavior-alpha-14-intent-and-views: Each finding of `lint-1` has `stops_merge`
#[test]
fn each_finding_has_stops_merge() {
    for finding in findings_of_several_kinds() {
        assert!(finding["stops_merge"].is_boolean(), "no boolean `stops_merge`: {finding:#}");
    }
}

// behavior-alpha-14-intent-and-views: `stops_merge` is `true` on each finding that is not about a view
#[test]
fn a_finding_that_is_not_about_a_view_stops_the_merge() {
    for finding in findings_of_several_kinds() {
        assert_eq!(finding["stops_merge"], true, "{finding:#}");
    }
}

// behavior-alpha-14-intent-and-views: Under `azimuth lint --all --json` each finding has `stops_merge` beside `repository`
#[test]
fn under_all_each_finding_has_stops_merge_beside_its_repository() {
    let workspace = Workspace::new();
    workspace.cli_mounts_only_its_folders();
    workspace.cli.write("tools/build.txt", "a file under no mount\n");
    workspace.model_names_cli();
    workspace.model_mounts_only_its_folders();
    workspace.model.write("NOTES.md", "a file under no mount\n");
    let output = workspace.model.azimuth(&["lint", "--all", "--json"]);
    output.expect_status(1);
    let document = output.json();
    let findings = document["findings"].as_array().cloned().unwrap_or_else(|| panic!("no findings list: {document:#}"));
    for repository in [MODEL_REPOSITORY, CODE_REPOSITORY] {
        assert!(findings.iter().any(|finding| finding["repository"] == repository), "no finding of {repository}: {document:#}");
    }
    for finding in &findings {
        assert!(finding["repository"].is_string(), "{finding:#}");
        assert_eq!(finding["stops_merge"], true, "{finding:#}");
    }
}
