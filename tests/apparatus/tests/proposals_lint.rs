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
    add_change(&repo, "api-keys", "- `sources/request.md`, all of it.\n- `sources/decisions/one-key.md`, the decision.");
    repo.write("azimuth/changes/api-keys/sources/request.md", COPY);
    let findings = repo.lint_findings(1);
    expect_one_missing_path(&findings, "api-keys", "sources/decisions/one-key.md");
}

// behavior-alpha-14-structure: The finding for a path in the Sources part that names no file has the kind `proposal source names no file`
#[test]
fn a_missing_path_has_the_kind_of_a_proposal_source() {
    let repo = Repo::sample();
    add_change(&repo, "api-keys", "- `sources/request.md`, all of it.");
    let findings = repo.lint_findings(1);
    expect_one_kind_at(&findings, "proposal source names no file", "azimuth/changes/api-keys/proposal.md", None);
}

// behavior-alpha-14-structure: A proposal in `azimuth/changes/finished/` gives no finding
#[test]
fn a_finished_proposal_is_not_read_again() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-keys", &["api-keys", "key-rotation"]);
    repo.write("azimuth/initiatives/partner-keys/sources/request.md", COPY);
    let sources = "- `sources/request.md`, all of it.\n- `sources/missing.md`, all of it.";
    add_change(&repo, "finished/2026-12-01-api-keys", sources);
    repo.write("azimuth/changes/finished/2026-12-01-api-keys/sources/request.md", EDITED);
    add_change(&repo, "key-rotation", "- `sources/absent.md`, all of it.");
    let findings = repo.lint_findings(1);
    expect_one_missing_path(&findings, "key-rotation", "sources/absent.md");
}

// behavior-alpha-14-structure: `azimuth lint` reports a copy in a change's `sources/` that differs from its origin
#[test]
fn a_copy_that_differs_from_its_origin_is_reported() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-keys", &["api-keys"]);
    repo.write("azimuth/initiatives/partner-keys/sources/request.md", COPY);
    add_change(&repo, "api-keys", "- `sources/request.md`, all of it.");
    repo.write("azimuth/changes/api-keys/sources/request.md", &format!("{COPY}\n"));
    let findings = repo.lint_findings(1);
    expect_one_at(&findings, "azimuth/changes/api-keys/sources/request.md");
}

// behavior-alpha-14-structure: A copy that holds the same bytes as its origin, under the same path inside `sources/`, gives no finding
#[test]
fn a_copy_with_the_bytes_of_its_origin_is_not_reported() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-keys", &["api-keys"]);
    repo.write("azimuth/initiatives/partner-keys/sources/decisions/one-key.md", COPY);
    repo.write("azimuth/initiatives/partner-keys/sources/request.md", COPY);
    add_change(&repo, "api-keys", "- `sources/decisions/one-key.md`, the decision.\n- `sources/request.md`, all of it.");
    repo.write("azimuth/changes/api-keys/sources/decisions/one-key.md", COPY);
    repo.write("azimuth/changes/api-keys/sources/request.md", COPY);
    assert!(repo.lint_findings(0).is_empty());

    repo.write("azimuth/changes/api-keys/sources/decisions/one-key.md", EDITED);
    let findings = repo.lint_findings(1);
    expect_one_at(&findings, "azimuth/changes/api-keys/sources/decisions/one-key.md");
}

// behavior-alpha-14-structure: The copy is compared with the file under the same path in `sources/` of the initiative whose map lists the change
#[test]
fn the_origin_is_in_the_initiative_whose_map_lists_the_change() {
    let repo = Repo::sample();
    add_initiative(&repo, "instant-payouts", &["instant-sending"]);
    add_initiative(&repo, "partner-keys", &["api-keys"]);
    repo.write("azimuth/initiatives/instant-payouts/sources/request.md", EDITED);
    repo.write("azimuth/initiatives/partner-keys/sources/request.md", COPY);
    for change in ["api-keys", "instant-sending"] {
        add_change(&repo, change, "- `sources/request.md`, all of it.");
        repo.write(&format!("azimuth/changes/{change}/sources/request.md"), COPY);
    }
    let findings = repo.lint_findings(1);
    expect_one_at(&findings, "azimuth/changes/instant-sending/sources/request.md");
}

// behavior-alpha-14-structure: A copy that differs from its origin in an initiative under `initiatives/finished/` is reported
#[test]
fn a_copy_is_compared_with_an_origin_in_a_finished_initiative() {
    let repo = Repo::sample();
    add_initiative(&repo, "finished/2026-12-01-partner-keys", &["api-keys"]);
    repo.write("azimuth/initiatives/finished/2026-12-01-partner-keys/sources/request.md", COPY);
    add_change(&repo, "api-keys", "- `sources/request.md`, all of it.");
    repo.write("azimuth/changes/api-keys/sources/request.md", EDITED);
    let findings = repo.lint_findings(1);
    expect_one_at(&findings, "azimuth/changes/api-keys/sources/request.md");
}

// behavior-alpha-14-structure: A snapshot of a change with no initiative, which has no origin, gives no finding for a copy
#[test]
fn a_source_of_a_change_with_no_initiative_is_not_compared() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-keys", &["key-rotation"]);
    repo.write("azimuth/initiatives/partner-keys/sources/request.md", COPY);
    for change in ["api-keys", "key-rotation"] {
        add_change(&repo, change, "- `sources/request.md`, all of it.");
        repo.write(&format!("azimuth/changes/{change}/sources/request.md"), EDITED);
    }
    let findings = repo.lint_findings(1);
    expect_one_at(&findings, "azimuth/changes/key-rotation/sources/request.md");
}

// behavior-alpha-14-structure: The path is read from the change folder
#[test]
fn a_path_is_read_from_the_change_folder() {
    let repo = Repo::sample();
    repo.write("azimuth/changes/api-keys/sources/request.md", COPY);
    add_change(&repo, "api-keys", "- `sources/request.md`, all of it.");
    assert!(repo.lint_findings(0).is_empty());

    // The file is there when the path is read from the root of the repository.
    repo.write("sources/absent.md", COPY);
    add_change(&repo, "api-keys", "- `sources/request.md`, all of it.\n- `sources/absent.md`, the limit.");
    let findings = repo.lint_findings(1);
    expect_one_missing_path(&findings, "api-keys", "sources/absent.md");
}

// behavior-alpha-14-structure: A path in the Sources part that is not written in backticks is not checked
#[test]
fn a_path_without_backticks_is_not_checked() {
    let repo = Repo::sample();
    add_change(&repo, "api-keys", "- sources/plain.md, all of it.\n- [the note](sources/linked.md).\n- `sources/quoted.md`, all of it.");
    let findings = repo.lint_findings(1);
    expect_one_missing_path(&findings, "api-keys", "sources/quoted.md");
}

// behavior-alpha-14-structure: A backticked text with no `/` in the Sources part, such as a map row's name, is not checked
#[test]
fn a_backticked_text_without_a_slash_is_not_checked() {
    let repo = Repo::sample();
    add_change(&repo, "api-keys", "- The row `partner-routes`, and `request.md`.\n- `sources/quoted.md`, all of it.");
    let findings = repo.lint_findings(1);
    expect_one_missing_path(&findings, "api-keys", "sources/quoted.md");
}

// behavior-alpha-14-structure: A path outside the text under the heading `Sources` that names no file gives no finding
#[test]
fn a_path_outside_the_sources_part_is_not_checked() {
    let repo = Repo::sample();
    add_change(&repo, "api-keys", "- `sources/quoted.md`, all of it.");
    let text = repo
        .read("azimuth/changes/api-keys/proposal.md")
        .replace("A partner creates its own key.", "A partner creates its own key, see `sources/in-outcome.md`.")
        .replace("Key rotation,", "Key rotation, `sources/in-boundary.md`,")
        .replace("The project owner.", "The project owner, see `sources/in-approver.md`.");
    repo.write("azimuth/changes/api-keys/proposal.md", &text);
    let findings = repo.lint_findings(1);
    expect_one_missing_path(&findings, "api-keys", "sources/quoted.md");
}

// behavior-alpha-14-structure: A backticked route or address in the Sources part, such as `POST /api/payouts`, is not checked
#[test]
fn a_backticked_route_or_address_is_not_checked() {
    let repo = Repo::sample();
    repo.write("azimuth/changes/api-keys/sources/request.md", COPY);
    let sources = "- `sources/request.md`, all of it.\n- The route `POST /api/payouts`.\n- The terms at `https://example.com/terms`.";
    add_change(&repo, "api-keys", sources);
    let findings = repo.lint_findings(0);
    assert!(findings.is_empty(), "{findings:#?}");
}

// behavior-alpha-14-intent-and-views: A change folder's `sources/initiative.md` that differs from the initiative's `initiative.md` gives no finding
#[test]
fn the_copy_of_the_initiative_is_not_compared_with_the_initiative() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-keys", &["api-keys"]);
    repo.write("azimuth/initiatives/partner-keys/initiative.md", EDITED);
    repo.write("azimuth/initiatives/partner-keys/sources/request.md", COPY);
    add_change(&repo, "api-keys", "- `sources/initiative.md`, all of it.\n- `sources/request.md`, all of it.");
    repo.write("azimuth/changes/api-keys/sources/initiative.md", COPY);
    // A copy that is compared differs too, so the folder is known to be read.
    repo.write("azimuth/changes/api-keys/sources/request.md", EDITED);
    let findings = repo.lint_findings(1);
    expect_one_at(&findings, "azimuth/changes/api-keys/sources/request.md");
}

// behavior-alpha-14-intent-and-views: A change folder's `sources/initiative.md` that differs from the initiative's `initiative.md` gives no finding
#[test]
fn the_copy_of_the_initiative_is_not_compared_with_a_file_of_the_same_path() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-keys", &["api-keys"]);
    repo.write("azimuth/initiatives/partner-keys/initiative.md", EDITED);
    repo.write("azimuth/initiatives/partner-keys/sources/initiative.md", EDITED);
    repo.write("azimuth/initiatives/partner-keys/sources/request.md", COPY);
    add_change(&repo, "api-keys", "- `sources/initiative.md`, all of it.\n- `sources/request.md`, all of it.");
    repo.write("azimuth/changes/api-keys/sources/initiative.md", COPY);
    repo.write("azimuth/changes/api-keys/sources/request.md", EDITED);
    let findings = repo.lint_findings(1);
    expect_one_at(&findings, "azimuth/changes/api-keys/sources/request.md");
}

// behavior-alpha-14-intent-and-views: A change folder's `sources/initiative.md` with no `sources/initiative.md` in the initiative gives no finding
#[test]
fn the_copy_of_the_initiative_needs_no_origin() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-keys", &["api-keys"]);
    repo.write("azimuth/initiatives/partner-keys/sources/request.md", COPY);
    add_change(&repo, "api-keys", "- `sources/initiative.md`, all of it.\n- `sources/request.md`, all of it.");
    repo.write("azimuth/changes/api-keys/sources/initiative.md", COPY);
    repo.write("azimuth/changes/api-keys/sources/request.md", EDITED);
    let findings = repo.lint_findings(1);
    expect_one_at(&findings, "azimuth/changes/api-keys/sources/request.md");
}

// behavior-alpha-14-intent-and-views: A backticked text in the Sources part that starts with `snapshots/` and names no file gives no finding
#[test]
fn a_text_that_starts_with_snapshots_is_no_path() {
    let repo = Repo::sample();
    add_change(&repo, "api-keys", "- `snapshots/request.md`, all of it.\n- `sources/quoted.md`, all of it.");
    let findings = repo.lint_findings(1);
    expect_one_missing_path(&findings, "api-keys", "sources/quoted.md");
}

// behavior-alpha-14-intent-and-views: A path `sources/initiative.md` in the Sources part with no such file in the change folder is reported
#[test]
fn a_missing_copy_of_the_initiative_is_reported() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-keys", &["api-keys"]);
    repo.write("azimuth/initiatives/partner-keys/initiative.md", COPY);
    add_change(&repo, "api-keys", "- `sources/initiative.md`, all of it.");
    let findings = repo.lint_findings(1);
    expect_one_missing_path(&findings, "api-keys", "sources/initiative.md");
}

/// Child initiatives: section "Step 45b" of docs/increments/alpha-14-intent-and-views.md. A row
/// `initiative <name>` goes to `add_initiative` as the name of the row.
const CYCLE: &str = "initiative cycle";
const TWO_MAPS: &str = "child in two maps";
const DIFFERS: &str = "copy differs from its origin";

fn of_kind<'a>(findings: &'a [serde_json::Value], kind: &str) -> Vec<&'a serde_json::Value> {
    findings.iter().filter(|finding| finding["kind"] == kind).collect()
}

fn message(finding: &serde_json::Value) -> &str {
    finding["message"].as_str().unwrap_or_default()
}

fn expect_one_kind_at(findings: &[serde_json::Value], kind: &str, file: &str, line: Option<u64>) {
    expect_one_at(findings, file);
    assert_eq!(findings[0]["kind"], kind, "{findings:#?}");
    if let Some(line) = line {
        assert_eq!(findings[0]["line"], line, "{findings:#?}");
    }
}

fn map_of(initiative: &str) -> String {
    format!("azimuth/initiatives/{initiative}/map.md")
}

fn snapshot_of(initiative: &str, name: &str) -> String {
    format!("azimuth/initiatives/{initiative}/sources/{name}")
}

/// A cycle of two initiatives that no other row of a test names, so the maps are known to be read.
fn add_control_cycle(repo: &Repo) {
    add_initiative(repo, "control-east", &["initiative control-west"]);
    add_initiative(repo, "control-west", &["initiative control-east"]);
}

fn expect_only_the_control_cycle(findings: &[serde_json::Value]) {
    expect_one_kind_at(findings, CYCLE, &map_of("control-east"), None);
}

/// A child whose copy differs from its parent's, so the copies of children are known to be read.
fn add_control_child(repo: &Repo) {
    add_initiative(repo, "control-parent", &["initiative control-child"]);
    add_initiative(repo, "control-child", &[]);
    repo.write(&snapshot_of("control-parent", "terms.md"), COPY);
    repo.write(&snapshot_of("control-child", "terms.md"), EDITED);
}

fn expect_only_the_control_child(findings: &[serde_json::Value]) {
    expect_one_kind_at(findings, DIFFERS, &snapshot_of("control-child", "terms.md"), None);
}

/// A child that two maps name, so the rows of maps are known to be read.
fn add_control_two_maps(repo: &Repo) {
    add_initiative(repo, "control-north", &["initiative control-shared"]);
    add_initiative(repo, "control-south", &["initiative control-shared"]);
}

fn expect_only_the_control_two_maps(findings: &[serde_json::Value]) {
    expect_one_kind_at(findings, TWO_MAPS, &map_of("control-north"), None);
    assert!(message(&findings[0]).contains("control-shared"), "{findings:#?}");
}

// behavior-alpha-14-intent-and-views: `azimuth lint` reports two open initiatives whose maps name each other in rows `initiative <name>`
#[test]
fn two_initiatives_that_name_each_other_are_reported() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-keys", &["initiative partner-billing"]);
    add_initiative(&repo, "partner-billing", &["api-keys", "initiative partner-keys"]);
    let findings = repo.lint_findings(1);
    expect_one_kind_at(&findings, CYCLE, &map_of("partner-billing"), Some(6));
}

// behavior-alpha-14-intent-and-views: `azimuth lint` reports a cycle of three open initiatives, each named in the map of the one before
#[test]
fn a_cycle_of_three_initiatives_is_reported() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-billing", &["api-keys", "initiative partner-limits"]);
    add_initiative(&repo, "partner-limits", &["initiative partner-keys"]);
    add_initiative(&repo, "partner-keys", &["initiative partner-billing"]);
    let findings = repo.lint_findings(1);
    expect_one_kind_at(&findings, CYCLE, &map_of("partner-billing"), Some(6));
}

// behavior-alpha-14-intent-and-views: `azimuth lint` reports a row of a map that names the initiative of that map
#[test]
fn a_row_that_names_its_own_initiative_is_reported() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-keys", &["api-keys", "initiative partner-keys"]);
    let findings = repo.lint_findings(1);
    expect_one_kind_at(&findings, CYCLE, &map_of("partner-keys"), Some(6));
    assert!(message(&findings[0]).contains("partner-keys"), "{findings:#?}");
}

// behavior-alpha-14-intent-and-views: A cycle gives one finding, which names every initiative of the cycle
#[test]
fn a_cycle_is_one_finding_that_names_its_initiatives_in_the_order_of_the_rows() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-billing", &["initiative partner-limits"]);
    add_initiative(&repo, "partner-limits", &["initiative partner-keys"]);
    add_initiative(&repo, "partner-keys", &["initiative partner-billing"]);
    let findings = repo.lint_findings(1);
    assert_eq!(findings.len(), 1, "{findings:#?}");
    let text = message(&findings[0]);
    let order = ["partner-billing", "partner-limits", "partner-keys"];
    let follows_the_rows = (0..order.len()).any(|start| {
        let mut rest = text;
        (0..order.len()).all(|step| {
            let name = order[(start + step) % order.len()];
            rest.find(name).map(|at| rest = &rest[at + name.len()..]).is_some()
        })
    });
    assert!(follows_the_rows, "the message does not name {order:?} in the order of the rows: {text}");
}

// behavior-alpha-14-intent-and-views: The finding for a cycle makes `azimuth lint` end with status 1
#[test]
fn a_cycle_makes_lint_end_with_status_1() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-keys", &["initiative partner-billing"]);
    add_initiative(&repo, "partner-billing", &["initiative partner-keys"]);
    repo.azimuth(&["lint"]).expect_status(1);
}

// behavior-alpha-14-intent-and-views: A tree of three levels, a parent with a child that has a child of its own, gives no finding
#[test]
fn a_tree_of_three_levels_is_not_reported() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-platform", &["initiative partner-payouts"]);
    add_initiative(&repo, "partner-payouts", &["initiative payout-currencies"]);
    add_initiative(&repo, "payout-currencies", &["api-keys"]);
    add_control_cycle(&repo);
    expect_only_the_control_cycle(&repo.lint_findings(1));
}

// behavior-alpha-14-intent-and-views: Two parents' rows that reach one initiative by different paths, with no row back, give no cycle finding
#[test]
fn two_paths_to_one_initiative_are_no_cycle() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-platform", &["initiative partner-keys", "initiative partner-billing"]);
    add_initiative(&repo, "partner-keys", &["initiative payout-currencies"]);
    add_initiative(&repo, "partner-billing", &["initiative payout-currencies"]);
    add_initiative(&repo, "payout-currencies", &["api-keys"]);
    add_control_cycle(&repo);
    let findings = repo.lint_findings(1);
    let cycles = of_kind(&findings, CYCLE);
    assert_eq!(cycles.len(), 1, "{findings:#?}");
    assert!(cycles[0]["file"].as_str().is_some_and(|file| file.ends_with(&map_of("control-east"))), "{findings:#?}");
}

// behavior-alpha-14-intent-and-views: A row `initiative <name>` with no folder `azimuth/initiatives/<name>/` gives no finding
#[test]
fn a_row_that_names_an_initiative_with_no_folder_is_not_reported() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-platform", &["initiative payout-currencies"]);
    add_control_cycle(&repo);
    expect_only_the_control_cycle(&repo.lint_findings(1));
}

// behavior-alpha-14-intent-and-views: A map under `azimuth/initiatives/finished/` is not read for cycles
#[test]
fn a_finished_map_is_not_read_for_cycles() {
    let repo = Repo::sample();
    add_initiative(&repo, "finished/2026-12-01-partner-keys", &["initiative partner-billing"]);
    add_initiative(&repo, "partner-billing", &["initiative partner-keys"]);
    add_initiative(&repo, "finished/2026-12-01-partner-limits", &["initiative partner-limits"]);
    add_control_cycle(&repo);
    expect_only_the_control_cycle(&repo.lint_findings(1));
}

// behavior-alpha-14-intent-and-views: A row `initiative <name>` does not list a change called `<name>` for copy lint
#[test]
fn guard_a_row_of_a_child_initiative_lists_no_change() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-platform", &["initiative api-keys"]);
    add_initiative(&repo, "partner-billing", &["key-rotation"]);
    for (initiative, change) in [("partner-platform", "api-keys"), ("partner-billing", "key-rotation")] {
        repo.write(&snapshot_of(initiative, "request.md"), COPY);
        add_change(&repo, change, "- `sources/request.md`, all of it.");
        repo.write(&format!("azimuth/changes/{change}/sources/request.md"), EDITED);
    }
    let findings = repo.lint_findings(1);
    expect_one_at(&findings, "azimuth/changes/key-rotation/sources/request.md");
}

// behavior-alpha-14-intent-and-views: `azimuth lint` reports a copy in the `sources/` of an open child initiative that differs from the file under the same path in its parent's `sources/`
#[test]
fn a_copy_of_a_child_that_differs_from_its_parents_is_reported() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-platform", &["initiative partner-keys"]);
    add_initiative(&repo, "partner-keys", &["api-keys"]);
    repo.write(&snapshot_of("partner-platform", "terms/limits.md"), COPY);
    repo.write(&snapshot_of("partner-keys", "terms/limits.md"), EDITED);
    let findings = repo.lint_findings(1);
    expect_one_kind_at(&findings, DIFFERS, &snapshot_of("partner-keys", "terms/limits.md"), None);
}

// behavior-alpha-14-intent-and-views: A copy in a child's `sources/` with the bytes of its origin in the parent gives no finding
#[test]
fn a_copy_of_a_child_with_the_bytes_of_its_origin_is_not_reported() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-platform", &["initiative partner-keys"]);
    add_initiative(&repo, "partner-keys", &["api-keys"]);
    repo.write(&snapshot_of("partner-platform", "request.md"), COPY);
    repo.write(&snapshot_of("partner-keys", "request.md"), COPY);
    add_control_child(&repo);
    expect_only_the_control_child(&repo.lint_findings(1));
}

// behavior-alpha-14-intent-and-views: A file in a child's `sources/` is never compared with the parent's `initiative.md`
#[test]
fn a_childs_file_is_never_compared_with_the_parents_initiative() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-platform", &["initiative partner-keys"]);
    add_initiative(&repo, "partner-keys", &["api-keys"]);
    repo.write("azimuth/initiatives/partner-platform/initiative.md", EDITED);
    repo.write(&snapshot_of("partner-keys", "initiative.md"), COPY);
    add_control_child(&repo);
    expect_only_the_control_child(&repo.lint_findings(1));
}

// behavior-alpha-14-intent-and-views: A child's `sources/initiative.md` that differs from `sources/initiative.md` in the parent is reported, as any other copy is
#[test]
fn a_childs_file_called_initiative_is_compared_as_any_other_copy() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-platform", &["initiative partner-keys"]);
    add_initiative(&repo, "partner-keys", &["api-keys"]);
    repo.write(&snapshot_of("partner-platform", "initiative.md"), EDITED);
    repo.write(&snapshot_of("partner-keys", "initiative.md"), COPY);
    let findings = repo.lint_findings(1);
    expect_one_kind_at(&findings, DIFFERS, &snapshot_of("partner-keys", "initiative.md"), None);
}

// behavior-alpha-14-intent-and-views: A snapshot in a child's `sources/` that the parent does not hold gives no finding
#[test]
fn a_snapshot_of_a_child_that_the_parent_does_not_hold_is_not_reported() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-platform", &["initiative partner-keys"]);
    add_initiative(&repo, "partner-keys", &["api-keys"]);
    repo.write(&snapshot_of("partner-keys", "request.md"), COPY);
    add_control_child(&repo);
    expect_only_the_control_child(&repo.lint_findings(1));
}

// behavior-alpha-14-intent-and-views: A snapshot in an initiative that no map names gives no finding
#[test]
fn a_snapshot_of_an_initiative_that_no_map_names_is_not_reported() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-platform", &["api-keys"]);
    add_initiative(&repo, "partner-keys", &["key-rotation"]);
    repo.write(&snapshot_of("partner-platform", "request.md"), COPY);
    repo.write(&snapshot_of("partner-keys", "request.md"), EDITED);
    add_control_child(&repo);
    expect_only_the_control_child(&repo.lint_findings(1));
}

// behavior-alpha-14-intent-and-views: A copy in a child under `azimuth/initiatives/finished/` is not read
#[test]
fn a_copy_of_a_finished_child_is_not_read() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-platform", &["initiative partner-keys"]);
    add_initiative(&repo, "finished/2026-12-01-partner-keys", &["api-keys"]);
    repo.write(&snapshot_of("partner-platform", "request.md"), COPY);
    repo.write(&snapshot_of("finished/2026-12-01-partner-keys", "request.md"), EDITED);
    add_control_child(&repo);
    expect_only_the_control_child(&repo.lint_findings(1));
}

// behavior-alpha-14-intent-and-views: A copy of a change listed in a child's map is compared with the child's `sources/`, and not with the parent's
#[test]
fn guard_a_change_of_a_child_is_compared_with_the_child() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-platform", &["initiative partner-keys"]);
    add_initiative(&repo, "partner-keys", &["api-keys", "key-rotation"]);
    repo.write(&snapshot_of("partner-platform", "request.md"), EDITED);
    repo.write(&snapshot_of("partner-keys", "request.md"), COPY);
    for (change, held) in [("api-keys", COPY), ("key-rotation", EDITED)] {
        add_change(&repo, change, "- `sources/request.md`, all of it.");
        repo.write(&format!("azimuth/changes/{change}/sources/request.md"), held);
    }
    // The child's own copy differs from the parent's, which is another row's finding.
    let findings: Vec<serde_json::Value> = repo
        .lint_findings(1)
        .into_iter()
        .filter(|finding| finding["file"].as_str().is_some_and(|file| file.contains("azimuth/changes/")))
        .collect();
    expect_one_at(&findings, "azimuth/changes/key-rotation/sources/request.md");
}

// behavior-alpha-14-intent-and-views: `azimuth lint` reports a child initiative that rows in the maps of two open initiatives name
#[test]
fn a_child_that_two_maps_name_is_reported() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-platform", &["initiative payout-currencies"]);
    add_initiative(&repo, "partner-billing", &["api-keys", "initiative payout-currencies"]);
    add_initiative(&repo, "payout-currencies", &[]);
    let findings = repo.lint_findings(1);
    expect_one_kind_at(&findings, TWO_MAPS, &map_of("partner-billing"), Some(6));
}

// behavior-alpha-14-intent-and-views: Rows in three maps that name one child give one finding, which names the child and the three maps
#[test]
fn a_child_that_three_maps_name_is_one_finding() {
    let repo = Repo::sample();
    let parents = ["partner-platform", "partner-billing", "partner-limits"];
    for parent in parents {
        add_initiative(&repo, parent, &["initiative payout-currencies"]);
    }
    add_initiative(&repo, "payout-currencies", &[]);
    let findings = repo.lint_findings(1);
    expect_one_kind_at(&findings, TWO_MAPS, &map_of("partner-billing"), Some(5));
    for name in parents.iter().chain(&["payout-currencies"]) {
        assert!(message(&findings[0]).contains(name), "the finding does not name {name}: {findings:#?}");
    }
}

// behavior-alpha-14-intent-and-views: The finding for a child in two maps makes `azimuth lint` end with status 1
#[test]
fn a_child_in_two_maps_makes_lint_end_with_status_1() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-platform", &["initiative payout-currencies"]);
    add_initiative(&repo, "partner-billing", &["initiative payout-currencies"]);
    add_initiative(&repo, "payout-currencies", &[]);
    repo.azimuth(&["lint"]).expect_status(1);
}

// behavior-alpha-14-intent-and-views: Rows in two maps that name an initiative with no folder are reported as well
#[test]
fn a_child_with_no_folder_that_two_maps_name_is_reported() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-platform", &["initiative payout-currencies"]);
    add_initiative(&repo, "partner-billing", &["initiative payout-currencies"]);
    let findings = repo.lint_findings(1);
    expect_one_kind_at(&findings, TWO_MAPS, &map_of("partner-billing"), Some(5));
    assert!(message(&findings[0]).contains("payout-currencies"), "{findings:#?}");
}

// behavior-alpha-14-intent-and-views: A child that the row of one map names gives no finding
#[test]
fn a_child_that_one_map_names_is_not_reported() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-platform", &["initiative payout-currencies"]);
    add_initiative(&repo, "payout-currencies", &[]);
    add_control_two_maps(&repo);
    expect_only_the_control_two_maps(&repo.lint_findings(1));
}

// behavior-alpha-14-intent-and-views: A row in a map under `azimuth/initiatives/finished/` and a row in an open map that name one child give no finding
#[test]
fn a_row_of_a_finished_map_does_not_make_a_second_parent() {
    let repo = Repo::sample();
    add_initiative(&repo, "finished/2026-12-01-partner-billing", &["initiative payout-currencies"]);
    add_initiative(&repo, "partner-platform", &["initiative payout-currencies"]);
    add_initiative(&repo, "payout-currencies", &[]);
    add_control_two_maps(&repo);
    expect_only_the_control_two_maps(&repo.lint_findings(1));
}

/// Changes that two maps list: the last rows of "Step 45b".
const CHANGE_IN_TWO_MAPS: &str = "change in two maps";

/// A change that two maps list, so the rows of maps are known to be read.
fn add_control_change_in_two_maps(repo: &Repo) {
    add_initiative(repo, "control-north", &["control-change"]);
    add_initiative(repo, "control-south", &["control-change"]);
}

fn expect_only_the_control_change_in_two_maps(findings: &[serde_json::Value]) {
    expect_one_kind_at(findings, CHANGE_IN_TWO_MAPS, &map_of("control-north"), None);
    assert!(message(&findings[0]).contains("control-change"), "{findings:#?}");
}

// behavior-alpha-14-intent-and-views: `azimuth lint` reports a change that rows in the maps of two open initiatives list
#[test]
fn a_change_that_two_maps_list_is_reported() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-platform", &["api-keys"]);
    add_initiative(&repo, "partner-billing", &["key-rotation", "api-keys"]);
    add_change(&repo, "api-keys", "- The request.");
    let findings = repo.lint_findings(1);
    expect_one_kind_at(&findings, CHANGE_IN_TWO_MAPS, &map_of("partner-billing"), Some(6));
}

// behavior-alpha-14-intent-and-views: Rows in three maps that list one change give one finding, which names the change and the three maps
#[test]
fn a_change_that_three_maps_list_is_one_finding() {
    let repo = Repo::sample();
    let initiatives = ["partner-platform", "partner-billing", "partner-limits"];
    for initiative in initiatives {
        add_initiative(&repo, initiative, &["api-keys"]);
    }
    add_change(&repo, "api-keys", "- The request.");
    let findings = repo.lint_findings(1);
    expect_one_kind_at(&findings, CHANGE_IN_TWO_MAPS, &map_of("partner-billing"), Some(5));
    for name in initiatives.iter().chain(&["api-keys"]) {
        assert!(message(&findings[0]).contains(name), "the finding does not name {name}: {findings:#?}");
    }
}

// behavior-alpha-14-intent-and-views: The finding for a change in two maps makes `azimuth lint` end with status 1
#[test]
fn a_change_in_two_maps_makes_lint_end_with_status_1() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-platform", &["api-keys"]);
    add_initiative(&repo, "partner-billing", &["api-keys"]);
    add_change(&repo, "api-keys", "- The request.");
    repo.azimuth(&["lint"]).expect_status(1);
}

// behavior-alpha-14-intent-and-views: A row in a map under `azimuth/initiatives/finished/` and a row in an open map that list one change give no finding
#[test]
fn a_row_of_a_finished_map_does_not_list_the_change_a_second_time() {
    let repo = Repo::sample();
    add_initiative(&repo, "finished/2026-12-01-partner-billing", &["api-keys"]);
    add_initiative(&repo, "partner-platform", &["api-keys"]);
    add_change(&repo, "api-keys", "- The request.");
    add_control_change_in_two_maps(&repo);
    expect_only_the_control_change_in_two_maps(&repo.lint_findings(1));
}

// behavior-alpha-14-intent-and-views: While two maps list a change, a copy that equals the file of either initiative gives no finding
#[test]
fn guard_a_copy_may_equal_the_file_of_either_initiative_that_lists_the_change() {
    let repo = Repo::sample();
    add_initiative(&repo, "partner-billing", &["api-keys"]);
    add_initiative(&repo, "partner-platform", &["api-keys"]);
    for name in ["billing.md", "platform.md", "neither.md"] {
        let held = |initiative: &str| format!("{COPY}{initiative} holds {name}.\n");
        repo.write(&snapshot_of("partner-billing", name), &held("partner-billing"));
        repo.write(&snapshot_of("partner-platform", name), &held("partner-platform"));
    }
    add_change(&repo, "api-keys", "- `sources/billing.md`, `sources/platform.md` and `sources/neither.md`.");
    repo.write("azimuth/changes/api-keys/sources/billing.md", &format!("{COPY}partner-billing holds billing.md.\n"));
    repo.write("azimuth/changes/api-keys/sources/platform.md", &format!("{COPY}partner-platform holds platform.md.\n"));
    repo.write("azimuth/changes/api-keys/sources/neither.md", EDITED);
    // The change in two maps is another row's finding.
    let findings: Vec<serde_json::Value> = repo
        .lint_findings(1)
        .into_iter()
        .filter(|finding| finding["file"].as_str().is_some_and(|file| file.contains("azimuth/changes/")))
        .collect();
    expect_one_at(&findings, "azimuth/changes/api-keys/sources/neither.md");
}
