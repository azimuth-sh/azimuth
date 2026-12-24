//! Section "Lint checks the files of its own repository" of docs/increments/several-repositories.md.

use azimuth_tests::*;

// behavior-several-repositories: Without `--all`, lint checks the files of the repository it runs in
#[test]
fn lint_checks_the_files_of_the_repository_it_runs_in() {
    let workspace = Workspace::new();
    workspace.model_mounts_only_its_folders();
    workspace.model.write("NOTES.md", "a file under no mount\n");
    workspace.model.commit_all("a file that no mount holds");
    let findings = workspace.model.lint_findings(1);
    assert_eq!(findings_of_path(&findings, "NOTES.md").len(), 1, "{findings:#?}");
}

// behavior-several-repositories: The files are the committed ones
#[test]
fn the_files_are_the_committed_ones() {
    let workspace = Workspace::new();
    workspace.cli_mounts_only_its_folders();
    workspace.cli.write("NOTES.md", "a committed file under no mount\n");
    workspace.cli.commit_all("a file that no mount holds");
    assert_eq!(workspace.cli.untracked(), Vec::<String>::new());
    let findings = workspace.cli.lint_findings(1);
    assert_eq!(findings_of_path(&findings, "NOTES.md").len(), 1, "{findings:#?}");
}

// behavior-several-repositories: The files are the new ones that git does not ignore
#[test]
fn the_files_are_the_new_ones_that_git_does_not_ignore() {
    let workspace = Workspace::new();
    workspace.cli_mounts_only_its_folders();
    workspace.cli.commit_all("the mounts");
    workspace.cli.write("NOTES.md", "a new file under no mount\n");
    assert_eq!(workspace.cli.untracked(), vec!["NOTES.md".to_string()]);
    let findings = workspace.cli.lint_findings(1);
    assert_eq!(findings_of_path(&findings, "NOTES.md").len(), 1, "{findings:#?}");
}

// behavior-several-repositories: A file that git ignores is not checked
#[test]
fn a_file_that_git_ignores_is_not_checked() {
    let workspace = Workspace::new();
    workspace.mount_in_cli(&[("cli", &["cli", "suites", "azimuth", ".gitignore"])]);
    workspace.cli.write(".gitignore", "scratch.txt\n");
    workspace.cli.commit_all("ignore the scratch file");
    workspace.cli.write("scratch.txt", "a file git ignores\n");
    assert!(workspace.cli.untracked().is_empty());
    let findings = workspace.cli.lint_findings(0);
    assert!(findings.is_empty(), "{findings:#?}");
}

// behavior-several-repositories: A committed file that is deleted in the worktree is not checked
#[test]
fn a_committed_file_deleted_in_the_worktree_is_not_checked() {
    let workspace = Workspace::new();
    workspace.cli_mounts_only_its_folders();
    workspace.cli.write("NOTES.md", "a committed file under no mount\n");
    workspace.cli.commit_all("a file that no mount holds");
    workspace.cli.remove("NOTES.md");
    let findings = workspace.cli.lint_findings(0);
    assert!(findings.is_empty(), "{findings:#?}");
}

// behavior-several-repositories: `azimuth/repository.toml` is a file of its repository and lies under a mount
#[test]
fn repository_toml_lies_under_a_mount() {
    let workspace = Workspace::new();
    workspace.mount_in_cli(&[("cli", &["cli", "suites"])]);
    let findings = workspace.cli.lint_findings(1);
    assert!(
        findings.iter().any(|finding| finding["file"].as_str().is_some_and(|file| file.starts_with("azimuth"))),
        "{findings:#?}"
    );
}

// behavior-several-repositories: The model in `azimuth/` is a file of its repository and lies under a mount
#[test]
fn the_model_lies_under_a_mount() {
    let workspace = Workspace::new();
    workspace.mount_in_model(&[("api", &["api", "suites", "azimuth/project.toml", "azimuth/repository.toml"])]);
    let findings = workspace.model.lint_findings(1);
    assert!(
        findings.iter().any(|finding| finding["file"].as_str().is_some_and(|file| file.starts_with("azimuth/capabilities"))),
        "{findings:#?}"
    );
}

// behavior-several-repositories: Without `--all`, lint never checks the files of another checkout
#[test]
fn lint_never_checks_the_files_of_another_checkout() {
    let workspace = Workspace::new();
    workspace.cli_mounts_only_its_folders();
    workspace.cli.write("tools/build.txt", "a file under no mount\n");
    workspace.model_names_cli();
    let findings = workspace.model.lint_findings(0);
    assert!(findings.is_empty(), "{findings:#?}");
}

// behavior-several-repositories: A file of this repository under no mount of an area that names this repository is a lint finding
#[test]
fn a_file_under_no_mount_is_a_lint_finding() {
    let workspace = Workspace::new();
    workspace.cli_mounts_only_its_folders();
    workspace.cli.write("NOTES.md", "a file under no mount\n");
    let findings = workspace.cli.lint_findings(1);
    assert_eq!(findings_of_path(&findings, "NOTES.md").len(), 1, "{findings:#?}");
}

// behavior-several-repositories: Lint reads the mounts of the areas from the `repository.toml` of this repository
#[test]
fn lint_reads_the_mounts_from_the_repository_toml_of_this_repository() {
    let workspace = Workspace::new();
    workspace.cli_mounts_only_its_folders();
    workspace.cli.write("tools/build.txt", "a file under no mount\n");
    assert!(!workspace.cli.lint_findings(1).is_empty());
    workspace.mount_in_cli(&[("cli", &["cli", "suites", "azimuth", "tools"])]);
    let findings = workspace.cli.lint_findings(0);
    assert!(findings.is_empty(), "{findings:#?}");
}

// behavior-several-repositories: Lint reads the names of the areas from the project file of its model checkout
#[test]
fn lint_reads_the_names_of_the_areas_from_the_project_file_of_its_model_checkout() {
    let workspace = Workspace::new();
    workspace.declare_cli_area("tools");
    workspace.mount_in_cli(&[("cli", &["cli", "suites", "azimuth"]), ("tools", &["tools"])]);
    workspace.cli.write("tools/build.txt", "a file of the area tools\n");
    let findings = workspace.cli.lint_findings(0);
    assert!(findings.is_empty(), "{findings:#?}");
}

// behavior-several-repositories: A mount of an area of this repository that matches no file in it is a lint finding
#[test]
fn a_mount_that_matches_no_file_is_a_lint_finding() {
    let workspace = Workspace::new();
    workspace.mount_in_cli(&[("cli", &["cli", "suites", "azimuth", "docs"])]);
    let findings = workspace.cli.lint_findings(1);
    assert_eq!(findings_of_path(&findings, "docs").len(), 1, "{findings:#?}");
}

// behavior-several-repositories: A folder in which no file is placed is reported once, as that folder
#[test]
fn a_folder_with_no_file_placed_is_reported_once_as_that_folder() {
    let workspace = Workspace::new();
    workspace.cli_mounts_only_its_folders();
    workspace.cli.write("tools/a.txt", "a file under no mount\n");
    workspace.cli.write("tools/b.txt", "another file under no mount\n");
    let findings = workspace.cli.lint_findings(1);
    assert_eq!(findings_of_path(&findings, "tools").len(), 1, "{findings:#?}");
}

// behavior-several-repositories: It is not reported file by file
#[test]
fn it_is_not_reported_file_by_file() {
    let workspace = Workspace::new();
    workspace.cli_mounts_only_its_folders();
    workspace.cli.write("tools/a.txt", "a file under no mount\n");
    workspace.cli.write("tools/b.txt", "another file under no mount\n");
    let findings = workspace.cli.lint_findings(1);
    assert!(findings_of_path(&findings, "tools/a.txt").is_empty() && findings_of_path(&findings, "tools/b.txt").is_empty(), "{findings:#?}");
    assert_eq!(findings.len(), 1, "{findings:#?}");
}

// behavior-several-repositories: Lint in the model repository checks the suite that a Check names against the project file, without any other checkout
#[test]
fn lint_in_the_model_repository_needs_no_other_checkout() {
    let workspace = Workspace::new();
    std::fs::remove_dir_all(workspace.cli.root()).unwrap();
    let findings = workspace.model.lint_findings(0);
    assert!(findings.is_empty(), "{findings:#?}");
}

// behavior-several-repositories: Lint in the model repository needs no entry of another repository in `.azimuth/checkouts.toml`
#[test]
fn lint_in_the_model_repository_needs_no_entry() {
    let workspace = Workspace::new();
    assert!(!workspace.model.path(CHECKOUTS_FILE).exists());
    let output = workspace.model.azimuth(&["lint"]);
    output.expect_status(0);
}

// behavior-several-repositories: `azimuth run --lane commit` in a code repository ends with status 1 when lint finds a file in no area
#[test]
fn the_commit_lane_in_a_code_repository_fails_on_a_file_in_no_area() {
    let workspace = Workspace::new();
    workspace.cli_mounts_only_its_folders();
    workspace.cli.write("tools/build.txt", "a file under no mount\n");
    let document = workspace.cli.run_json(&["--lane", "commit"], 1);
    assert_eq!(document["lane"], "commit", "{document:#}");
}
