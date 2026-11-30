//! Section "`azimuth init` starts a project" of docs/increments/several-repositories.md.

use azimuth_tests::*;

const REPOSITORY_NAME: &str = "library-desk";

/// The sample before Azimuth on a machine with no .NET and no npm, so that init finds no stack.
fn fresh(branch: &str) -> Repo {
    let mut repo = Repo::sample_before_init(branch);
    repo.remove("playwright");
    repo.remove("reading-room");
    let path = repo.path_without_programs(&["dotnet", "npx"]);
    repo.set_env("PATH", &path);
    repo
}

/// The same, with the Cargo package of the sample, whose adapter sits beside the CLI.
fn fresh_with_cargo() -> Repo {
    let mut repo = Repo::sample_before_init_with_cargo("main");
    for folder in ["dotnet", "playwright", "reading-room"] {
        if repo.path(folder).exists() {
            repo.remove(folder);
        }
    }
    let path = repo.path_without_programs(&["dotnet", "npx"]);
    repo.set_env("PATH", &path);
    repo
}

fn init(repo: &Repo) -> Output {
    let output = repo.azimuth(&["init"]);
    output.expect_status(0);
    output
}

fn project(repo: &Repo) -> toml::Table {
    parse_toml(&repo.read(PROJECT_FILE))
}

fn repository_toml(repo: &Repo) -> toml::Table {
    parse_toml(&repo.read(REPOSITORY_FILE))
}

/// A clone of a remote whose default branch is `trunk`, checked out on a feature branch, with the
/// remote's address set to `address`.
fn clone_at(address: &str) -> (Repo, std::path::PathBuf) {
    let origin = Repo::sample_before_init("trunk");
    let clone = origin.beside("clone");
    origin.git_in(
        origin.beside("").as_path(),
        &["clone", "--quiet", origin.root().to_str().unwrap(), clone.to_str().unwrap()],
    );
    origin.git_in(&clone, &["checkout", "--quiet", "-b", "feature/payouts"]);
    origin.git_in(&clone, &["remote", "set-url", "origin", address]);
    (origin, clone)
}

fn init_in(origin: &Repo, clone: &std::path::Path) {
    let closed = "http://127.0.0.1:9";
    let path = origin.path_without_programs(&["dotnet", "npx"]);
    let output = origin.azimuth_in(
        clone,
        &["init"],
        &[("PATH", &path), ("https_proxy", closed), ("HTTPS_PROXY", closed), ("ALL_PROXY", closed)],
    );
    output.expect_status(0);
}

fn read_in(clone: &std::path::Path, relative: &str) -> toml::Table {
    parse_toml(&std::fs::read_to_string(clone.join(relative)).unwrap())
}

// behavior-several-repositories: In a repository with neither `azimuth/repository.toml` nor a project file, `azimuth init` starts a project
#[test]
fn init_starts_a_project_in_a_repository_with_neither_file() {
    let repo = fresh("main");
    assert!(!repo.path(REPOSITORY_FILE).exists() && !repo.path(PROJECT_FILE).exists());
    init(&repo);
    assert!(repo.path(REPOSITORY_FILE).is_file());
    assert!(repo.path(PROJECT_FILE).is_file());
}

// behavior-several-repositories: Init writes `azimuth/repository.toml` with the repository's own name in both keys
#[test]
fn init_writes_the_own_name_in_both_keys() {
    let repo = fresh("main");
    init(&repo);
    let written = repository_toml(&repo);
    assert_eq!(written["model_repository"].as_str(), Some(REPOSITORY_NAME), "{written:?}");
    assert_eq!(written["name"].as_str(), Some(REPOSITORY_NAME), "{written:?}");
}

// behavior-several-repositories: The `repository.toml` init writes holds one `[[area]]` that mounts all of the repository
#[test]
fn init_mounts_all_of_the_repository_in_one_area() {
    let repo = fresh("main");
    init(&repo);
    let written = repository_toml(&repo);
    let areas = written["area"].as_array().expect("an [[area]] list");
    assert_eq!(areas.len(), 1, "{written:?}");
    assert_eq!(areas[0]["mounts"].as_array().unwrap(), &vec![toml::Value::String(".".into())]);
}

// behavior-several-repositories: The area in the project file holds its `name` and `repository` only
#[test]
fn the_area_in_the_project_file_holds_a_name_and_a_repository_only() {
    let repo = fresh("main");
    init(&repo);
    let project = project(&repo);
    let areas = project["area"].as_array().expect("an [[area]] list");
    assert_eq!(areas.len(), 1, "{project:?}");
    let keys: std::collections::BTreeSet<&str> = areas[0].as_table().unwrap().keys().map(String::as_str).collect();
    assert_eq!(keys, ["name", "repository"].into_iter().collect(), "{project:?}");
}

// behavior-several-repositories: Init writes the project file with this repository, one area for all of it, and its suites
#[test]
fn init_writes_this_repository_one_area_and_its_suites() {
    let repo = fresh_with_cargo();
    init(&repo);
    let project = project(&repo);
    let repositories = project["repository"].as_array().expect("a list of [[repository]]");
    assert_eq!(repositories.len(), 1, "{project:?}");
    assert_eq!(project["area"].as_array().unwrap().len(), 1, "{project:?}");
    let suites = project["suite"].as_array().expect("init lists the suite of the Cargo package");
    assert!(suites.iter().any(|suite| suite["path"].as_str() == Some("cargo")), "{project:?}");
}

// behavior-several-repositories: The one area init writes is named after its repository
#[test]
fn the_one_area_is_named_after_its_repository() {
    let repo = fresh("main");
    init(&repo);
    let project = project(&repo);
    assert_eq!(project["area"][0]["name"].as_str(), Some(REPOSITORY_NAME), "{project:?}");
    assert_eq!(repository_toml(&repo)["area"][0]["name"].as_str(), Some(REPOSITORY_NAME));
}

// behavior-several-repositories: The area init writes names its repository with `repository = "<name>"`
#[test]
fn the_area_names_its_repository() {
    let repo = fresh("main");
    init(&repo);
    let project = project(&repo);
    assert_eq!(project["area"][0]["repository"].as_str(), Some(REPOSITORY_NAME), "{project:?}");
}

// behavior-several-repositories: The name is the last part of the remote's address, without `.git`
#[test]
fn the_name_is_the_last_part_of_the_remotes_address() {
    for (address, name) in [
        ("https://example.invalid/payouts-org/payouts-cli.git", "payouts-cli"),
        ("git@example.invalid:payouts-org/payouts-deploy.git", "payouts-deploy"),
        ("https://example.invalid/payouts-org/payouts", "payouts"),
    ] {
        let (origin, clone) = clone_at(address);
        init_in(&origin, &clone);
        let written = read_in(&clone, REPOSITORY_FILE);
        assert_eq!(written["name"].as_str(), Some(name), "remote {address}: {written:?}");
    }
}

// behavior-several-repositories: With no remote the name is the name of the root folder
#[test]
fn with_no_remote_the_name_is_the_root_folder() {
    let repo = fresh("main");
    let root = repo.beside("payouts-tools");
    std::fs::rename(repo.root(), &root).unwrap();
    repo.azimuth_in(&root, &["init"], &[]).expect_status(0);
    let written = read_in(&root, REPOSITORY_FILE);
    assert_eq!(written["name"].as_str(), Some("payouts-tools"), "{written:?}");
}

// behavior-several-repositories: The name goes into `repository.toml`
#[test]
fn the_name_goes_into_repository_toml() {
    let (origin, clone) = clone_at("https://example.invalid/payouts-org/payouts-cli.git");
    init_in(&origin, &clone);
    let written = read_in(&clone, REPOSITORY_FILE);
    assert_eq!(written["name"].as_str(), Some("payouts-cli"), "{written:?}");
    assert_eq!(written["model_repository"].as_str(), Some("payouts-cli"), "{written:?}");
}

// behavior-several-repositories: The name goes into the project file
#[test]
fn the_name_goes_into_the_project_file() {
    let (origin, clone) = clone_at("https://example.invalid/payouts-org/payouts-cli.git");
    init_in(&origin, &clone);
    let written = read_in(&clone, PROJECT_FILE);
    assert_eq!(written["repository"][0]["name"].as_str(), Some("payouts-cli"), "{written:?}");
}

// behavior-several-repositories: The target branch init writes is the remote's default branch as the clone already knows it
#[test]
fn the_target_is_the_default_branch_the_clone_knows() {
    let (origin, clone) = clone_at("https://example.invalid/payouts-org/payouts-cli.git");
    init_in(&origin, &clone);
    let written = read_in(&clone, PROJECT_FILE);
    assert_eq!(written["repository"][0]["target"].as_str(), Some("trunk"), "{written:?}");
}

// behavior-several-repositories: With no remote the target is the current branch
#[test]
fn with_no_remote_the_target_is_the_current_branch() {
    let repo = fresh("main");
    repo.git(&["checkout", "--quiet", "-b", "feature/payouts"]);
    init(&repo);
    let written = project(&repo);
    assert_eq!(written["repository"][0]["target"].as_str(), Some("feature/payouts"), "{written:?}");
}

// behavior-several-repositories: On a detached head init ends with status 2
#[test]
fn init_on_a_detached_head_ends_with_status_two() {
    let repo = fresh("main");
    repo.git(&["checkout", "--quiet", "--detach"]);
    repo.azimuth(&["init"]).expect_status(2);
}

// behavior-several-repositories: In a repository that has `azimuth/repository.toml`, plain `azimuth init` refuses
#[test]
fn init_refuses_in_a_repository_that_has_repository_toml() {
    let repo = fresh("main");
    init(&repo);
    let output = repo.azimuth(&["init"]);
    assert_ne!(output.status, 0, "init did not refuse:\n{}", output.text());
    assert!(!output.text().trim().is_empty());
}

// behavior-several-repositories: A refused `azimuth init` changes no file
#[test]
fn a_refused_init_changes_no_file() {
    let repo = fresh("main");
    init(&repo);
    repo.append(REPOSITORY_FILE, "# a note of a person\n");
    repo.append(PROJECT_FILE, "# a note of a person\n");
    let before = repo.snapshot();
    repo.azimuth(&["init"]);
    assert_eq!(repo.snapshot(), before);
}

/// The old form of the project file of one repository: the single table and the mounts of each area.
fn old_form(mounts: &str) -> String {
    format!(
        "cli = \"{}\"\n\n[repository]\nname = \"{REPOSITORY_NAME}\"\ntarget = \"main\"\n\n{mounts}",
        cli_version()
    )
}

/// The sample with a project file in the old form and no `azimuth/repository.toml`.
fn from_before_several_repositories(project: &str) -> Repo {
    let mut repo = Repo::sample_with(|root| {
        std::fs::write(root.join(PROJECT_FILE), project).unwrap();
        std::fs::remove_file(root.join(REPOSITORY_FILE)).unwrap();
    });
    repo.remove("playwright");
    repo.remove("reading-room");
    repo.remove("cargo");
    let path = repo.path_without_programs(&["dotnet", "npx"]);
    repo.set_env("PATH", &path);
    repo.commit_all("a project of one repository from before");
    repo
}

const ONE_AREA: &str = "[[area]]\nname = \"all\"\nmounts = [\".\"]\n";

// behavior-several-repositories: In a repository with a project file and no `azimuth/repository.toml`, plain `azimuth init` writes `repository.toml` with the repository's own name in both keys
#[test]
fn init_writes_repository_toml_beside_an_existing_project_file() {
    let repo = from_before_several_repositories(&old_form(ONE_AREA));
    init(&repo);
    let written = repository_toml(&repo);
    assert_eq!(written["model_repository"].as_str(), Some(REPOSITORY_NAME), "{written:?}");
    assert_eq!(written["name"].as_str(), Some(REPOSITORY_NAME), "{written:?}");
}

// behavior-several-repositories: In that repository init leaves the project file as it is
#[test]
fn init_leaves_an_existing_project_file_as_it_is() {
    let repo = from_before_several_repositories(&old_form(ONE_AREA));
    let before = repo.read(PROJECT_FILE);
    init(&repo);
    assert_eq!(repo.read(PROJECT_FILE), before);
}

// behavior-several-repositories: Lint then refuses the single table `[repository]` of that project file and shows the new form
#[test]
fn lint_then_refuses_the_single_table_and_shows_the_new_form() {
    let repo = from_before_several_repositories(&old_form(ONE_AREA));
    init(&repo);
    let output = repo.azimuth(&["lint"]);
    output.expect_status(2);
    assert!(output.text().contains("[[repository]]"), "{}", output.text());
}

const TWO_AREAS: &str = "[[area]]\nname = \"desk\"\nmounts = [\"desk\"]\n\n[[area]]\nname = \"rest\"\nmounts = [\"azimuth\", \"suites\", \".gitignore\", \"README.md\", \"dotnet\"]\n";

fn mounts_of(written: &toml::Table, area: &str) -> Vec<String> {
    written["area"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["name"].as_str() == Some(area))
        .unwrap_or_else(|| panic!("no area {area}: {written:?}"))["mounts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|mount| mount.as_str().unwrap().to_string())
        .collect()
}

// behavior-several-repositories: Init copies the mounts that the project file holds for the areas of this repository into the new `repository.toml` as `[[area]]` entries
#[test]
fn init_copies_the_mounts_of_the_areas_of_this_repository() {
    let project = format!(
        "cli = \"{}\"\n\n[[repository]]\nname = \"{REPOSITORY_NAME}\"\ntarget = \"main\"\n\n[[area]]\nname = \"desk\"\nrepository = \"{REPOSITORY_NAME}\"\nmounts = [\"desk\"]\n\n[[area]]\nname = \"rest\"\nrepository = \"{REPOSITORY_NAME}\"\nmounts = [\"azimuth\", \"suites\"]\n",
        cli_version()
    );
    let repo = from_before_several_repositories(&project);
    init(&repo);
    let written = repository_toml(&repo);
    assert_eq!(mounts_of(&written, "desk"), vec!["desk"], "{written:?}");
    assert_eq!(mounts_of(&written, "rest"), vec!["azimuth", "suites"], "{written:?}");
}

// behavior-several-repositories: When the project file has the single table `[repository]`, init copies the mounts of every area into the new `repository.toml`
#[test]
fn init_copies_the_mounts_of_every_area_of_a_single_table_project() {
    let repo = from_before_several_repositories(&old_form(TWO_AREAS));
    init(&repo);
    let written = repository_toml(&repo);
    assert_eq!(mounts_of(&written, "desk"), vec!["desk"], "{written:?}");
    assert_eq!(
        mounts_of(&written, "rest"),
        vec!["azimuth", "suites", ".gitignore", "README.md", "dotnet"],
        "{written:?}"
    );
}

// behavior-several-repositories: Lint then refuses `mounts` in the project file and names `repository.toml`
#[test]
fn lint_then_refuses_mounts_in_the_project_file_and_names_repository_toml() {
    let project = format!(
        "cli = \"{}\"\n\n[[repository]]\nname = \"{REPOSITORY_NAME}\"\ntarget = \"main\"\n\n[[area]]\nname = \"all\"\nrepository = \"{REPOSITORY_NAME}\"\nmounts = [\".\"]\n",
        cli_version()
    );
    let repo = from_before_several_repositories(&project);
    init(&repo);
    let output = repo.azimuth(&["lint"]);
    output.expect_status(2);
    assert!(output.text().contains("repository.toml"), "{}", output.text());
}

// behavior-several-repositories: A command other than `azimuth init` and `--version` in a repository with neither file ends with status 2
#[test]
fn a_command_in_a_repository_with_neither_file_ends_with_status_two() {
    let repo = fresh("main");
    repo.azimuth(&["status"]).expect_status(2);
}

// behavior-several-repositories: That command names `azimuth init` to start a project
#[test]
fn that_command_names_init_to_start_a_project() {
    let repo = fresh("main");
    let output = repo.azimuth(&["status"]);
    assert!(output.text().lines().any(|line| line.contains("azimuth init") && !line.contains("--model")), "{}", output.text());
}

// behavior-several-repositories: That command names `azimuth init --model <folder>` to join one
#[test]
fn that_command_names_init_model_to_join_one() {
    let repo = fresh("main");
    let output = repo.azimuth(&["status"]);
    assert!(output.text().contains("azimuth init --model <folder>"), "{}", output.text());
}

// behavior-several-repositories: `--version` works in a repository with neither file
#[test]
fn version_works_in_a_repository_with_neither_file() {
    let repo = fresh("main");
    let output = repo.azimuth(&["--version"]);
    output.expect_status(0);
    assert_eq!(output.stdout.trim(), cli_version());
}
