//! Section "The line for each repository read" of docs/increments/several-repositories.md.

use azimuth_tests::*;

// behavior-several-repositories: Lint prints one line for each repository read
#[test]
fn lint_in_the_model_repository_prints_one_line() {
    let workspace = Workspace::new();
    let output = workspace.model.azimuth(&["lint"]);
    output.expect_status(0);
    line_of_repository(&output.stderr, MODEL_REPOSITORY);
}

// behavior-several-repositories: Run prints one line for each repository read
#[test]
fn run_in_the_model_repository_prints_one_line() {
    let workspace = Workspace::new();
    let output = workspace.model.azimuth(&["run"]);
    output.expect_status(0);
    line_of_repository(&output.stderr, MODEL_REPOSITORY);
}

// behavior-several-repositories: Status prints one line for each repository read
#[test]
fn status_in_the_model_repository_prints_one_line() {
    let workspace = Workspace::new();
    let output = workspace.model.azimuth(&["status"]);
    output.expect_status(0);
    line_of_repository(&output.stderr, MODEL_REPOSITORY);
}

// behavior-several-repositories: In a code repository the line is printed for the code repository and for the model checkout
#[test]
fn in_a_code_repository_there_is_a_line_for_the_code_repository_and_one_for_the_model() {
    let workspace = Workspace::new();
    let output = workspace.cli.azimuth(&["lint"]);
    output.expect_status(0);
    let code = line_of_repository(&output.stderr, CODE_REPOSITORY);
    let model = line_of_repository(&output.stderr, MODEL_REPOSITORY);
    assert_ne!(code, model);
}

fn model_line(workspace: &Workspace) -> String {
    let output = workspace.cli.azimuth(&["lint"]);
    output.expect_status(0);
    line_of_repository(&output.stderr, MODEL_REPOSITORY)
}

fn code_line(workspace: &Workspace) -> String {
    let output = workspace.cli.azimuth(&["lint"]);
    output.expect_status(0);
    line_of_repository(&output.stderr, CODE_REPOSITORY)
}

// behavior-several-repositories: The line has the repository's name and its folder
#[test]
fn the_line_has_the_name_and_the_folder() {
    let workspace = Workspace::new();
    let line = model_line(&workspace);
    assert!(line.contains("../payouts"), "{line}");
}

// behavior-several-repositories: The line has the branch the repository is on
#[test]
fn the_line_has_the_branch() {
    let workspace = Workspace::new();
    workspace.cli.git(&["checkout", "--quiet", "-b", "instant-payouts"]);
    let line = code_line(&workspace);
    assert!(line.contains("instant-payouts"), "{line}");
}

// behavior-several-repositories: On a detached head the line has the commit
#[test]
fn on_a_detached_head_the_line_has_the_commit() {
    let workspace = Workspace::new();
    workspace.cli.git(&["checkout", "--quiet", "--detach"]);
    let line = code_line(&workspace);
    assert!(line.contains(&workspace.cli.head()[..7]), "{line}");
}

// behavior-several-repositories: The line says "uncommitted changes" when the repository has them
#[test]
fn the_line_says_uncommitted_changes() {
    let workspace = Workspace::new();
    assert!(!code_line(&workspace).contains("uncommitted changes"));
    workspace.cli.append("cli/main.txt", "an edit that is not committed\n");
    let line = code_line(&workspace);
    assert!(line.contains("uncommitted changes"), "{line}");
}

// behavior-several-repositories: The line says "uncommitted changes" when the repository has them
#[test]
fn a_new_file_that_no_commit_holds_makes_the_line_say_uncommitted_changes() {
    let workspace = Workspace::new();
    workspace.cli.write("cli/new.txt", "a file that no commit holds\n");
    let line = code_line(&workspace);
    assert!(line.contains("uncommitted changes"), "{line}");
}

// behavior-several-repositories: The line says "uncommitted changes" when the repository has them
#[test]
fn a_new_file_that_git_ignores_does_not_make_the_line_say_uncommitted_changes() {
    let workspace = Workspace::new();
    workspace.cli.write(".gitignore", "*.cache\n");
    workspace.cli.commit_all("ignore caches");
    workspace.cli.write("cli/build.cache", "a file that git ignores\n");
    assert_eq!(workspace.cli.git(&["status", "--porcelain"]), "");
    let line = code_line(&workspace);
    assert!(!line.contains("uncommitted changes"), "{line}");
}

// behavior-several-repositories: The line says "uncommitted changes" when the repository has them
#[test]
fn the_line_of_the_model_checkout_says_uncommitted_changes() {
    let workspace = Workspace::new();
    workspace.model.append("api/payouts.txt", "an edit that is not committed\n");
    let line = model_line(&workspace);
    assert!(line.contains("uncommitted changes"), "{line}");
}

/// The code repository on the branch `instant-payouts`, which the model's clone has as well while
/// its checkout stays on `main`.
fn branches_differ() -> Workspace {
    let workspace = Workspace::new();
    workspace.cli.git(&["checkout", "--quiet", "-b", "instant-payouts"]);
    workspace.model.git(&["branch", "instant-payouts"]);
    workspace
}

// behavior-several-repositories: When this repository is on a branch that the clone of the other checkout also has, and that checkout is on another branch, the line says so
#[test]
fn the_line_says_that_the_other_clone_has_the_branch() {
    let workspace = branches_differ();
    let line = model_line(&workspace);
    assert!(line.contains("main") && line.contains("instant-payouts"), "{line}");
}

// behavior-several-repositories: That line is not a finding
#[test]
fn the_line_about_branches_is_not_a_finding() {
    let workspace = branches_differ();
    let findings = workspace.cli.lint_findings(0);
    assert!(findings.is_empty(), "{findings:#?}");
}

// behavior-several-repositories: With `--json` the document holds `repositories`, one entry for each repository read
#[test]
fn status_json_holds_one_entry_for_each_repository_read() {
    let workspace = Workspace::new();
    let output = workspace.cli.azimuth(&["status", "--json"]);
    output.expect_status(0);
    let document = output.json();
    assert_eq!(document["repositories"].as_array().map(Vec::len), Some(2), "{document:#}");
}

// behavior-several-repositories: With `--json` the document holds `repositories`, one entry for each repository read
#[test]
fn lint_json_holds_one_entry_for_each_repository_read() {
    let workspace = Workspace::new();
    let output = workspace.cli.azimuth(&["lint", "--json"]);
    output.expect_status(0);
    let document = output.json();
    assert_eq!(document["repositories"].as_array().map(Vec::len), Some(2), "{document:#}");
}

// behavior-several-repositories: With `--json` the document holds `repositories`, one entry for each repository read
#[test]
fn run_json_holds_one_entry_for_each_repository_read() {
    let workspace = Workspace::new();
    let document = workspace.cli.run_json(&[], 0);
    assert_eq!(document["repositories"].as_array().map(Vec::len), Some(2), "{document:#}");
}

fn status_document(workspace: &Workspace) -> serde_json::Value {
    let output = workspace.cli.azimuth(&["status", "--json"]);
    output.expect_status(0);
    output.json()
}

// behavior-several-repositories: Each entry of `repositories` holds the name and folder
#[test]
fn each_entry_holds_the_name_and_the_folder() {
    let workspace = Workspace::new();
    let document = status_document(&workspace);
    let model = repository_entry(&document, MODEL_REPOSITORY);
    assert!(all_strings(&model).iter().any(|text| text == "../payouts"), "{model:#}");
    repository_entry(&document, CODE_REPOSITORY);
}

// behavior-several-repositories: Each entry holds the branch or the commit
#[test]
fn each_entry_holds_the_branch() {
    let workspace = Workspace::new();
    workspace.cli.git(&["checkout", "--quiet", "-b", "instant-payouts"]);
    let document = status_document(&workspace);
    assert!(all_strings(&repository_entry(&document, CODE_REPOSITORY)).iter().any(|text| text == "instant-payouts"));
    assert!(all_strings(&repository_entry(&document, MODEL_REPOSITORY)).iter().any(|text| text == "main"));
}

// behavior-several-repositories: Each entry holds the branch or the commit
#[test]
fn an_entry_on_a_detached_head_holds_the_commit() {
    let workspace = Workspace::new();
    workspace.cli.git(&["checkout", "--quiet", "--detach"]);
    let document = status_document(&workspace);
    let head = workspace.cli.head();
    let entry = repository_entry(&document, CODE_REPOSITORY);
    assert!(all_strings(&entry).iter().any(|text| !text.is_empty() && head.starts_with(text.as_str())), "{entry:#}");
}

// behavior-several-repositories: Each entry says whether the repository has uncommitted changes
#[test]
fn each_entry_says_whether_the_repository_has_uncommitted_changes() {
    let workspace = Workspace::new();
    workspace.cli.append("cli/main.txt", "an edit that is not committed\n");
    let document = status_document(&workspace);
    assert!(holds_true(&repository_entry(&document, CODE_REPOSITORY)));
    assert!(!holds_true(&repository_entry(&document, MODEL_REPOSITORY)));
}

// behavior-several-repositories: Each entry holds the branch it could have been on
#[test]
fn each_entry_holds_the_branch_it_could_have_been_on() {
    let workspace = branches_differ();
    let document = status_document(&workspace);
    let model = all_strings(&repository_entry(&document, MODEL_REPOSITORY));
    assert!(model.iter().any(|text| text == "main") && model.iter().any(|text| text == "instant-payouts"), "{model:?}");
}

// behavior-several-repositories: The line for each repository read goes to standard error
#[test]
fn the_line_goes_to_standard_error_and_not_to_standard_output() {
    let workspace = Workspace::new();
    let output = workspace.cli.azimuth(&["status"]);
    output.expect_status(0);
    line_of_repository(&output.stderr, CODE_REPOSITORY);
    line_of_repository(&output.stderr, MODEL_REPOSITORY);
    for line in output.stdout.lines() {
        assert!(!line.contains("../payouts"), "{line}");
        for name in [CODE_REPOSITORY, MODEL_REPOSITORY] {
            let is_its_line = line.split_whitespace().any(|word| word.trim_matches(|c: char| ",;:()\"'`".contains(c)) == name)
                && line.contains("../");
            assert!(!is_its_line, "{line}");
        }
    }
}

// behavior-several-repositories: The line for each repository read goes to standard error
#[test]
fn with_json_standard_output_holds_exactly_one_document() {
    let workspace = Workspace::new();
    for args in [&["status", "--json"][..], &["lint", "--json"], &["run", "--json"]] {
        let output = workspace.cli.azimuth(args);
        output.expect_status(0);
        output.json();
        line_of_repository(&output.stderr, MODEL_REPOSITORY);
    }
}
