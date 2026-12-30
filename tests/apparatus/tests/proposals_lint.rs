//! Section "Step 20. Lint of proposals" of docs/increments/alpha-14-structure.md.

use azimuth_tests::*;

const COPY: &str = "Partner keys are created by an owner of the account.\n";
const EDITED: &str = "Partner keys are created by any member of the account.\n";

/// A proposal with its five parts. `sources` is the text under the heading `Sources`.
fn proposal(sources: &str) -> String {
    format!(
        "# Proposal\n\n## Outcome\n\nA partner creates its own key.\n\n## Sources\n\n{sources}\n\n## Boundary\n\nKey rotation, row `key-rotation`.\n\n## Decisions\n\n- One key for each partner, not one for each user.\n\n## Approver\n\nThe project owner.\n"
    )
}

fn add_change(repo: &Repo, change: &str, sources: &str) {
    repo.write(&format!("azimuth/changes/{change}/proposal.md"), &proposal(sources));
}

/// The initiative folder, a path under `azimuth/initiatives/`, with a map that lists the changes.
fn add_initiative(repo: &Repo, initiative: &str, changes: &[&str]) {
    let rows: String = changes.iter().map(|change| format!("| {change} | the request | |\n")).collect();
    repo.write(
        &format!("azimuth/initiatives/{initiative}/map.md"),
        &format!("# Map\n\n| Change | Takes from the sources | After |\n| --- | --- | --- |\n{rows}"),
    );
}

fn expect_one_at(findings: &[serde_json::Value], file: &str) {
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert_eq!(findings_at(findings, file, None).len(), 1, "no finding at {file}: {findings:#?}");
}

fn expect_one_missing_path(findings: &[serde_json::Value], change: &str, path: &str) {
    expect_one_at(findings, &format!("azimuth/changes/{change}/proposal.md"));
    assert!(findings[0]["message"].as_str().is_some_and(|message| message.contains(path)), "the finding does not name {path}: {findings:#?}");
}

// behavior-alpha-14-structure: `azimuth lint` checks the proposal of a change folder at the top of `azimuth/changes/`
// behavior-alpha-14-structure: `azimuth lint` reports a path in the Sources part of a proposal that names no file
#[test]
fn a_path_in_the_sources_of_an_open_proposal_that_names_no_file_is_reported() {
    let repo = Repo::sample();
    add_change(&repo, "api-keys", "- `snapshots/request.md`, all of it.\n- `snapshots/decisions/one-key.md`, the decision.");
    repo.write("azimuth/changes/api-keys/snapshots/request.md", COPY);
    let findings = repo.lint_findings(1);
    expect_one_missing_path(&findings, "api-keys", "snapshots/decisions/one-key.md");
}

// behavior-alpha-14-structure: A proposal in `azimuth/changes/finished/` gives no finding
#[test]
fn a_finished_proposal_is_not_read_again() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-keys", &["api-keys", "key-rotation"]);
    repo.write("azimuth/initiatives/partner-keys/snapshots/request.md", COPY);
    let sources = "- `snapshots/request.md`, all of it.\n- `snapshots/missing.md`, all of it.";
    add_change(&repo, "finished/2026-12-01-api-keys", sources);
    repo.write("azimuth/changes/finished/2026-12-01-api-keys/snapshots/request.md", EDITED);
    add_change(&repo, "key-rotation", "- `snapshots/absent.md`, all of it.");
    let findings = repo.lint_findings(1);
    expect_one_missing_path(&findings, "key-rotation", "snapshots/absent.md");
}

// behavior-alpha-14-structure: `azimuth lint` reports a copy in a change's `snapshots/` that differs from its origin
#[test]
fn a_copy_that_differs_from_its_origin_is_reported() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-keys", &["api-keys"]);
    repo.write("azimuth/initiatives/partner-keys/snapshots/request.md", COPY);
    add_change(&repo, "api-keys", "- `snapshots/request.md`, all of it.");
    repo.write("azimuth/changes/api-keys/snapshots/request.md", &format!("{COPY}\n"));
    let findings = repo.lint_findings(1);
    expect_one_at(&findings, "azimuth/changes/api-keys/snapshots/request.md");
}

// behavior-alpha-14-structure: A copy that holds the same bytes as its origin, under the same path inside `snapshots/`, gives no finding
#[test]
fn a_copy_with_the_bytes_of_its_origin_is_not_reported() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-keys", &["api-keys"]);
    repo.write("azimuth/initiatives/partner-keys/snapshots/decisions/one-key.md", COPY);
    repo.write("azimuth/initiatives/partner-keys/snapshots/request.md", COPY);
    add_change(&repo, "api-keys", "- `snapshots/decisions/one-key.md`, the decision.\n- `snapshots/request.md`, all of it.");
    repo.write("azimuth/changes/api-keys/snapshots/decisions/one-key.md", COPY);
    repo.write("azimuth/changes/api-keys/snapshots/request.md", COPY);
    assert!(repo.lint_findings(0).is_empty());

    repo.write("azimuth/changes/api-keys/snapshots/decisions/one-key.md", EDITED);
    let findings = repo.lint_findings(1);
    expect_one_at(&findings, "azimuth/changes/api-keys/snapshots/decisions/one-key.md");
}

// behavior-alpha-14-structure: The copy is compared with the file under the same path in `snapshots/` of the initiative whose map lists the change
#[test]
fn the_origin_is_in_the_initiative_whose_map_lists_the_change() {
    let repo = Repo::sample();
    add_initiative(&repo, "instant-payouts", &["instant-sending"]);
    add_initiative(&repo, "partner-keys", &["api-keys"]);
    repo.write("azimuth/initiatives/instant-payouts/snapshots/request.md", EDITED);
    repo.write("azimuth/initiatives/partner-keys/snapshots/request.md", COPY);
    for change in ["api-keys", "instant-sending"] {
        add_change(&repo, change, "- `snapshots/request.md`, all of it.");
        repo.write(&format!("azimuth/changes/{change}/snapshots/request.md"), COPY);
    }
    let findings = repo.lint_findings(1);
    expect_one_at(&findings, "azimuth/changes/instant-sending/snapshots/request.md");
}

// behavior-alpha-14-structure: A copy that differs from its origin in an initiative under `initiatives/finished/` is reported
#[test]
fn a_copy_is_compared_with_an_origin_in_a_finished_initiative() {
    let repo = Repo::sample();
    add_initiative(&repo, "finished/2026-12-01-partner-keys", &["api-keys"]);
    repo.write("azimuth/initiatives/finished/2026-12-01-partner-keys/snapshots/request.md", COPY);
    add_change(&repo, "api-keys", "- `snapshots/request.md`, all of it.");
    repo.write("azimuth/changes/api-keys/snapshots/request.md", EDITED);
    let findings = repo.lint_findings(1);
    expect_one_at(&findings, "azimuth/changes/api-keys/snapshots/request.md");
}

// behavior-alpha-14-structure: A snapshot of a change with no initiative, which has no origin, gives no finding for a copy
#[test]
fn a_source_of_a_change_with_no_initiative_is_not_compared() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-keys", &["key-rotation"]);
    repo.write("azimuth/initiatives/partner-keys/snapshots/request.md", COPY);
    for change in ["api-keys", "key-rotation"] {
        add_change(&repo, change, "- `snapshots/request.md`, all of it.");
        repo.write(&format!("azimuth/changes/{change}/snapshots/request.md"), EDITED);
    }
    let findings = repo.lint_findings(1);
    expect_one_at(&findings, "azimuth/changes/key-rotation/snapshots/request.md");
}

// behavior-alpha-14-structure: The path is read from the change folder
#[test]
fn a_path_is_read_from_the_change_folder() {
    let repo = Repo::sample();
    repo.write("azimuth/changes/api-keys/snapshots/request.md", COPY);
    add_change(&repo, "api-keys", "- `snapshots/request.md`, all of it.");
    assert!(repo.lint_findings(0).is_empty());

    // The file is there when the path is read from the root of the repository.
    repo.write("snapshots/absent.md", COPY);
    add_change(&repo, "api-keys", "- `snapshots/request.md`, all of it.\n- `snapshots/absent.md`, the limit.");
    let findings = repo.lint_findings(1);
    expect_one_missing_path(&findings, "api-keys", "snapshots/absent.md");
}

// behavior-alpha-14-structure: A path in the Sources part that is not written in backticks is not checked
#[test]
fn a_path_without_backticks_is_not_checked() {
    let repo = Repo::sample();
    add_change(&repo, "api-keys", "- snapshots/plain.md, all of it.\n- [the note](snapshots/linked.md).\n- `snapshots/quoted.md`, all of it.");
    let findings = repo.lint_findings(1);
    expect_one_missing_path(&findings, "api-keys", "snapshots/quoted.md");
}

// behavior-alpha-14-structure: A backticked text with no `/` in the Sources part, such as a map row's name, is not checked
#[test]
fn a_backticked_text_without_a_slash_is_not_checked() {
    let repo = Repo::sample();
    add_change(&repo, "api-keys", "- The row `partner-routes`, and `request.md`.\n- `snapshots/quoted.md`, all of it.");
    let findings = repo.lint_findings(1);
    expect_one_missing_path(&findings, "api-keys", "snapshots/quoted.md");
}

// behavior-alpha-14-structure: A path outside the text under the heading `Sources` that names no file gives no finding
#[test]
fn a_path_outside_the_sources_part_is_not_checked() {
    let repo = Repo::sample();
    add_change(&repo, "api-keys", "- `snapshots/quoted.md`, all of it.");
    let text = repo
        .read("azimuth/changes/api-keys/proposal.md")
        .replace("A partner creates its own key.", "A partner creates its own key, see `snapshots/in-outcome.md`.")
        .replace("Key rotation,", "Key rotation, `snapshots/in-boundary.md`,")
        .replace("The project owner.", "The project owner, see `snapshots/in-approver.md`.");
    repo.write("azimuth/changes/api-keys/proposal.md", &text);
    let findings = repo.lint_findings(1);
    expect_one_missing_path(&findings, "api-keys", "snapshots/quoted.md");
}

// behavior-alpha-14-structure: A backticked route or address in the Sources part, such as `POST /api/payouts`, is not checked
#[test]
fn a_backticked_route_or_address_is_not_checked() {
    let repo = Repo::sample();
    repo.write("azimuth/changes/api-keys/snapshots/request.md", COPY);
    let sources = "- `snapshots/request.md`, all of it.\n- The route `POST /api/payouts`.\n- The terms at `https://example.com/terms`.";
    add_change(&repo, "api-keys", sources);
    let findings = repo.lint_findings(0);
    assert!(findings.is_empty(), "{findings:#?}");
}

// behavior-alpha-14-intent-and-views: A change folder's `snapshots/initiative.md` that differs from the initiative's `initiative.md` gives no finding
#[test]
fn the_copy_of_the_initiative_is_not_compared_with_the_initiative() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-keys", &["api-keys"]);
    repo.write("azimuth/initiatives/partner-keys/initiative.md", EDITED);
    repo.write("azimuth/initiatives/partner-keys/snapshots/request.md", COPY);
    add_change(&repo, "api-keys", "- `snapshots/initiative.md`, all of it.\n- `snapshots/request.md`, all of it.");
    repo.write("azimuth/changes/api-keys/snapshots/initiative.md", COPY);
    // A copy that is compared differs too, so the folder is known to be read.
    repo.write("azimuth/changes/api-keys/snapshots/request.md", EDITED);
    let findings = repo.lint_findings(1);
    expect_one_at(&findings, "azimuth/changes/api-keys/snapshots/request.md");
}

// behavior-alpha-14-intent-and-views: A change folder's `snapshots/initiative.md` that differs from the initiative's `initiative.md` gives no finding
#[test]
fn the_copy_of_the_initiative_is_not_compared_with_a_file_of_the_same_path() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-keys", &["api-keys"]);
    repo.write("azimuth/initiatives/partner-keys/initiative.md", EDITED);
    repo.write("azimuth/initiatives/partner-keys/snapshots/initiative.md", EDITED);
    repo.write("azimuth/initiatives/partner-keys/snapshots/request.md", COPY);
    add_change(&repo, "api-keys", "- `snapshots/initiative.md`, all of it.\n- `snapshots/request.md`, all of it.");
    repo.write("azimuth/changes/api-keys/snapshots/initiative.md", COPY);
    repo.write("azimuth/changes/api-keys/snapshots/request.md", EDITED);
    let findings = repo.lint_findings(1);
    expect_one_at(&findings, "azimuth/changes/api-keys/snapshots/request.md");
}

// behavior-alpha-14-intent-and-views: A change folder's `snapshots/initiative.md` with no `snapshots/initiative.md` in the initiative gives no finding
#[test]
fn the_copy_of_the_initiative_needs_no_origin() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-keys", &["api-keys"]);
    repo.write("azimuth/initiatives/partner-keys/snapshots/request.md", COPY);
    add_change(&repo, "api-keys", "- `snapshots/initiative.md`, all of it.\n- `snapshots/request.md`, all of it.");
    repo.write("azimuth/changes/api-keys/snapshots/initiative.md", COPY);
    repo.write("azimuth/changes/api-keys/snapshots/request.md", EDITED);
    let findings = repo.lint_findings(1);
    expect_one_at(&findings, "azimuth/changes/api-keys/snapshots/request.md");
}

// behavior-alpha-14-intent-and-views: A backticked text in the Sources part that starts with `sources/` and names no file gives no finding
#[test]
fn a_text_that_starts_with_sources_is_no_path() {
    let repo = Repo::sample();
    add_change(&repo, "api-keys", "- `sources/request.md`, all of it.\n- `snapshots/quoted.md`, all of it.");
    let findings = repo.lint_findings(1);
    expect_one_missing_path(&findings, "api-keys", "snapshots/quoted.md");
}

// behavior-alpha-14-intent-and-views: A path `snapshots/initiative.md` in the Sources part with no such file in the change folder is reported
#[test]
fn a_missing_copy_of_the_initiative_is_reported() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-keys", &["api-keys"]);
    repo.write("azimuth/initiatives/partner-keys/initiative.md", COPY);
    add_change(&repo, "api-keys", "- `snapshots/initiative.md`, all of it.");
    let findings = repo.lint_findings(1);
    expect_one_missing_path(&findings, "api-keys", "snapshots/initiative.md");
}
