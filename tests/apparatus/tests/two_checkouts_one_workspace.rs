//! Section "Two checkouts in one workspace" of docs/increments/several-repositories.md. The rows
//! of the install script are in `install_script_repositories.rs`.

use azimuth_tests::*;

// behavior-several-repositories: With the code repository in `payouts-cli` and the model in `payouts` inside one folder, `payouts = "../payouts"` in `.azimuth/checkouts.toml` names the model from the code repository's root
#[test]
fn the_line_names_the_sibling_model_from_the_code_repositorys_root() {
    let workspace = Workspace::new();
    assert_eq!(workspace.cli.root().parent(), workspace.model.root().parent());
    let checkouts = parse_toml(&workspace.cli.read(CHECKOUTS_FILE));
    assert_eq!(checkouts["payouts"].as_str(), Some("../payouts"));
    let output = workspace.cli.azimuth(&["lint"]);
    output.expect_status(0);
    let line = line_of_repository(&output.text(), MODEL_REPOSITORY);
    assert!(line.contains("../payouts"), "{line}");
}

// behavior-several-repositories: With that line the CLI in the code repository reads the model in the sibling folder
#[test]
fn the_cli_reads_the_model_in_the_sibling_folder() {
    let workspace = Workspace::new();
    let document = workspace.cli.status_json();
    assert!(requirement_in(&document, "payouts-are-shown").is_some(), "{document:#}");
    assert!(requirement_in(&document, "payouts-are-listed").is_some(), "{document:#}");
}

// behavior-several-repositories: With that line `azimuth run --lane commit` in the code repository runs lint first, then every Check
#[test]
fn the_commit_lane_in_the_code_repository_runs_lint_and_then_every_check() {
    let workspace = Workspace::new();
    let document = workspace.cli.run_json(&["--lane", "commit"], 0);
    assert_eq!(document["lane"], "commit", "{document:#}");
    assert_eq!(document["findings"], json!([]), "{document:#}");
    assert_eq!(state_of(&document, CLI_SHOWS_A_PAYOUT), "passed", "{document:#}");
}

/// A folder `change` that holds a worktree of each repository on the branch `cli-login`, the code
/// repository's worktree naming the model's.
fn worktrees_on_one_branch() -> (Workspace, Repo, Repo) {
    let workspace = Workspace::new();
    let model = workspace.model.worktree_beside("change/payouts", "cli-login");
    let cli = workspace.cli.worktree_beside("change/payouts-cli", "cli-login");
    cli.write(CHECKOUTS_FILE, "payouts = \"../payouts\"\n");
    (workspace, model, cli)
}

/// Adds a Check to the model's worktree, uncommitted, and the marker for it to the code repository's.
fn a_change_across_both(model: &Repo, cli: &Repo) {
    model.append(
        PAYOUTS_MODEL_SPEC,
        "\n### Requirement: payout-reversal-is-shown\nThe cli shows a reversal.\nReason: an operator must see that money came back.\n\n#### Scenario: payout-reversal-is-shown\nThe cli shows it.\n",
    );
    model.append(
        PAYOUTS_MODEL_VERIFICATION,
        "\n### Requirement: payout-reversal-is-shown\n#### Scenario: payout-reversal-is-shown\n- Check: payout-reversal-is-shown\n  Suite: cli-checks\n  The cli shows a reversal.\n",
    );
    cli.write("suites/cli-checks/reverse.test", &text_test("payout-reversal-is-shown"));
}

// behavior-several-repositories: Two worktrees on one branch name, one of each repository, are read as they stand
#[test]
fn two_worktrees_on_one_branch_are_read_as_they_stand() {
    let (workspace, model, cli) = worktrees_on_one_branch();
    a_change_across_both(&model, &cli);
    assert!(!model.git(&["status", "--porcelain"]).is_empty());
    cli.lint_findings(0);
    // The checkouts of the main clones know nothing of the change.
    workspace.cli.write("suites/cli-checks/reverse.test", &text_test("payout-reversal-is-shown"));
    assert!(!workspace.cli.lint_findings(1).is_empty());
}

// behavior-several-repositories: The line of a change's worktree for the model is read from `.azimuth/checkouts.toml` of the code repository's worktree
#[test]
fn the_worktrees_own_checkouts_file_names_the_models_worktree() {
    let (_workspace, model, cli) = worktrees_on_one_branch();
    assert_eq!(model.git(&["rev-parse", "--abbrev-ref", "HEAD"]).trim(), "cli-login");
    let output = cli.azimuth(&["lint"]);
    output.expect_status(0);
    let line = line_of_repository(&output.text(), MODEL_REPOSITORY);
    assert!(line.contains("cli-login"), "{line}");
}
