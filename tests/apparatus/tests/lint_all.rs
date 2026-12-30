//! Section "`azimuth lint --all`" of docs/increments/several-repositories.md.

use azimuth_tests::*;

/// The model names the code repository, and the code repository holds a file in no area.
fn cli_with_a_stray_file() -> Workspace {
    let workspace = Workspace::new();
    workspace.cli_mounts_only_its_folders();
    workspace.cli.write("tools/build.txt", "a file under no mount\n");
    workspace.model_names_cli();
    workspace
}

fn lint_all(repo: &Repo, status: i32) -> serde_json::Value {
    let output = repo.azimuth(&["lint", "--all", "--json"]);
    output.expect_status(status);
    let document = output.json();
    assert_eq!(document["format"], "lint-1", "{document:#}");
    document
}

fn findings(document: &serde_json::Value) -> Vec<serde_json::Value> {
    document["findings"].as_array().cloned().unwrap_or_default()
}

// behavior-several-repositories: `azimuth lint --all` lints this repository and each repository named in `.azimuth/checkouts.toml`
#[test]
fn lint_all_lints_each_repository_named_in_the_checkouts_file() {
    let workspace = cli_with_a_stray_file();
    let found = findings(&lint_all(&workspace.model, 1));
    assert_eq!(findings_of_path(&found, "tools").len(), 1, "{found:#?}");
}

// behavior-several-repositories: Each repository's files are checked against its own areas
#[test]
fn each_repositorys_files_are_checked_against_its_own_areas() {
    let workspace = cli_with_a_stray_file();
    let found = findings(&lint_all(&workspace.model, 1));
    assert!(found.iter().all(|finding| finding["repository"] == CODE_REPOSITORY), "{found:#?}");
    assert!(findings_of_path(&found, "api/payouts.txt").is_empty(), "{found:#?}");
}

// behavior-several-repositories: Each repository's markers are checked against the model
#[test]
fn each_repositorys_markers_are_checked_against_the_model() {
    let workspace = Workspace::new();
    workspace.cli.write("suites/cli-checks/refund.test", &text_test("refund-is-shown"));
    workspace.model_names_cli();
    let found = findings(&lint_all(&workspace.model, 1));
    let at_marker = findings_at(&found, "suites/cli-checks/refund.test", None);
    assert_eq!(at_marker.len(), 1, "{found:#?}");
    assert_eq!(at_marker[0]["repository"], CODE_REPOSITORY);
}

// behavior-several-repositories: Each finding names its repository
#[test]
fn each_finding_names_its_repository() {
    let workspace = cli_with_a_stray_file();
    workspace.model_mounts_only_its_folders();
    workspace.model.write("NOTES.md", "a file under no mount\n");
    let found = findings(&lint_all(&workspace.model, 1));
    assert_eq!(found.len(), 2, "{found:#?}");
    assert_eq!(findings_of_path(&found, "NOTES.md")[0]["repository"], MODEL_REPOSITORY);
    assert_eq!(findings_of_path(&found, "tools")[0]["repository"], CODE_REPOSITORY);
}

// behavior-several-repositories: The command ends with status 1 when any repository has a finding that stops the merge
#[test]
fn the_command_ends_with_status_one_when_any_repository_has_a_finding() {
    let workspace = cli_with_a_stray_file();
    workspace.model.azimuth(&["lint", "--all"]).expect_status(1);
}

// behavior-several-repositories: A repository of the project with no entry is skipped
#[test]
fn a_repository_with_no_entry_is_skipped() {
    let workspace = Workspace::new();
    workspace.cli_mounts_only_its_folders();
    workspace.cli.write("tools/build.txt", "a file under no mount\n");
    let found = findings(&lint_all(&workspace.model, 0));
    assert!(found.is_empty(), "{found:#?}");
}

// behavior-several-repositories: Lint prints a repository with no entry as "not read here"
#[test]
fn lint_prints_a_repository_with_no_entry_as_not_read_here() {
    let workspace = Workspace::new();
    let output = workspace.model.azimuth(&["lint", "--all"]);
    output.expect_status(0);
    let line = line_of_repository(&output.text(), CODE_REPOSITORY);
    assert!(line.contains("not read here"), "{line}");
}

// behavior-several-repositories: Plain `azimuth lint` leaves the files of the repository that an entry names unchecked
#[test]
fn plain_lint_leaves_the_files_of_an_entrys_repository_unchecked() {
    let workspace = cli_with_a_stray_file();
    workspace.model.azimuth(&["lint"]).expect_status(0);
}

// behavior-several-repositories: `azimuth lint --all` reads only the repositories that this repository's `.azimuth/checkouts.toml` names
#[test]
fn lint_all_reads_only_the_repositories_the_checkouts_file_names() {
    let workspace = Workspace::new();
    let deploy = workspace.add_deploy();
    deploy.write(REPOSITORY_FILE, &repository_file(MODEL_REPOSITORY, DEPLOY_REPOSITORY, &[("deployment", &["deploy", "suites", "azimuth"])]));
    deploy.write("tools/build.txt", "a file under no mount\n");
    workspace.model_names_cli();
    let found = findings(&lint_all(&workspace.model, 0));
    assert!(found.is_empty(), "{found:#?}");
}

// behavior-several-repositories: It does not read the `.azimuth/checkouts.toml` of another repository
#[test]
fn lint_all_does_not_read_the_checkouts_file_of_another_repository() {
    let workspace = Workspace::new();
    let deploy = workspace.add_deploy();
    deploy.write(REPOSITORY_FILE, &repository_file(MODEL_REPOSITORY, DEPLOY_REPOSITORY, &[("deployment", &["deploy", "suites", "azimuth"])]));
    deploy.write("tools/build.txt", "a file under no mount\n");
    workspace.model_names_cli();
    workspace.cli.append(CHECKOUTS_FILE, &format!("{DEPLOY_REPOSITORY} = \"../{DEPLOY_REPOSITORY}\"\n"));
    let found = findings(&lint_all(&workspace.model, 0));
    assert!(found.is_empty(), "{found:#?}");
}

// behavior-several-repositories: The model is this repository's own, or the model checkout that this repository's `.azimuth/checkouts.toml` names
#[test]
fn the_model_is_the_own_or_the_one_the_checkouts_file_names() {
    let workspace = Workspace::new();
    let moved = workspace.folder("payouts-main-checkout");
    std::fs::rename(workspace.model.root(), &moved).unwrap();
    workspace.cli.write(CHECKOUTS_FILE, "payouts = \"../payouts-main-checkout\"\n");
    let output = workspace.cli.azimuth(&["lint", "--all"]);
    output.expect_status(0);
    let line = line_of_repository(&output.text(), MODEL_REPOSITORY);
    assert!(line.contains("payouts-main-checkout"), "{line}");
}

// behavior-several-repositories: The markers of every repository it reads are checked against that one model
#[test]
fn the_markers_of_every_repository_are_checked_against_one_model() {
    let workspace = Workspace::new();
    workspace.deploy_with_another_model();
    let found = findings(&lint_all(&workspace.cli, 0));
    assert!(found.is_empty(), "{found:#?}");
}

// behavior-several-repositories: Under `--all` each finding of `lint-1` has `repository`, the name of its repository
#[test]
fn each_finding_has_the_name_of_its_repository() {
    let workspace = cli_with_a_stray_file();
    let found = findings(&lint_all(&workspace.model, 1));
    assert!(!found.is_empty());
    for finding in &found {
        assert_eq!(finding["repository"], CODE_REPOSITORY, "{finding:#}");
    }
}

// behavior-several-repositories: The `file` of a finding is a path from the root of the repository its `repository` names
#[test]
fn the_file_of_a_finding_is_a_path_from_the_root_of_its_repository() {
    let workspace = cli_with_a_stray_file();
    workspace.cli.write("NOTES.md", "a file under no mount\n");
    let found = findings(&lint_all(&workspace.model, 1));
    assert_eq!(findings_of_path(&found, "NOTES.md").len(), 1, "{found:#?}");
    assert!(found.iter().all(|finding| finding["file"].as_str().is_some_and(|file| !file.contains("..") && !file.starts_with('/'))), "{found:#?}");
}

// behavior-several-repositories: Without `--all` the `file` of a finding is a path from the root of this repository
#[test]
fn without_all_the_file_is_a_path_from_the_root_of_this_repository() {
    let workspace = Workspace::new();
    workspace.cli_mounts_only_its_folders();
    workspace.cli.write("NOTES.md", "a file under no mount\n");
    let output = workspace.cli.azimuth_in(&workspace.cli.path("cli"), &["lint", "--json"], &[]);
    output.expect_status(1);
    let found = findings(&output.json());
    assert_eq!(findings_of_path(&found, "NOTES.md").len(), 1, "{found:#?}");
}

// behavior-several-repositories: The text output puts the repository's name before each finding of another repository
#[test]
fn the_text_puts_the_repositorys_name_before_a_finding_of_another_repository() {
    let workspace = cli_with_a_stray_file();
    let output = workspace.model.azimuth(&["lint", "--all"]);
    output.expect_status(1);
    let line = output
        .text()
        .lines()
        .find(|line| line.contains("tools"))
        .map(str::to_string)
        .unwrap_or_else(|| panic!("no finding of tools:\n{}", output.text()));
    assert!(line.find(CODE_REPOSITORY).is_some_and(|name| name < line.find("tools").unwrap()), "{line}");
}

// behavior-several-repositories: `--all` on `azimuth lint` widens the command to every repository that `.azimuth/checkouts.toml` names
#[test]
fn all_widens_lint_to_every_repository_the_checkouts_file_names() {
    let workspace = Workspace::new();
    let deploy = workspace.add_deploy();
    deploy.write(REPOSITORY_FILE, &repository_file(MODEL_REPOSITORY, DEPLOY_REPOSITORY, &[("deployment", &["deploy", "suites", "azimuth"])]));
    deploy.write("tools/build.txt", "a file under no mount\n");
    workspace.cli_mounts_only_its_folders();
    workspace.cli.write("tools/build.txt", "a file under no mount\n");
    workspace.model.write(
        CHECKOUTS_FILE,
        &format!("{CODE_REPOSITORY} = \"../{CODE_REPOSITORY}\"\n{DEPLOY_REPOSITORY} = \"../{DEPLOY_REPOSITORY}\"\n"),
    );
    let found = findings(&lint_all(&workspace.model, 1));
    let repositories: std::collections::BTreeSet<String> =
        found.iter().map(|finding| finding["repository"].as_str().unwrap_or_default().to_string()).collect();
    assert_eq!(repositories, [CODE_REPOSITORY, DEPLOY_REPOSITORY].iter().map(|name| name.to_string()).collect(), "{found:#?}");
}
