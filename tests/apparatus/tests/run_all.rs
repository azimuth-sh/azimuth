//! Sections "Without `--all`, a repository plans only its own Checks", "`azimuth run --all`",
//! "What the inputs of a Check are" and "The areas in `repository.toml` are class D" of
//! docs/increments/several-repositories.md.

use azimuth_tests::*;

/// Both repositories name each other's checkout: the code repository names the model, and the
/// model names the code repository.
fn wired() -> Workspace {
    let workspace = Workspace::new();
    workspace.model_names_cli();
    workspace
}

fn run_all(repo: &Repo, status: i32) -> serde_json::Value {
    repo.run_json(&["--all"], status)
}

fn canonical(path: &std::path::Path) -> std::path::PathBuf {
    std::fs::canonicalize(path).unwrap()
}

// behavior-several-repositories: A repository plans only the Checks of its own areas
#[test]
fn a_repository_plans_only_the_checks_of_its_own_areas() {
    let workspace = wired();
    let document = workspace.model.run_json(&[], 0);
    assert_eq!(state_of(&document, API_LISTS_PAYOUTS), "passed", "{document:#}");
    assert_eq!(workspace.model.requested_checks(), set_of(&[API_LISTS_PAYOUTS]));
}

// behavior-several-repositories: A Check of another area is listed as living there
#[test]
fn a_check_of_another_area_is_listed_as_living_there() {
    let workspace = wired();
    let output = workspace.model.azimuth(&["run"]);
    output.expect_status(0);
    let line = output.text().lines().find(|line| line.contains(CLI_SHOWS_A_PAYOUT)).map(str::to_string);
    let line = line.unwrap_or_else(|| panic!("run does not list {CLI_SHOWS_A_PAYOUT}:\n{}", output.text()));
    assert!(line.contains(CODE_REPOSITORY), "{line}");
}

// behavior-several-repositories: A Check of another area is neither owed nor kept in this plan
#[test]
fn a_check_of_another_area_is_neither_owed_nor_kept_in_this_plan() {
    let workspace = wired();
    let document = workspace.model.run_json(&[], 0);
    assert_eq!(document["outcome"], "success", "{document:#}");
    if let Some(entry) = checks_by_id(&document).get(CLI_SHOWS_A_PAYOUT) {
        assert!(!["owed", "kept", "passed", "failed"].contains(&entry["state"].as_str().unwrap_or_default()), "{entry:#}");
    }
}

// behavior-several-repositories: Without `--all`, `azimuth run` plans and runs only the Checks of the areas of its own repository
#[test]
fn run_without_all_runs_only_the_checks_of_its_own_repository() {
    let workspace = wired();
    workspace.model.run_json(&[], 0);
    assert_eq!(workspace.model.requested_checks(), set_of(&[API_LISTS_PAYOUTS]));
    assert!(workspace.cli.results_of(CLI_SHOWS_A_PAYOUT).is_empty());
}

// behavior-several-repositories: `azimuth run --all` runs the Checks that this repository plans
#[test]
fn run_all_runs_the_checks_that_this_repository_plans() {
    let workspace = wired();
    let document = run_all(&workspace.model, 0);
    assert_eq!(state_of(&document, API_LISTS_PAYOUTS), "passed", "{document:#}");
}

// behavior-several-repositories: It runs the Checks that each repository named in `.azimuth/checkouts.toml` plans
#[test]
fn run_all_runs_the_checks_that_each_named_repository_plans() {
    let workspace = wired();
    let document = run_all(&workspace.model, 0);
    assert_eq!(state_of(&document, CLI_SHOWS_A_PAYOUT), "passed", "{document:#}");
}

// behavior-several-repositories: Each runs in its own repository's folders
#[test]
fn each_check_runs_in_its_own_repositorys_folders() {
    let workspace = wired();
    run_all(&workspace.model, 0);
    let mut folders: Vec<(String, std::path::PathBuf)> = workspace
        .model
        .adapter_runs()
        .iter()
        .map(|start| {
            (
                start["request"]["suite"].as_str().unwrap_or_default().to_string(),
                canonical(std::path::Path::new(start["cwd"].as_str().unwrap_or_default())),
            )
        })
        .collect();
    folders.sort();
    assert_eq!(
        folders,
        vec![
            ("suites/api-checks".to_string(), canonical(&workspace.model.path("suites/api-checks"))),
            ("suites/cli-checks".to_string(), canonical(&workspace.cli.path("suites/cli-checks"))),
        ]
    );
}

// behavior-several-repositories: Each runs under the pin of the model
#[test]
fn each_check_runs_under_the_pin_of_the_model() {
    let workspace = wired();
    workspace.model.replace(PROJECT_FILE, &format!("cli = \"{}\"", cli_version()), &format!("cli = \"{OTHER_CLI}\""));
    let output = workspace.cli.azimuth(&["run", "--all"]);
    output.expect_status(2);
    assert!(output.text().contains(OTHER_CLI), "{}", output.text());
    assert!(workspace.cli.adapter_starts().is_empty());
}

// behavior-several-repositories: Each result goes into the local store of the repository that plans its Check
#[test]
fn each_result_goes_into_the_store_of_the_repository_that_plans_its_check() {
    let workspace = wired();
    run_all(&workspace.model, 0);
    assert_eq!(workspace.model.results_of(API_LISTS_PAYOUTS).len(), 1);
    assert_eq!(workspace.cli.results_of(CLI_SHOWS_A_PAYOUT).len(), 1);
}

fn state_in_status(repo: &Repo, check: &str) -> String {
    let document = repo.status_json();
    status_checks(&document)[check]["state"].as_str().unwrap_or_default().to_string()
}

// behavior-several-repositories: Status in either repository sees each result
#[test]
fn status_in_the_model_repository_sees_each_result() {
    let workspace = wired();
    run_all(&workspace.model, 0);
    assert_eq!(state_in_status(&workspace.model, API_LISTS_PAYOUTS), "kept");
    assert_eq!(state_in_status(&workspace.model, CLI_SHOWS_A_PAYOUT), "kept");
}

// behavior-several-repositories: Status in either repository sees each result
#[test]
fn status_in_the_code_repository_sees_each_result() {
    let workspace = wired();
    run_all(&workspace.model, 0);
    assert_eq!(state_in_status(&workspace.cli, API_LISTS_PAYOUTS), "kept");
    assert_eq!(state_in_status(&workspace.cli, CLI_SHOWS_A_PAYOUT), "kept");
}

// behavior-several-repositories: A result of a Check of another repository goes into that repository's store
#[test]
fn a_result_of_another_repositorys_check_goes_into_its_store() {
    let workspace = wired();
    run_all(&workspace.model, 0);
    let (_, record) = workspace.cli.results_of(CLI_SHOWS_A_PAYOUT).remove(0);
    assert_eq!(record["subjects"][0]["name"], CLI_SHOWS_A_PAYOUT);
}

// behavior-several-repositories: A result is not copied into the store of the repository that ran it
#[test]
fn a_result_is_not_copied_into_the_store_of_the_repository_that_ran_it() {
    let workspace = wired();
    run_all(&workspace.model, 0);
    assert!(workspace.model.results_of(CLI_SHOWS_A_PAYOUT).is_empty());
}

// behavior-several-repositories: Status reads the results of another repository from that repository's local store when an entry names its checkout
#[test]
fn status_reads_the_results_of_another_repository_from_its_store() {
    let workspace = wired();
    workspace.cli.run_json(&[], 0);
    assert!(workspace.model.results_of(CLI_SHOWS_A_PAYOUT).is_empty());
    assert_eq!(state_in_status(&workspace.model, CLI_SHOWS_A_PAYOUT), "kept");
}

// behavior-several-repositories: A repository of the project with no entry is skipped
#[test]
fn run_all_skips_a_repository_with_no_entry() {
    let workspace = Workspace::new();
    let document = run_all(&workspace.model, 0);
    assert_eq!(state_of(&document, API_LISTS_PAYOUTS), "passed", "{document:#}");
    assert_eq!(workspace.model.requested_checks(), set_of(&[API_LISTS_PAYOUTS]));
}

// behavior-several-repositories: The run prints a repository with no entry as "not read here"
#[test]
fn the_run_prints_a_repository_with_no_entry_as_not_read_here() {
    let workspace = Workspace::new();
    let output = workspace.model.azimuth(&["run", "--all"]);
    output.expect_status(0);
    let line = line_of_repository(&output.text(), CODE_REPOSITORY);
    assert!(line.contains("not read here"), "{line}");
}

// behavior-several-repositories: `--all` belongs to the local lane
#[test]
fn all_belongs_to_the_local_lane() {
    let workspace = wired();
    let document = workspace.model.run_json(&["--lane", "local", "--all"], 0);
    assert_eq!(document["lane"], "local", "{document:#}");
    assert_eq!(state_of(&document, CLI_SHOWS_A_PAYOUT), "passed", "{document:#}");
}

// behavior-several-repositories: `azimuth run --lane commit --all` is a wrong argument
#[test]
fn run_lane_commit_all_is_a_wrong_argument() {
    let workspace = wired();
    run_all(&workspace.model, 0);
    workspace.model.clear_log();
    let output = workspace.model.azimuth(&["run", "--lane", "commit", "--all"]);
    assert_ne!(output.status, 0);
    assert!(workspace.model.adapter_starts().is_empty());
    assert!(output.text().contains("--all"), "{}", output.text());
}

// behavior-several-repositories: `azimuth run --lane commit --all` ends with status 2
#[test]
fn run_lane_commit_all_ends_with_status_two() {
    let workspace = wired();
    run_all(&workspace.model, 0);
    let output = workspace.model.azimuth(&["run", "--lane", "commit", "--all"]);
    output.expect_status(2);
    assert!(output.text().contains("--all"), "{}", output.text());
}

// behavior-several-repositories: Under `--all` the command reads one model
#[test]
fn run_all_reads_one_model() {
    let workspace = Workspace::new();
    workspace.deploy_with_another_model();
    let document = run_all(&workspace.cli, 0);
    assert_eq!(state_of(&document, DEPLOY_DECLARES_SERVICE), "passed", "{document:#}");
}

// behavior-several-repositories: Every suite runs under the pin of that model
#[test]
fn every_suite_runs_under_the_pin_of_that_model() {
    let workspace = Workspace::new();
    workspace.deploy_with_another_model();
    let document = run_all(&workspace.cli, 0);
    for check in [API_LISTS_PAYOUTS, CLI_SHOWS_A_PAYOUT, DEPLOY_DECLARES_SERVICE] {
        assert_eq!(state_of(&document, check), "passed", "{document:#}");
    }
}

// behavior-several-repositories: Under `--all` each entry of `suites` and of `checks` in `run-1` has `repository`, the name of the repository that plans it
#[test]
fn each_suite_and_check_has_the_repository_that_plans_it() {
    let workspace = wired();
    let document = run_all(&workspace.model, 0);
    let by_name = |list: &str, key: &str, value: &str| {
        document[list]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry[key] == value)
            .unwrap_or_else(|| panic!("no {value} in {list}:\n{document:#}"))["repository"]
            .clone()
    };
    assert_eq!(by_name("suites", "name", "api-checks"), MODEL_REPOSITORY);
    assert_eq!(by_name("suites", "name", "cli-checks"), CODE_REPOSITORY);
    assert_eq!(by_name("checks", "id", API_LISTS_PAYOUTS), MODEL_REPOSITORY);
    assert_eq!(by_name("checks", "id", CLI_SHOWS_A_PAYOUT), CODE_REPOSITORY);
}

fn run_all_text(workspace: &Workspace) -> String {
    let output = workspace.model.azimuth(&["run", "--all"]);
    output.expect_status(0);
    output.text()
}

fn name_comes_before(text: &str, word: &str) {
    let line = text.lines().find(|line| line.contains(word)).unwrap_or_else(|| panic!("no line holds {word}:\n{text}"));
    assert!(line.find(CODE_REPOSITORY).is_some_and(|name| name < line.find(word).unwrap()), "{line}");
}

// behavior-several-repositories: The text output puts the repository's name before each suite of another repository
#[test]
fn the_text_puts_the_repositorys_name_before_a_suite_of_another_repository() {
    let workspace = wired();
    name_comes_before(&run_all_text(&workspace), "cli-checks");
}

// behavior-several-repositories: The text output puts the repository's name before each Check of another repository
#[test]
fn the_text_puts_the_repositorys_name_before_a_check_of_another_repository() {
    let workspace = wired();
    name_comes_before(&run_all_text(&workspace), CLI_SHOWS_A_PAYOUT);
}

// behavior-several-repositories: `--all` on `azimuth run` widens the command to every repository that `.azimuth/checkouts.toml` names
#[test]
fn all_widens_run_to_every_repository_the_checkouts_file_names() {
    let workspace = Workspace::new();
    workspace.deploy_with_another_model();
    let document = run_all(&workspace.cli, 0);
    let repositories: std::collections::BTreeSet<String> = document["checks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["repository"].as_str().unwrap_or_default().to_string())
        .collect();
    assert_eq!(repositories, [MODEL_REPOSITORY, CODE_REPOSITORY, DEPLOY_REPOSITORY].iter().map(|name| name.to_string()).collect(), "{document:#}");
}

// behavior-several-repositories: While the fingerprint is coarse, the inputs of a Check are its claim and every file of the repository its suite lives in
#[test]
fn the_inputs_of_a_check_are_its_claim_and_every_file_of_its_suites_repository() {
    let workspace = wired();
    workspace.cli.run_json(&[], 0);
    workspace.cli.write("cli/help.txt", "a file of the repository the suite lives in\n");
    let document = workspace.cli.check_show(CLI_SHOWS_A_PAYOUT);
    assert_eq!(document["state"], "owed", "{document:#}");
    assert_eq!(document["reason"], "an input changed", "{document:#}");
    assert_eq!(files_changed(&document), vec!["cli/help.txt".to_string()], "{document:#}");
}

// behavior-several-repositories: An edit of a file of another repository leaves the stored result of a Check kept
#[test]
fn an_edit_of_a_file_of_another_repository_leaves_the_result_kept() {
    let workspace = wired();
    workspace.cli.run_json(&[], 0);
    workspace.model.append("api/payouts.txt", "an edit in another repository\n");
    let document = workspace.cli.check_show(CLI_SHOWS_A_PAYOUT);
    assert_eq!(document["state"], "kept", "{document:#}");
}

// behavior-several-repositories: A change that edits the areas in a `repository.toml` is of class D in `azimuth change diff`
#[test]
fn an_edit_of_the_areas_in_repository_toml_is_class_d() {
    let workspace = Workspace::new();
    workspace.cli.git(&["checkout", "--quiet", "-b", "change"]);
    workspace.mount_in_cli(&[("cli", &["cli", "suites", "azimuth"])]);
    workspace.cli.write("tools/build.txt", "a folder the change places\n");
    workspace.mount_in_cli(&[("cli", &["cli", "suites", "azimuth", "tools"])]);
    workspace.cli.commit_all("place tools in the area cli");
    let output = workspace.cli.azimuth(&["change", "diff", "--json"]);
    output.expect_status(0);
    let document = output.json();
    assert_eq!(document["class"], "D", "{document:#}");
}

fn check_run_in_the_model(workspace: &Workspace) -> Output {
    workspace.model.azimuth(&["check", "run", CLI_SHOWS_A_PAYOUT, "--json"])
}

// behavior-several-repositories: `azimuth check run <id>` runs a Check of another repository in that repository's checkout
#[test]
fn check_run_runs_a_check_of_another_repository_in_that_repositorys_checkout() {
    let workspace = wired();
    check_run_in_the_model(&workspace).expect_status(0);
    let runs = workspace.model.adapter_runs();
    assert_eq!(runs.len(), 1, "{runs:#?}");
    assert_eq!(
        canonical(std::path::Path::new(runs[0]["cwd"].as_str().unwrap_or_default())),
        canonical(&workspace.cli.path("suites/cli-checks"))
    );
    assert_eq!(workspace.model.requested_checks(), set_of(&[CLI_SHOWS_A_PAYOUT]));
}

// behavior-several-repositories: Its result goes into that repository's store
#[test]
fn the_result_of_check_run_goes_into_the_store_of_the_repository_of_the_check() {
    let workspace = wired();
    check_run_in_the_model(&workspace).expect_status(0);
    assert_eq!(workspace.cli.results_of(CLI_SHOWS_A_PAYOUT).len(), 1);
    assert!(workspace.model.results_of(CLI_SHOWS_A_PAYOUT).is_empty());
    assert_eq!(state_in_status(&workspace.cli, CLI_SHOWS_A_PAYOUT), "kept");
    assert_eq!(state_in_status(&workspace.model, CLI_SHOWS_A_PAYOUT), "kept");
}

// behavior-several-repositories: Without a marker read here and without an entry, it runs nothing, names each repository not read with the line to add, and ends with status 2
#[test]
fn without_the_entry_check_run_runs_nothing_and_prints_the_line_to_add() {
    let workspace = Workspace::new();
    let output = check_run_in_the_model(&workspace);
    output.expect_status(2);
    let line_to_add = format!("{CODE_REPOSITORY} = \"<the folder of a checkout of {CODE_REPOSITORY}>\"");
    assert!(output.text().contains(&line_to_add), "{}", output.text());
    assert!(workspace.model.adapter_starts().is_empty() && workspace.cli.adapter_starts().is_empty());
    assert!(workspace.model.results_of(CLI_SHOWS_A_PAYOUT).is_empty());
    assert!(workspace.cli.results_of(CLI_SHOWS_A_PAYOUT).is_empty());
}
