//! Section "The file `azimuth/repository.toml`" of docs/increments/several-repositories.md.

use azimuth_tests::*;

// behavior-several-repositories: A repository's `azimuth/repository.toml` holds `model_repository` and `name`
#[test]
fn a_code_repository_is_read_by_the_name_its_repository_toml_holds() {
    let workspace = Workspace::new();
    let output = workspace.cli.azimuth(&["lint"]);
    output.expect_status(0);
    assert!(output.text().contains(CODE_REPOSITORY), "{}", output.text());
}

// behavior-several-repositories: The model repository holds `azimuth/repository.toml` too
#[test]
fn the_model_repository_is_read_through_its_own_repository_toml() {
    let workspace = Workspace::new();
    assert!(workspace.model.path(REPOSITORY_FILE).is_file());
    let output = workspace.model.azimuth(&["lint"]);
    output.expect_status(0);
    assert!(output.text().contains(MODEL_REPOSITORY), "{}", output.text());
}

// behavior-several-repositories: A repository whose `name` equals its `model_repository` is the model repository, and it alone holds the project file
#[test]
fn a_repository_named_as_its_model_reads_its_own_project_file() {
    let repo = Repo::sample();
    assert!(!repo.path(CHECKOUTS_FILE).exists());
    repo.azimuth(&["status", "--json"]).expect_status(0);
}

// behavior-several-repositories: The repository that lint, run and status read is the one that `repository.toml` names by `name`
#[test]
fn the_repository_read_is_the_one_its_repository_toml_names_not_its_folder() {
    let workspace = Workspace::new();
    let renamed = workspace.folder("payouts-cli-second-clone");
    std::fs::rename(workspace.cli.root(), &renamed).unwrap();
    let output = workspace.cli.azimuth_in(&renamed, &["status", "--json"], &[]);
    output.expect_status(0);
    let repositories = output.json()["repositories"].as_array().cloned().unwrap_or_default();
    let read: Vec<&serde_json::Value> = repositories
        .iter()
        .filter(|entry| all_strings(entry).iter().any(|text| text.ends_with("payouts-cli-second-clone")))
        .collect();
    assert_eq!(read.len(), 1, "{repositories:#?}");
    assert!(all_strings(read[0]).iter().any(|text| text == CODE_REPOSITORY), "{:#}", read[0]);
}

// behavior-several-repositories: A project file in a repository that is not the model repository is a reading error that names the repository
#[test]
fn a_project_file_in_a_code_repository_is_a_reading_error() {
    let workspace = Workspace::new();
    workspace.cli.write(PROJECT_FILE, &workspace.model.read(PROJECT_FILE));
    workspace.cli.commit_all("a copy of the project file");
    let messages = workspace.cli.reading_error_messages();
    assert!(messages.contains(CODE_REPOSITORY), "{messages}");
}

// behavior-several-repositories: A model repository with no project file is a reading error that names the repository
#[test]
fn a_model_repository_with_no_project_file_is_a_reading_error() {
    let workspace = Workspace::new();
    workspace.model.remove(PROJECT_FILE);
    workspace.model.commit_all("no project file");
    let messages = workspace.model.reading_error_messages();
    assert!(messages.contains(MODEL_REPOSITORY), "{messages}");
}

// behavior-several-repositories: A `model_repository` that names no repository the project file declares is a reading error that names both
#[test]
fn a_model_repository_that_no_repository_declares_is_a_reading_error() {
    let workspace = Workspace::new();
    workspace
        .model
        .write(REPOSITORY_FILE, &repository_file("ledger", "ledger", &[("api", &["."])]));
    workspace.model.commit_all("a model repository nobody declares");
    let messages = workspace.model.reading_error_messages();
    assert!(messages.contains("ledger"), "{messages}");
}

// behavior-several-repositories: A `repository.toml` with a missing key is a reading error that names the file and the key
#[test]
fn a_repository_toml_with_a_missing_key_is_a_reading_error() {
    for (missing, kept) in [("name", "model_repository = \"payouts\"\n"), ("model_repository", "name = \"payouts-cli\"\n")] {
        let workspace = Workspace::new();
        workspace.cli.write(REPOSITORY_FILE, &format!("{kept}\n[[area]]\nname = \"cli\"\nmounts = [\".\"]\n"));
        workspace.cli.commit_all("a key is missing");
        workspace.cli.expect_reading_error_naming(REPOSITORY_FILE, &[missing]);
    }
}

// behavior-several-repositories: A `repository.toml` with a key besides the two is a reading error that names the file and the key
#[test]
fn a_repository_toml_with_another_key_is_a_reading_error() {
    let workspace = Workspace::new();
    let text = workspace.cli.read(REPOSITORY_FILE);
    workspace.cli.write(REPOSITORY_FILE, &format!("colour = \"blue\"\n{text}"));
    workspace.cli.commit_all("a third key");
    workspace.cli.expect_reading_error_naming(REPOSITORY_FILE, &["colour"]);
}

// behavior-several-repositories: A `repository.toml` with a table besides `[[area]]` is a reading error that names the file and the key
#[test]
fn a_repository_toml_with_another_table_is_a_reading_error() {
    let workspace = Workspace::new();
    workspace.cli.append(REPOSITORY_FILE, "\n[shelf]\nname = \"north\"\n");
    workspace.cli.commit_all("another table");
    workspace.cli.expect_reading_error_naming(REPOSITORY_FILE, &["shelf"]);
}

// behavior-several-repositories: A `repository.toml` that is not TOML is a reading error that names the file
#[test]
fn a_repository_toml_that_is_not_toml_is_a_reading_error() {
    let workspace = Workspace::new();
    workspace.cli.write(REPOSITORY_FILE, "this is = = not toml [\n");
    workspace.cli.commit_all("not TOML");
    workspace.cli.expect_reading_error_naming(REPOSITORY_FILE, &[]);
}

// behavior-several-repositories: Besides the two keys a `repository.toml` holds only `[[area]]` entries, each with `name` and `mounts`
#[test]
fn an_area_entry_without_mounts_or_with_another_key_is_a_reading_error() {
    let workspace = Workspace::new();
    workspace.cli.write(
        REPOSITORY_FILE,
        "model_repository = \"payouts\"\nname = \"payouts-cli\"\n\n[[area]]\nname = \"cli\"\nmounts = [\".\"]\ntarget = \"main\"\n",
    );
    workspace.cli.commit_all("an area with a key of its own");
    workspace.cli.expect_reading_error_naming(REPOSITORY_FILE, &["target"]);
}

// behavior-several-repositories: The mounts of an area are paths from the root of the repository whose `repository.toml` holds them
#[test]
fn the_mounts_are_paths_from_the_root_of_their_repository() {
    let workspace = Workspace::new();
    workspace.cli.write(REPOSITORY_FILE, &repository_file(MODEL_REPOSITORY, CODE_REPOSITORY, &[("cli", &["cli", "suites", "azimuth"])]));
    workspace.cli.commit_all("mounts by folder");
    let findings = workspace.cli.lint_findings(0);
    assert!(findings.is_empty(), "{findings:#?}");
    workspace.cli.write("tools/build.txt", "a file under no mount\n");
    let findings = workspace.cli.lint_findings(1);
    assert!(!findings_at(&findings, "tools", None).is_empty(), "{findings:#?}");
}

// behavior-several-repositories: An area in a repository's `repository.toml` that the project file does not declare for that repository is a reading error that names the area and the repository
#[test]
fn an_area_the_project_file_does_not_declare_for_the_repository_is_a_reading_error() {
    let workspace = Workspace::new();
    workspace.cli.write(
        REPOSITORY_FILE,
        &repository_file(MODEL_REPOSITORY, CODE_REPOSITORY, &[("cli", &["cli", "azimuth"]), ("tools", &["suites"])]),
    );
    workspace.cli.commit_all("an area nobody declared");
    workspace.cli.expect_reading_error_naming(REPOSITORY_FILE, &["tools", CODE_REPOSITORY]);
}

// behavior-several-repositories: An area that the project file declares for a repository, with no entry in its `repository.toml`, is a reading error that names the area and the repository
#[test]
fn an_area_the_project_file_declares_with_no_entry_is_a_reading_error() {
    let workspace = Workspace::new();
    workspace.model.append(
        PROJECT_FILE,
        &format!("\n[[area]]\nname = \"tools\"\nrepository = \"{CODE_REPOSITORY}\"\n"),
    );
    workspace.model.commit_all("an area for the code repository");
    let messages = workspace.cli.reading_error_messages();
    assert!(messages.contains("tools") && messages.contains(CODE_REPOSITORY), "{messages}");
}

// behavior-alpha-14-names: Any area may have `mounts = []`, and no key marks a component as external
#[test]
fn an_area_with_empty_mounts_is_read_and_its_files_are_in_no_area() {
    let workspace = Workspace::new();
    workspace.declare_cli_area("bank");
    workspace.model.commit_all("an area for the bank");
    workspace.mount_in_cli(&[("cli", &["suites", "azimuth"]), ("bank", &[])]);
    workspace.cli.commit_all("an area that mounts nothing");
    let findings = workspace.cli.lint_findings(1);
    assert!(!findings_at(&findings, "cli", None).is_empty(), "{findings:#?}");
}

// behavior-several-repositories: Lint finds the two mismatches of an area in the repository whose `repository.toml` is concerned
#[test]
fn lint_in_the_code_repository_finds_the_mismatch_of_its_area() {
    let workspace = Workspace::new();
    workspace.cli.write(
        REPOSITORY_FILE,
        &repository_file(MODEL_REPOSITORY, CODE_REPOSITORY, &[("cli", &["."]), ("tools", &["suites"])]),
    );
    workspace.cli.commit_all("an area nobody declared");
    let output = workspace.cli.azimuth(&["lint", "--json"]);
    output.expect_status(2);
    assert!(output.text().contains("tools"), "{}", output.text());
}

// behavior-several-repositories: Lint in a code repository reads the project file for the mismatches from its model checkout
#[test]
fn lint_in_the_code_repository_reads_the_project_file_of_its_model_checkout() {
    let workspace = Workspace::new();
    workspace.cli.azimuth(&["lint"]).expect_status(0);
    workspace.model.append(
        PROJECT_FILE,
        &format!("\n[[area]]\nname = \"tools\"\nrepository = \"{CODE_REPOSITORY}\"\n"),
    );
    let output = workspace.cli.azimuth(&["lint"]);
    output.expect_status(2);
    assert!(output.text().contains("tools"), "{}", output.text());
}

// behavior-several-repositories: The areas of this repository are declared by name in the project file and mounted in `repository.toml`
#[test]
fn an_area_is_declared_in_the_project_file_and_mounted_in_repository_toml() {
    let workspace = Workspace::new();
    let project = parse_toml(&workspace.model.read(PROJECT_FILE));
    let cli_area = project["area"]
        .as_array()
        .unwrap()
        .iter()
        .find(|area| area["name"].as_str() == Some("cli"))
        .expect("the project file declares the area cli");
    assert!(cli_area.get("mounts").is_none(), "{cli_area:?}");
    let own = parse_toml(&workspace.cli.read(REPOSITORY_FILE));
    assert_eq!(own["area"][0]["name"].as_str(), Some("cli"));
    assert_eq!(own["area"][0]["mounts"][0].as_str(), Some("."));
    workspace.cli.azimuth(&["lint"]).expect_status(0);
}

// behavior-several-repositories: A reading error ends the command with status 2
#[test]
fn a_reading_error_ends_the_command_with_status_two() {
    let workspace = Workspace::new();
    workspace.cli.write(REPOSITORY_FILE, "not = = toml\n");
    workspace.cli.commit_all("a reading error");
    for args in [&["status"][..], &["lint"], &["run"]] {
        workspace.cli.azimuth(args).expect_status(2);
    }
}
