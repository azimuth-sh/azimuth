//! Section "The file `.azimuth/checkouts.toml`" of docs/increments/several-repositories.md.

use azimuth_tests::*;

const LINE_TO_ADD: &str = "payouts = \"<the folder of a checkout of payouts>\"";

// behavior-several-repositories: A worktree of a repository that is not the model repository names the model checkout in `.azimuth/checkouts.toml`
#[test]
fn a_code_repository_reads_the_model_that_its_checkouts_file_names() {
    let workspace = Workspace::new();
    assert!(workspace.cli.path(CHECKOUTS_FILE).is_file());
    workspace.cli.azimuth(&["lint"]).expect_status(0);
}

// behavior-several-repositories: The file maps a repository name to the folder of a local checkout of it
#[test]
fn the_file_maps_a_name_to_the_folder_of_a_checkout() {
    let workspace = Workspace::new();
    let moved = workspace.folder("payouts-main-checkout");
    std::fs::rename(workspace.model.root(), &moved).unwrap();
    workspace.cli.write(CHECKOUTS_FILE, "payouts = \"../payouts-main-checkout\"\n");
    let output = workspace.cli.azimuth(&["lint"]);
    output.expect_status(0);
    assert!(output.text().contains("payouts-main-checkout"), "{}", output.text());
}

// behavior-several-repositories: A relative path in it is counted from the worktree's root
#[test]
fn a_relative_path_is_counted_from_the_worktrees_root() {
    let workspace = Workspace::new();
    workspace.cli.azimuth(&["lint"]).expect_status(0);
}

// behavior-several-repositories: A relative path is counted from the worktree's root also when the command runs in a subfolder
#[test]
fn a_relative_path_is_counted_from_the_root_also_in_a_subfolder() {
    let workspace = Workspace::new();
    workspace.cli.azimuth_in(&workspace.cli.path("cli"), &["lint"], &[]).expect_status(0);
}

// behavior-several-repositories: The CLI never guesses a folder
#[test]
fn the_cli_never_guesses_a_folder() {
    let workspace = Workspace::new();
    assert!(workspace.folder("payouts").is_dir(), "the model stands beside the code repository");
    workspace.cli.remove(CHECKOUTS_FILE);
    let output = workspace.cli.azimuth(&["lint"]);
    output.expect_status(2);
    assert!(output.text().contains(LINE_TO_ADD), "{}", output.text());
    assert!(!output.text().contains("../payouts\""), "{}", output.text());
}

// behavior-several-repositories: Without the entry of the model repository, every command except `azimuth init` and `--version` stops
#[test]
fn without_the_entry_of_the_model_every_command_stops() {
    let workspace = Workspace::new();
    workspace.cli.remove(CHECKOUTS_FILE);
    for args in [&["status"][..], &["lint"], &["run"], &["requirement", "show", "payouts-are-shown"], &["check", "show", CLI_SHOWS_A_PAYOUT], &["change", "diff"]] {
        let output = workspace.cli.azimuth(args);
        output.expect_status(2);
        assert!(output.text().contains(LINE_TO_ADD), "azimuth {args:?} does not print the line to add:\n{}", output.text());
    }
    assert!(workspace.cli.adapter_starts().is_empty());
}

// behavior-several-repositories: It prints the line to add, with the model repository's name and a placeholder for the folder
#[test]
fn it_prints_the_line_to_add() {
    let workspace = Workspace::new();
    workspace.cli.remove(CHECKOUTS_FILE);
    let output = workspace.cli.azimuth(&["status"]);
    assert!(output.text().lines().any(|line| line.trim() == LINE_TO_ADD), "{}", output.text());
}

// behavior-several-repositories: It ends with status 2
#[test]
fn it_ends_with_status_two() {
    let workspace = Workspace::new();
    workspace.cli.remove(CHECKOUTS_FILE);
    let output = workspace.cli.azimuth(&["lint"]);
    output.expect_status(2);
    assert!(output.text().contains(LINE_TO_ADD), "{}", output.text());
}

// behavior-several-repositories: `azimuth init` and `--version` work without the entry
#[test]
fn version_works_without_the_entry() {
    let workspace = Workspace::new();
    workspace.cli.remove(CHECKOUTS_FILE);
    let output = workspace.cli.azimuth(&["--version"]);
    output.expect_status(0);
    assert_eq!(output.stdout.trim(), cli_version());
}

// behavior-several-repositories: `azimuth init` and `--version` work without the entry
#[test]
fn init_works_without_the_entry() {
    let workspace = Workspace::before_joining();
    assert!(!workspace.cli.path(CHECKOUTS_FILE).exists());
    workspace.cli.azimuth(&["init", "--model", "../payouts"]).expect_status(0);
}

// behavior-several-repositories: The model repository's own worktree needs no `.azimuth/checkouts.toml`
#[test]
fn the_model_repository_needs_no_checkouts_file() {
    let workspace = Workspace::new();
    assert!(!workspace.model.path(CHECKOUTS_FILE).exists());
    workspace.model.azimuth(&["status"]).expect_status(0);
}

// behavior-several-repositories: An entry of another repository is optional
#[test]
fn an_entry_of_another_repository_is_optional() {
    let workspace = Workspace::new();
    workspace.model.azimuth(&["status", "--json"]).expect_status(0);
    workspace.model.azimuth(&["lint"]).expect_status(0);
}

// behavior-several-repositories: Without it the Checks of that repository's suites are listed as living there and not read here
#[test]
fn the_checks_of_an_unread_repository_are_listed_as_not_read_here() {
    let workspace = Workspace::new();
    let output = workspace.model.azimuth(&["status"]);
    output.expect_status(0);
    let line = output.text().lines().find(|line| line.contains(CLI_SHOWS_A_PAYOUT) && !line.trim_start().starts_with("Scenario")).map(str::to_string);
    let line = line.unwrap_or_else(|| panic!("status does not list {CLI_SHOWS_A_PAYOUT}:\n{}", output.text()));
    assert!(line.contains("not read here"), "{line}");
}

// behavior-several-repositories: Without it status says so
#[test]
fn status_says_that_a_repository_is_not_read_here() {
    let workspace = Workspace::new();
    let output = workspace.model.azimuth(&["status"]);
    output.expect_status(0);
    assert!(output.text().contains("not read here"), "{}", output.text());
}

/// A repository `payouts-other` of the project whose `repository.toml` is the given text, named by
/// an entry of the code repository's checkouts file as `payouts-deploy`.
fn entry_for_a_folder_that_says(repository_toml: &str) -> Workspace {
    let workspace = Workspace::new();
    let other = workspace.model.neighbor("payouts-other");
    other.write(REPOSITORY_FILE, repository_toml);
    other.commit_all("a checkout");
    workspace.cli.append(CHECKOUTS_FILE, "payouts-deploy = \"../payouts-other\"\n");
    workspace
}

// behavior-several-repositories: An entry whose folder's `repository.toml` names another repository is an error that names both
#[test]
fn an_entry_whose_folder_names_another_repository_is_an_error_that_names_both() {
    let workspace = entry_for_a_folder_that_says(&repository_file(MODEL_REPOSITORY, "payouts-other", &[("other", &["."])]));
    let messages = workspace.cli.reading_error_messages();
    assert!(messages.contains("payouts-deploy") && messages.contains("payouts-other"), "{messages}");
}

// behavior-several-repositories: An entry whose folder's `repository.toml` names another model repository is an error that names both
#[test]
fn an_entry_whose_folder_names_another_model_repository_is_an_error_that_names_both() {
    let workspace = entry_for_a_folder_that_says(&repository_file("ledger", "payouts-deploy", &[("deployment", &["."])]));
    let messages = workspace.cli.reading_error_messages();
    assert!(messages.contains("ledger") && messages.contains(MODEL_REPOSITORY), "{messages}");
}

// behavior-several-repositories: Such an entry ends the command with status 2
#[test]
fn such_an_entry_ends_the_command_with_status_two() {
    let workspace = entry_for_a_folder_that_says(&repository_file(MODEL_REPOSITORY, "payouts-other", &[("other", &["."])]));
    let output = workspace.cli.azimuth(&["lint"]);
    output.expect_status(2);
    assert!(output.text().contains("payouts-other"), "{}", output.text());
}

/// The model checkout holds an entry for the code repository whose folder does not exist.
fn entry_for_a_folder_that_does_not_exist() -> Workspace {
    let workspace = Workspace::new();
    workspace.model.write(CHECKOUTS_FILE, &format!("{CODE_REPOSITORY} = \"../nowhere\"\n"));
    workspace
}

// behavior-several-repositories: An entry whose folder does not exist ends the command with status 2
#[test]
fn an_entry_whose_folder_does_not_exist_ends_the_command_with_status_two() {
    let workspace = entry_for_a_folder_that_does_not_exist();
    let output = workspace.model.azimuth(&["status"]);
    output.expect_status(2);
    assert!(output.text().contains(CODE_REPOSITORY) && output.text().contains("../nowhere"), "{}", output.text());
}

// behavior-several-repositories: An entry whose folder does not exist ends the command with status 2
#[test]
fn the_error_of_a_missing_folder_names_the_entry_and_the_folder() {
    let workspace = entry_for_a_folder_that_does_not_exist();
    workspace.model.expect_reading_error_naming(CHECKOUTS_FILE, &[CODE_REPOSITORY, "../nowhere"]);
}

// behavior-several-repositories: A checkout read as the model must name the same `model_repository`
#[test]
fn a_model_checkout_must_name_the_same_model_repository() {
    let workspace = Workspace::new();
    workspace.model.write(REPOSITORY_FILE, &repository_file("ledger", MODEL_REPOSITORY, &[("api", &["."])]));
    let output = workspace.cli.azimuth(&["lint"]);
    output.expect_status(2);
    assert!(output.text().contains("ledger"), "{}", output.text());
}

// behavior-several-repositories: A checkout read as the model must list this repository in its project file
#[test]
fn a_model_checkout_must_list_this_repository() {
    let workspace = Workspace::new();
    workspace.model.write(PROJECT_FILE, &project_file(&[MODEL_REPOSITORY]));
    let output = workspace.cli.azimuth(&["lint"]);
    output.expect_status(2);
    assert!(output.text().contains(CODE_REPOSITORY), "{}", output.text());
}

// behavior-several-repositories: When it does not, lint names both and stops
#[test]
fn lint_names_both_and_stops() {
    let workspace = Workspace::new();
    workspace.model.write(PROJECT_FILE, &project_file(&[MODEL_REPOSITORY]));
    let output = workspace.cli.azimuth(&["lint"]);
    assert!(output.text().contains(CODE_REPOSITORY) && output.text().contains(MODEL_REPOSITORY), "{}", output.text());
    assert!(workspace.cli.adapter_starts().is_empty());
}

// behavior-several-repositories: Such a lint ends with status 2
#[test]
fn such_a_lint_ends_with_status_two() {
    let workspace = Workspace::new();
    workspace.model.write(REPOSITORY_FILE, &repository_file("ledger", MODEL_REPOSITORY, &[("api", &["."])]));
    let output = workspace.cli.azimuth(&["lint"]);
    output.expect_status(2);
    assert!(output.text().contains("ledger"), "{}", output.text());
}

// behavior-several-repositories: The CLI reads the files of the model checkout as they stand in its folder, committed or not
#[test]
fn the_cli_reads_the_model_as_it_stands_committed_or_not() {
    let workspace = Workspace::new();
    workspace.cli.write("suites/cli-checks/reverse.test", &text_test("payout-reversal-is-shown"));
    workspace.cli.commit_all("a test for a Check the model does not have yet");
    let findings = workspace.cli.lint_findings(1);
    assert!(!findings.is_empty());
    workspace.model.append(
        PAYOUTS_MODEL_SPEC,
        "\n### Requirement: payout-reversal-is-shown\nThe cli shows a reversal.\nReason: an operator must see that money came back.\n\n#### Scenario: payout-reversal-is-shown\nThe cli shows it.\n",
    );
    workspace.model.append(
        PAYOUTS_MODEL_VERIFICATION,
        "\n### Requirement: payout-reversal-is-shown\n#### Scenario: payout-reversal-is-shown\n- Check: payout-reversal-is-shown\n  Suite: cli-checks\n  The cli shows a reversal.\n",
    );
    assert!(!workspace.model.git(&["status", "--porcelain"]).is_empty(), "the model change is not committed");
    workspace.cli.lint_findings(0);
}
