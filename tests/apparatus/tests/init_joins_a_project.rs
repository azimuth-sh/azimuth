//! Section "`azimuth init --model <folder>` joins a project" of docs/increments/several-repositories.md.

use azimuth_tests::*;

fn join(workspace: &Workspace, folder: &str) -> Output {
    workspace.cli.azimuth(&["init", "--model", folder])
}

fn checkouts(repo: &Repo) -> toml::Table {
    parse_toml(&repo.read(CHECKOUTS_FILE))
}

// behavior-several-repositories: `azimuth init --model <folder>` reads the `repository.toml` of the model checkout in that folder
#[test]
fn init_model_reads_the_repository_toml_of_the_model_checkout() {
    let workspace = Workspace::before_joining();
    let moved = workspace.folder("payouts-main-checkout");
    std::fs::rename(workspace.model.root(), &moved).unwrap();
    join(&workspace, "../payouts-main-checkout").expect_status(0);
    let written = parse_toml(&workspace.cli.read(REPOSITORY_FILE));
    assert_eq!(written["model_repository"].as_str(), Some(MODEL_REPOSITORY), "{written:?}");
}

// behavior-several-repositories: It writes this repository's `repository.toml` with the model's `model_repository` and this repository's own name
#[test]
fn init_model_writes_the_model_repository_and_the_own_name() {
    let workspace = Workspace::before_joining();
    join(&workspace, "../payouts").expect_status(0);
    let written = parse_toml(&workspace.cli.read(REPOSITORY_FILE));
    assert_eq!(written["model_repository"].as_str(), Some(MODEL_REPOSITORY), "{written:?}");
    assert_eq!(written["name"].as_str(), Some(CODE_REPOSITORY), "{written:?}");
}

// behavior-several-repositories: It writes the model's line in `.azimuth/checkouts.toml`
#[test]
fn init_model_writes_the_line_of_the_model() {
    let workspace = Workspace::before_joining();
    join(&workspace, "../payouts").expect_status(0);
    assert!(checkouts(&workspace.cli).contains_key(MODEL_REPOSITORY));
}

// behavior-several-repositories: The line maps the model repository's name to the folder of the model checkout
#[test]
fn the_line_maps_the_name_of_the_model_to_its_folder() {
    let workspace = Workspace::before_joining();
    join(&workspace, "../payouts").expect_status(0);
    assert_eq!(checkouts(&workspace.cli)[MODEL_REPOSITORY].as_str(), Some("../payouts"));
}

// behavior-several-repositories: It prints the `[[repository]]` of this repository for a person to add to the project file of the model
#[test]
fn init_model_prints_the_repository_table() {
    let workspace = Workspace::before_joining();
    let output = join(&workspace, "../payouts");
    output.expect_status(0);
    let text = output.text();
    let at = text.find("[[repository]]").unwrap_or_else(|| panic!("no [[repository]] printed:\n{text}"));
    assert!(text[at..].lines().take(3).any(|line| line.trim() == format!("name = \"{CODE_REPOSITORY}\"")), "{text}");
}

// behavior-several-repositories: It prints one `[[area]]` with its `name` and `repository`
#[test]
fn init_model_prints_one_area_with_a_name_and_a_repository() {
    let workspace = Workspace::before_joining();
    let output = join(&workspace, "../payouts");
    output.expect_status(0);
    let text = output.text();
    assert_eq!(text.matches("[[area]]").count(), 1, "{text}");
    let at = text.find("[[area]]").unwrap();
    let block: Vec<&str> = text[at..].lines().skip(1).take(2).map(str::trim).collect();
    assert!(block.iter().any(|line| line.starts_with("name = ")), "{text}");
    assert!(block.iter().any(|line| line.starts_with("repository = ")), "{text}");
}

// behavior-several-repositories: The `repository.toml` it writes holds one `[[area]]` that mounts all of this repository
#[test]
fn init_model_mounts_all_of_this_repository_in_one_area() {
    let workspace = Workspace::before_joining();
    join(&workspace, "../payouts").expect_status(0);
    let written = parse_toml(&workspace.cli.read(REPOSITORY_FILE));
    let areas = written["area"].as_array().expect("an [[area]] list");
    assert_eq!(areas.len(), 1, "{written:?}");
    assert_eq!(areas[0]["mounts"].as_array().unwrap(), &vec![toml::Value::String(".".into())]);
}

// behavior-several-repositories: The printed area is named after this repository and names it with `repository = "<name>"`
#[test]
fn the_printed_area_is_named_after_this_repository() {
    let workspace = Workspace::before_joining();
    let output = join(&workspace, "../payouts");
    output.expect_status(0);
    let text = output.text();
    let at = text.find("[[area]]").unwrap_or_else(|| panic!("no area printed:\n{text}"));
    let block: Vec<&str> = text[at..].lines().skip(1).take(2).map(str::trim).collect();
    assert!(block.contains(&format!("name = \"{CODE_REPOSITORY}\"").as_str()), "{text}");
    assert!(block.contains(&format!("repository = \"{CODE_REPOSITORY}\"").as_str()), "{text}");
}

// behavior-several-repositories: It prints the suites of this repository
#[test]
fn init_model_prints_the_suites_of_this_repository() {
    let workspace = Workspace::before_joining();
    let output = join(&workspace, "../payouts");
    output.expect_status(0);
    let text = output.text();
    assert!(text.contains("[[suite]]") && text.contains("path = \"cargo\""), "{text}");
}

// behavior-several-repositories: It never edits the model checkout
#[test]
fn init_model_never_edits_the_model_checkout() {
    let workspace = Workspace::before_joining();
    let before = workspace.model.snapshot();
    join(&workspace, "../payouts").expect_status(0);
    assert_eq!(workspace.model.snapshot(), before);
}

/// A code repository that has joined: it holds its own `azimuth/repository.toml`.
fn joined() -> Workspace {
    let workspace = Workspace::before_joining();
    workspace.cli.write(REPOSITORY_FILE, &repository_file(MODEL_REPOSITORY, CODE_REPOSITORY, &[("cli", &["."])]));
    workspace.cli.commit_all("joined");
    workspace
}

// behavior-several-repositories: In a repository that already has `azimuth/repository.toml` it refuses
#[test]
fn init_model_refuses_where_repository_toml_exists() {
    let workspace = joined();
    let output = join(&workspace, "../payouts");
    assert_ne!(output.status, 0, "init did not refuse:\n{}", output.text());
    assert!(output.text().contains("repository.toml"), "the refusal does not name the file:\n{}", output.text());
}

// behavior-several-repositories: A refused `azimuth init --model` changes no file
#[test]
fn a_refused_init_model_changes_no_file() {
    let workspace = joined();
    let cli = workspace.cli.snapshot();
    let model = workspace.model.snapshot();
    let output = join(&workspace, "../payouts");
    assert!(output.text().contains("repository.toml"), "the refusal does not name the file:\n{}", output.text());
    assert_eq!(workspace.cli.snapshot(), cli);
    assert_eq!(workspace.model.snapshot(), model);
}

// behavior-several-repositories: A folder whose `azimuth/repository.toml` is missing is refused with status 2
#[test]
fn a_folder_without_repository_toml_is_refused() {
    let workspace = Workspace::before_joining();
    workspace.model.remove(REPOSITORY_FILE);
    let output = join(&workspace, "../payouts");
    output.expect_status(2);
    assert!(output.text().contains("repository.toml"), "{}", output.text());
}

/// A second code repository of the project, beside the others, that has joined.
fn other_code_repository(workspace: &Workspace) -> Repo {
    let other = workspace.model.neighbor("payouts-other");
    other.write(REPOSITORY_FILE, &repository_file(MODEL_REPOSITORY, "payouts-other", &[("other", &["."])]));
    other.commit_all("another code repository");
    other
}

// behavior-several-repositories: A folder that is not the checkout of its own model repository is refused with status 2
#[test]
fn a_folder_that_is_not_a_model_checkout_is_refused() {
    let workspace = Workspace::before_joining();
    other_code_repository(&workspace);
    let output = join(&workspace, "../payouts-other");
    output.expect_status(2);
    assert!(output.text().contains("payouts-other"), "{}", output.text());
}

// behavior-several-repositories: When the folder is refused, nothing is written
#[test]
fn when_the_folder_is_refused_nothing_is_written() {
    let workspace = Workspace::before_joining();
    other_code_repository(&workspace);
    let before = workspace.cli.snapshot();
    let output = join(&workspace, "../payouts-other");
    output.expect_status(2);
    assert!(output.text().contains("payouts-other"), "{}", output.text());
    assert_eq!(workspace.cli.snapshot(), before);
}

// behavior-several-repositories: Init does not ask the model's project file to list this repository
#[test]
fn init_model_works_when_the_model_does_not_list_this_repository_yet() {
    let workspace = Workspace::before_joining();
    workspace.model.write(PROJECT_FILE, &project_file(&[MODEL_REPOSITORY]));
    workspace.model.commit_all("the model before the code repository is listed");
    join(&workspace, "../payouts").expect_status(0);
    assert!(workspace.cli.path(REPOSITORY_FILE).is_file());
}

// behavior-several-repositories: An absolute folder goes into `.azimuth/checkouts.toml` as it was given
#[test]
fn an_absolute_folder_goes_into_checkouts_as_it_was_given() {
    let workspace = Workspace::before_joining();
    let absolute = workspace.model.root().to_str().unwrap().to_string();
    join(&workspace, &absolute).expect_status(0);
    assert_eq!(checkouts(&workspace.cli)[MODEL_REPOSITORY].as_str(), Some(absolute.as_str()));
}

// behavior-several-repositories: A relative folder goes into `.azimuth/checkouts.toml` relative to the worktree's root
#[test]
fn a_relative_folder_goes_into_checkouts_relative_to_the_worktrees_root() {
    let workspace = Workspace::before_joining();
    let below = workspace.cli.path("cargo/src");
    let output = workspace.cli.azimuth_in(
        &below,
        &["init", "--model", "../../../payouts"],
        &[("PATH", &workspace.cli.path_without_programs(&["dotnet", "npx"]))],
    );
    output.expect_status(0);
    assert_eq!(checkouts(&workspace.cli)[MODEL_REPOSITORY].as_str(), Some("../payouts"));
}
