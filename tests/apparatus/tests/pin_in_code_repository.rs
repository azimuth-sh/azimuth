//! Section "The pin" of docs/increments/several-repositories.md, and the install line the CLI
//! prints, which is the same in a code repository and in the model repository.

use azimuth_tests::*;

const INSTALL_LINE: &str = "curl -fsSL https://azimuth.sh/install | sh";

/// The model pins another version than the CLI under test.
fn model_pinning_another_version() -> Workspace {
    let workspace = Workspace::new();
    workspace.model.replace(PROJECT_FILE, &format!("cli = \"{}\"", cli_version()), &format!("cli = \"{OTHER_CLI}\""));
    workspace
}

// behavior-several-repositories: In a code repository the CLI reads the pin from the project file of the model checkout
#[test]
fn the_cli_reads_the_pin_from_the_model_checkout() {
    let workspace = model_pinning_another_version();
    let output = workspace.cli.azimuth(&["status", "--json"]);
    output.expect_status(0);
    assert!(output.stderr.contains(OTHER_CLI), "no warning that names the pin of the model:\n{}", output.stderr);
}

// behavior-several-repositories: A code repository holds no pin
#[test]
fn a_code_repository_holds_no_pin() {
    let workspace = Workspace::before_joining();
    workspace.cli.azimuth(&["init", "--model", "../payouts"]).expect_status(0);
    for file in files_under(workspace.cli.root()) {
        if file.components().any(|part| part.as_os_str() == ".git") {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        assert!(!text.lines().any(|line| line.starts_with("cli = ")), "{} holds a pin", file.display());
    }
    assert!(workspace.cli.path(REPOSITORY_FILE).is_file());
}

// behavior-several-repositories: In a code repository a CLI of another version than the pin prints a warning in the reading commands and in lint
#[test]
fn a_code_repository_warns_under_another_version() {
    let workspace = model_pinning_another_version();
    for args in [&["lint", "--json"][..], &["status", "--json"], &["requirement", "show", "payouts-are-shown", "--json"], &["check", "show", CLI_SHOWS_A_PAYOUT, "--json"]] {
        let output = workspace.cli.azimuth(args);
        output.expect_status(0);
        output.json();
        assert!(output.stderr.contains(OTHER_CLI), "azimuth {args:?} gives no warning:\n{}", output.stderr);
    }
}

// behavior-several-repositories: In a code repository `azimuth run` under a CLI of another version than the pin refuses
#[test]
fn a_code_repository_refuses_to_run_under_another_version() {
    let workspace = model_pinning_another_version();
    let output = workspace.cli.azimuth(&["run"]);
    output.expect_status(2);
    assert!(output.text().contains(OTHER_CLI), "{}", output.text());
    assert!(workspace.cli.adapter_starts().is_empty());
    assert!(workspace.cli.store_files().is_empty() && workspace.cli.outbox_files().is_empty());
}

// behavior-several-repositories: In a code repository the refusal prints the command that installs the pinned version
#[test]
fn the_refusal_in_a_code_repository_prints_the_install_command() {
    let workspace = model_pinning_another_version();
    let output = workspace.cli.azimuth(&["run"]);
    output.expect_status(2);
    assert!(output.text().lines().any(|line| line.contains(INSTALL_LINE)), "{}", output.text());
}

// behavior-several-repositories: In a code repository a CLI whose version equals the pin works
#[test]
fn a_code_repository_runs_under_the_pinned_version() {
    let workspace = Workspace::new();
    let output = workspace.cli.azimuth(&["run", "--json"]);
    output.expect_status(0);
    assert!(!output.stderr.contains(&cli_version()), "a warning about the version on the pinned version:\n{}", output.stderr);
    assert_eq!(output.json()["outcome"], "success");
}

fn install_lines(output: &Output) -> Vec<String> {
    output
        .text()
        .lines()
        .filter(|line| line.contains("azimuth.sh/install"))
        .map(|line| line[line.find(INSTALL_LINE).unwrap_or_else(|| panic!("not the install line: {line:?}"))..].trim().to_string())
        .collect()
}

// behavior-several-repositories: The install line is the same in a code repository and in the model repository
#[test]
fn the_printed_install_line_is_the_same_in_both_repositories() {
    let workspace = model_pinning_another_version();
    let in_the_code_repository = workspace.cli.azimuth(&["run"]);
    let in_the_model_repository = workspace.model.azimuth(&["run"]);
    in_the_code_repository.expect_status(2);
    in_the_model_repository.expect_status(2);
    assert_eq!(install_lines(&in_the_code_repository), vec![INSTALL_LINE.to_string()]);
    assert_eq!(install_lines(&in_the_model_repository), vec![INSTALL_LINE.to_string()]);
}

// behavior-several-repositories: The pin stays the only place that names a version
#[test]
fn the_printed_install_line_names_no_version() {
    let workspace = model_pinning_another_version();
    let output = workspace.cli.azimuth(&["run"]);
    output.expect_status(2);
    let lines = install_lines(&output);
    assert!(!lines.is_empty(), "no install line:\n{}", output.text());
    for line in lines {
        assert_eq!(line, INSTALL_LINE);
    }
}
