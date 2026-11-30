//! Section "The project file of several repositories" of docs/increments/several-repositories.md.

use azimuth_tests::*;

// behavior-several-repositories: The project file lists a repository as `[[repository]]` with `name` and `target`
#[test]
fn the_project_file_lists_each_repository_with_a_name_and_a_target() {
    let workspace = Workspace::new();
    let project = parse_toml(&workspace.model.read(PROJECT_FILE));
    let repositories = project["repository"].as_array().expect("a list of [[repository]]");
    assert_eq!(repositories.len(), 2, "{repositories:?}");
    assert_eq!(repositories[0]["name"].as_str(), Some(MODEL_REPOSITORY));
    assert_eq!(repositories[0]["target"].as_str(), Some("main"));
    workspace.model.azimuth(&["status", "--json"]).expect_status(0);
}

// behavior-several-repositories: An `[[area]]` names its repository with `repository = "<name>"`
#[test]
fn an_area_names_its_repository() {
    let workspace = Workspace::new();
    let project = parse_toml(&workspace.model.read(PROJECT_FILE));
    let areas = project["area"].as_array().expect("a list of [[area]]");
    assert_eq!(areas[1]["name"].as_str(), Some("cli"));
    assert_eq!(areas[1]["repository"].as_str(), Some(CODE_REPOSITORY));
    let output = workspace.model.azimuth(&["lint"]);
    output.expect_status(0);
}

// behavior-several-repositories: The project file holds no mounts
#[test]
fn the_project_file_of_the_workspace_holds_no_mounts_and_is_read() {
    let workspace = Workspace::new();
    assert!(!workspace.model.read(PROJECT_FILE).contains("mounts"));
    workspace.model.azimuth(&["status", "--json"]).expect_status(0);
}

// behavior-several-repositories: `mounts` in the project file is a reading error that names `repository.toml`
#[test]
fn mounts_in_the_project_file_are_a_reading_error_that_names_repository_toml() {
    let workspace = Workspace::new();
    workspace.model.replace(PROJECT_FILE, "name = \"api\"\nrepository = \"payouts\"\n", "name = \"api\"\nrepository = \"payouts\"\nmounts = [\".\"]\n");
    workspace.model.expect_reading_error_naming(PROJECT_FILE, &["repository.toml"]);
}

// behavior-several-repositories: The mounts of an area are in the `repository.toml` of the repository it names
#[test]
fn the_mounts_of_an_area_are_those_of_the_repository_it_names() {
    let workspace = Workspace::new();
    workspace.mount_in_model(&[("api", &["azimuth", "api", "suites"])]);
    workspace.model.write("docs/payouts.md", "a folder that no mount of payouts holds\n");
    let in_model = workspace.model.lint_findings(1);
    assert!(!findings_at(&in_model, "docs", None).is_empty(), "{in_model:#?}");
    let in_cli = workspace.cli.lint_findings(0);
    assert!(in_cli.is_empty(), "{in_cli:#?}");
}

// behavior-several-repositories: The single table `[repository]` is no longer read
#[test]
fn the_single_table_is_not_read() {
    let workspace = Workspace::new();
    workspace.model.write(
        PROJECT_FILE,
        &format!(
            "cli = \"{}\"\n\n[repository]\nname = \"payouts\"\ntarget = \"main\"\n\n[[area]]\nname = \"api\"\nmounts = [\".\"]\n",
            cli_version()
        ),
    );
    workspace.model.azimuth(&["status", "--json"]).expect_status(2);
}

// behavior-several-repositories: The single table `[repository]` is a reading error
#[test]
fn the_single_table_is_a_reading_error_of_the_project_file() {
    let workspace = Workspace::new();
    workspace.model.write(
        PROJECT_FILE,
        &format!("cli = \"{}\"\n\n[repository]\nname = \"payouts\"\ntarget = \"main\"\n", cli_version()),
    );
    workspace.model.expect_reading_error_naming(PROJECT_FILE, &[]);
}

fn single_table_message() -> String {
    let workspace = Workspace::new();
    workspace.model.write(
        PROJECT_FILE,
        &format!("cli = \"{}\"\n\n[repository]\nname = \"payouts\"\ntarget = \"main\"\n", cli_version()),
    );
    workspace.model.reading_error_messages()
}

// behavior-several-repositories: The message for the single table `[repository]` says that the table is no longer read
#[test]
fn the_message_for_the_single_table_says_it_is_no_longer_read() {
    let message = single_table_message();
    assert!(message.contains("no longer read"), "{message}");
}

// behavior-several-repositories: The message for the single table `[repository]` shows one `[[repository]]` for each repository and `repository = "<name>"` in each area
#[test]
fn the_message_for_the_single_table_shows_the_new_form() {
    let message = single_table_message();
    assert!(message.contains("[[repository]]"), "{message}");
    assert!(message.contains("repository = \""), "{message}");
}

// behavior-several-repositories: An area that names no declared repository is a reading error that names the area
#[test]
fn an_area_naming_no_declared_repository_is_a_reading_error() {
    let workspace = Workspace::new();
    workspace.model.append(PROJECT_FILE, "\n[[area]]\nname = \"invoices\"\nrepository = \"payouts-ledger\"\n");
    workspace.model.expect_reading_error_naming(PROJECT_FILE, &["invoices"]);
}

// behavior-several-repositories: A repository declared twice is a reading error that names the repository
#[test]
fn a_repository_declared_twice_is_a_reading_error() {
    let workspace = Workspace::new();
    workspace.model.append(PROJECT_FILE, &format!("\n[[repository]]\nname = \"{CODE_REPOSITORY}\"\ntarget = \"main\"\n"));
    workspace.model.expect_reading_error_naming(PROJECT_FILE, &[CODE_REPOSITORY]);
}

// behavior-several-repositories: Within one repository a folder mounted twice in `repository.toml` is a reading error
#[test]
fn a_folder_mounted_twice_in_one_repository_is_a_reading_error() {
    let workspace = Workspace::new();
    workspace.declare_cli_area("tools");
    workspace.mount_in_cli(&[("cli", &["cli", "suites", "azimuth"]), ("tools", &["suites"])]);
    workspace.cli.expect_reading_error_naming(REPOSITORY_FILE, &[]);
}

// behavior-several-repositories: Within one repository a mount inside another mount in `repository.toml` is a reading error
#[test]
fn a_mount_inside_another_mount_of_one_repository_is_a_reading_error() {
    let workspace = Workspace::new();
    workspace.declare_cli_area("tools");
    workspace.mount_in_cli(&[("cli", &["cli", "suites", "azimuth"]), ("tools", &["cli/inner"])]);
    workspace.cli.expect_reading_error_naming(REPOSITORY_FILE, &[]);
}

// behavior-several-repositories: Overlapping mounts are found in the repository that holds the mounts
#[test]
fn overlapping_mounts_are_found_where_the_mounts_are() {
    let workspace = Workspace::new();
    workspace.declare_cli_area("tools");
    workspace.mount_in_cli(&[("cli", &["cli", "suites", "azimuth"]), ("tools", &["suites"])]);
    workspace.cli.azimuth(&["lint"]).expect_status(2);
    workspace.model.azimuth(&["lint"]).expect_status(0);
}

// behavior-several-repositories: A suite whose `path` lies outside the mounts of its area is found in the repository that holds the mounts
#[test]
fn a_suite_outside_its_mounts_is_found_where_the_mounts_are() {
    let workspace = Workspace::new();
    workspace.mount_in_cli(&[("cli", &["cli", "azimuth"])]);
    workspace.cli.azimuth(&["lint"]).expect_status(2);
    workspace.model.azimuth(&["lint"]).expect_status(0);
}

// behavior-several-repositories: The same path mounted by areas of two different repositories is no overlap
#[test]
fn one_path_mounted_in_two_repositories_is_no_overlap() {
    let workspace = Workspace::new();
    workspace.mount_in_model(&[("api", &["azimuth", "api", "suites"])]);
    workspace.mount_in_cli(&[("cli", &["cli", "suites", "azimuth"])]);
    workspace.model.azimuth(&["lint"]).expect_status(0);
    workspace.cli.azimuth(&["lint"]).expect_status(0);
}

// behavior-several-repositories: A suite whose `path` lies outside the mounts of its area is a reading error
#[test]
fn a_suite_outside_the_mounts_of_its_area_is_a_reading_error() {
    let workspace = Workspace::new();
    workspace.mount_in_cli(&[("cli", &["cli", "azimuth"])]);
    let messages = workspace.cli.reading_error_messages();
    assert!(messages.contains("cli-checks"), "{messages}");
}

// behavior-several-repositories: A suite whose `path` is counted from the root of the repository its area names
#[test]
fn a_suite_path_is_counted_from_the_root_of_its_areas_repository() {
    let workspace = Workspace::new();
    assert!(!workspace.model.path("suites/cli-checks").exists());
    let document = workspace.cli.run_json(&[], 0);
    assert_eq!(state_of(&document, CLI_SHOWS_A_PAYOUT), "passed", "{document:#}");
}

// behavior-several-repositories: A suite whose `path` lies inside the mounts of its area is read
#[test]
fn a_suite_inside_the_mounts_of_its_area_is_read() {
    let workspace = Workspace::new();
    workspace.mount_in_cli(&[("cli", &["cli", "suites", "azimuth"])]);
    workspace.cli.azimuth(&["lint"]).expect_status(0);
    let document = workspace.cli.run_json(&[], 0);
    assert_eq!(state_of(&document, CLI_SHOWS_A_PAYOUT), "passed", "{document:#}");
}
