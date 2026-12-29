//! The behaviors of step 15 of docs/increments/alpha-14-structure.md on starting a graph builder,
//! on `azimuth structure units` and on a builder that fails. The builder is `test-graph-builder`,
//! which prints the document a test wrote. The behaviors on `azimuth structure facts` are in
//! `structure_facts.rs`.

use std::path::{Path, PathBuf};

use azimuth_tests::*;

const UNITS: [&str; 2] = ["structure", "units"];
const FACTS: [&str; 2] = ["structure", "facts"];

fn units_document() -> serde_json::Value {
    graph_document(json!({
        "units": [
            { "name": "Loans/Lend", "kind": "slice", "role": "operation",
              "files": [{ "file": "desk/Lend.txt", "first_line": 1, "last_line": 9 }] },
            { "name": "Money", "kind": "shared", "role": "shared",
              "files": [{ "file": "shared/Money.txt", "first_line": 2, "last_line": 7 }, { "file": "shared/MoneyText.txt", "first_line": 1, "last_line": 3 }] },
            { "name": "Loans/Returned", "kind": "handler", "role": "operation", "reached_with": ["Money"],
              "files": [{ "file": "handlers/Returned.txt", "first_line": 4, "last_line": 8 }] }
        ],
        "unclaimed": ["desk/notes/Retry.txt"]
    }))
}

fn printed(repo: &Repo, command: [&str; 2]) -> serde_json::Value {
    let output = repo.azimuth(&[command[0], command[1], "--json"]);
    output.expect_status(0);
    output.json()
}

/// The one start of the builder that `azimuth structure units` makes.
fn start_of(repo: &Repo) -> serde_json::Value {
    repo.azimuth(&UNITS).expect_status(0);
    let starts = repo.graph_builder_starts();
    assert_eq!(starts.len(), 1, "{starts:#?}");
    starts[0].clone()
}

fn arguments(start: &serde_json::Value) -> Vec<String> {
    start["args"].as_array().unwrap().iter().map(|arg| arg.as_str().unwrap().to_string()).collect()
}

fn values_of(start: &serde_json::Value, flag: &str) -> Vec<String> {
    let arguments = arguments(start);
    arguments.iter().zip(arguments.iter().skip(1)).filter(|(name, _)| *name == flag).map(|(_, value)| value.clone()).collect()
}

fn value_of(start: &serde_json::Value, flag: &str) -> String {
    let values = values_of(start, flag);
    assert_eq!(values.len(), 1, "{flag} of {start:#}");
    values[0].clone()
}

/// A path the builder was given, as a path from the root, whether it was passed absolute or not.
fn from_root(root: &Path, path: &str) -> PathBuf {
    let path = Path::new(path);
    let canonical = root.canonicalize().unwrap();
    let relative = path.strip_prefix(root).or_else(|_| path.strip_prefix(&canonical)).unwrap_or(path);
    relative.components().collect()
}

fn same_folder(left: &str, right: &Path) {
    assert_eq!(Path::new(left).canonicalize().unwrap(), right.canonicalize().unwrap());
}

/// Both commands end with status 2 on this builder, and standard error holds every word.
fn expect_builder_fault(repo: &Repo, words: &[&str]) -> Vec<String> {
    [UNITS, FACTS]
        .iter()
        .map(|command| {
            let output = repo.azimuth(command);
            output.expect_status(2);
            for word in words {
                assert!(output.stderr.contains(word), "no {word:?} in the message of {command:?}:\n{}", output.stderr);
            }
            output.stderr.clone()
        })
        .collect()
}

fn desk_with_command(arguments: &str) -> Repo {
    Repo::desk_with_profile(&format!("{}\n{GRAPH_KINDS}", graph_builder_table(arguments)), &[])
}

fn desk_with_program(command: &str) -> Repo {
    Repo::desk_with_profile(&format!("[builder]\ncommand = \"{command}\"\n\n{GRAPH_KINDS}"), &[])
}

// Starting the builder

// behavior-alpha-14-structure: `azimuth structure units` starts the program that `command` under `[builder]` names
#[test]
fn units_starts_the_program_of_the_builder_command() {
    let repo = Repo::desk_with_graph(&units_document());
    start_of(&repo);
}

// behavior-alpha-14-structure: The builder is started with the root of the repository as its working folder
#[test]
fn the_builder_works_at_the_root_of_the_repository() {
    let repo = Repo::desk_with_graph(&units_document());
    repo.azimuth_in(&repo.path("suites/desk-checks"), &UNITS, &[]).expect_status(0);
    let starts = repo.graph_builder_starts();
    assert_eq!(starts.len(), 1, "{starts:#?}");
    same_folder(starts[0]["cwd"].as_str().unwrap(), repo.root());
}

// behavior-alpha-14-structure: The command line of the builder reaches no shell, so a shell sign in it is passed to the program as text
#[test]
fn a_shell_sign_in_the_command_is_text() {
    let repo = Repo::desk_with_graph(&units_document());
    let graph = repo.beside("graph.json");
    let command = format!("--document {} $HOME ; | > redirected *", graph.display());
    repo.write(GRAPH_PROFILE, &format!("{}\n{GRAPH_KINDS}", graph_builder_table(&command)));
    let start = start_of(&repo);
    let passed = arguments(&start);
    assert_eq!(passed[2..7], ["$HOME", ";", "|", ">", "redirected"], "{passed:#?}");
    assert_eq!(passed[7], "*", "{passed:#?}");
    assert!(!repo.path("redirected").exists());
}

// behavior-alpha-14-structure: The command line of the builder is split on spaces into the program and its arguments
#[test]
fn the_builder_command_is_split_on_spaces() {
    let repo = Repo::desk_with_graph(&units_document());
    let graph = repo.beside("graph.json");
    let command = format!("--document {} first --second third", graph.display());
    repo.write(GRAPH_PROFILE, &format!("{}\n{GRAPH_KINDS}", graph_builder_table(&command)));
    let start = start_of(&repo);
    let passed = arguments(&start);
    assert_eq!(passed[..5], ["--document", graph.to_str().unwrap(), "first", "--second", "third"], "{passed:#?}");
}

// behavior-alpha-14-structure: The builder is started with `--root`, the root of the repository
#[test]
fn the_builder_is_given_the_root() {
    let repo = Repo::desk_with_graph(&units_document());
    same_folder(&value_of(&start_of(&repo), "--root"), repo.root());
}

// behavior-alpha-14-structure: The builder is started with `--profile`, the structure profile of the area
#[test]
fn the_builder_is_given_the_structure_profile() {
    let repo = Repo::desk_with_graph(&units_document());
    let start = start_of(&repo);
    assert_eq!(from_root(repo.root(), &value_of(&start, "--profile")), Path::new(GRAPH_PROFILE));
}

// behavior-alpha-14-structure: The builder gets one more `--profile` for each concern file, after the structure profile's, in the order of `include`
#[test]
fn the_builder_is_given_each_concern_file_in_the_order_of_include() {
    const VALIDATION: &str = "azimuth/structure/validation.toml";
    const SLICES: &str = "azimuth/structure/slices.toml";
    let repo = Repo::desk_with_graph(&units_document());
    let graph = repo.beside("graph.json");
    repo.write(VALIDATION, "");
    repo.write(SLICES, "");
    repo.write(
        GRAPH_PROFILE,
        &format!(
            "include = [\"{VALIDATION}\", \"{SLICES}\"]\n\n{}\n{GRAPH_KINDS}",
            graph_builder_table(&format!("--document {}", graph.display()))
        ),
    );
    let profiles: Vec<PathBuf> = values_of(&start_of(&repo), "--profile").iter().map(|path| from_root(repo.root(), path)).collect();
    assert_eq!(profiles, [GRAPH_PROFILE, VALIDATION, SLICES].map(PathBuf::from));
}

// behavior-alpha-14-structure: The builder is started with `--project-file`, the project file
#[test]
fn the_builder_is_given_the_project_file() {
    let repo = Repo::desk_with_graph(&units_document());
    let start = start_of(&repo);
    assert_eq!(from_root(repo.root(), &value_of(&start, "--project-file")), Path::new(PROJECT_FILE));
}

// behavior-alpha-14-structure: The builder is started with `--cache`, the folder `.azimuth/graph/<area>/` of the worktree
#[test]
fn the_builder_is_given_the_cache_folder_of_the_worktree() {
    let repo = Repo::desk_with_graph(&units_document());
    let start = start_of(&repo);
    assert_eq!(from_root(repo.root(), &value_of(&start, "--cache")), Path::new(".azimuth/graph/all"));

    let worktree = repo.worktree_beside("second-worktree", "second");
    repo.clear_log();
    worktree.azimuth(&UNITS).expect_status(0);
    let starts = worktree.graph_builder_starts();
    assert_eq!(starts.len(), 1, "{starts:#?}");
    let cache = value_of(&starts[0], "--cache");
    assert_eq!(from_root(worktree.root(), &cache), Path::new(".azimuth/graph/all"));
}

// behavior-alpha-14-structure: The builder is started with `--area <name>`, the name of the area
#[test]
fn the_builder_is_given_the_name_of_the_area() {
    let repo = Repo::two_areas_with_graphs(&graph_document(json!({})), &graph_document(json!({})));
    repo.azimuth(&UNITS).expect_status(0);
    let starts = repo.graph_builder_starts();
    assert_eq!(starts.len(), 2, "{starts:#?}");
    for area in ["api", "website"] {
        let profile = PathBuf::from(format!("azimuth/structure/{area}.toml"));
        let start = starts
            .iter()
            .find(|start| from_root(repo.root(), &value_of(start, "--profile")) == profile)
            .unwrap_or_else(|| panic!("no start for {area}: {starts:#?}"));
        assert_eq!(value_of(start, "--area"), area);
    }
}

// The document

// behavior-alpha-14-structure: A document whose format is not `graph-1` stops the command with status 2
#[test]
fn a_document_of_another_format_stops_the_command() {
    let repo = Repo::desk_with_graph(&units_document());
    repo.azimuth(&UNITS).expect_status(0);
    let mut other = units_document();
    other["format"] = json!("graph-2");
    repo.write_graph("graph.json", &other);
    expect_builder_fault(&repo, &[GRAPH_PROFILE]);
}

// behavior-alpha-14-structure: A key that the builder reports in `errors` of `graph-1` stops the command as a reading error, with status 2
#[test]
fn a_key_that_the_builder_refuses_is_a_reading_error() {
    let repo = Repo::desk_with_graph(&units_document());
    repo.azimuth(&UNITS).expect_status(0);
    let mut refused = units_document();
    refused["errors"] = json!([{ "file": GRAPH_PROFILE, "line": 2, "message": "the builder knows no key `colour`" }]);
    repo.write_graph("graph.json", &refused);
    expect_builder_fault(&repo, &[GRAPH_PROFILE, "the builder knows no key `colour`"]);

    let output = repo.azimuth(&["structure", "units", "--json"]);
    output.expect_status(2);
    let document = output.json();
    assert_eq!(document["format"], "error-1", "{document:#}");
    let errors = document["errors"].as_array().unwrap();
    assert!(
        errors.iter().any(|error| error["file"] == GRAPH_PROFILE
            && error["line"] == 2
            && error["message"].as_str().is_some_and(|message| message.contains("colour"))),
        "{document:#}"
    );
}

// Units

// behavior-alpha-14-structure: `azimuth structure units` prints the units that the builder reports
#[test]
fn units_prints_the_units_of_the_builder() {
    let repo = Repo::desk_with_graph(&units_document());
    let output = repo.azimuth(&UNITS);
    output.expect_status(0);
    for word in ["Loans/Lend", "slice", "desk/Lend.txt", "Money", "shared/MoneyText.txt", "Loans/Returned", "handler"] {
        assert!(output.stdout.contains(word), "no {word}:\n{}", output.stdout);
    }
}

// behavior-alpha-14-structure: With two areas that each have a structure profile, the core starts both builders, and `azimuth structure units` prints the units of both
#[test]
fn units_prints_the_units_of_both_areas() {
    let unit = |name: &str, file: &str| {
        graph_document(json!({ "units": [{ "name": name, "kind": "slice", "role": "operation",
            "files": [{ "file": file, "first_line": 1, "last_line": 2 }] }] }))
    };
    let repo = Repo::two_areas_with_graphs(&unit("Payouts/Approve", "api/Approve.txt"), &unit("app/payouts", "website/page.txt"));
    repo.azimuth(&["structure", "guide", "api", "website"]).expect_status(0);
    let output = repo.azimuth(&UNITS);
    output.expect_status(0);
    assert!(output.stdout.contains("Payouts/Approve") && output.stdout.contains("app/payouts"), "{}", output.stdout);

    let starts = repo.graph_builder_starts();
    assert_eq!(starts.len(), 2, "{starts:#?}");
    for area in ["api", "website"] {
        let profile = PathBuf::from(format!("azimuth/structure/{area}.toml"));
        let start = starts
            .iter()
            .find(|start| from_root(repo.root(), &value_of(start, "--profile")) == profile)
            .unwrap_or_else(|| panic!("no start for {area}: {starts:#?}"));
        assert_eq!(from_root(repo.root(), &value_of(start, "--cache")), PathBuf::from(format!(".azimuth/graph/{area}")));
    }
}

// behavior-alpha-14-structure: Units of one name in two areas are both printed
#[test]
fn units_of_one_name_in_two_areas_are_both_printed() {
    let unit = |file: &str| {
        graph_document(json!({ "units": [{ "name": "Payouts/Approve", "kind": "slice", "role": "operation",
            "files": [{ "file": file, "first_line": 1, "last_line": 2 }] }] }))
    };
    let repo = Repo::two_areas_with_graphs(&unit("api/Approve.txt"), &unit("website/Approve.txt"));
    let document = printed(&repo, UNITS);
    let units = document["units"].as_array().unwrap();
    let mut found: Vec<(&str, &str, &str)> = units
        .iter()
        .map(|unit| (unit["area"].as_str().unwrap(), unit["name"].as_str().unwrap(), unit["files"][0]["file"].as_str().unwrap()))
        .collect();
    found.sort_unstable();
    assert_eq!(
        found,
        [("api", "Payouts/Approve", "api/Approve.txt"), ("website", "Payouts/Approve", "website/Approve.txt")]
    );
}

// behavior-alpha-14-structure: `azimuth structure units --json` prints a `structure-units-1` document
#[test]
fn units_json_is_a_structure_units_document() {
    let repo = Repo::desk_with_graph(&units_document());
    let document = printed(&repo, UNITS);
    assert_eq!(document["format"], "structure-units-1", "{document:#}");
    assert_no_null(&document, "structure units");
}

// behavior-alpha-14-structure: Each entry of `units` in `structure-units-1` holds `area`, `name`, `kind`, `role` and `files`
#[test]
fn each_printed_unit_holds_its_fields() {
    let repo = Repo::desk_with_graph(&units_document());
    let document = printed(&repo, UNITS);
    let units = document["units"].as_array().unwrap();
    assert_eq!(units.len(), 3, "{document:#}");
    for reported in units_document()["units"].as_array().unwrap() {
        let mut expected = reported.clone();
        expected.as_object_mut().unwrap().remove("reached_with");
        expected["area"] = json!("all");
        assert!(units.contains(&expected), "no {expected:#} in {document:#}");
    }
}

// behavior-alpha-14-structure: `structure-units-1` lists under `unclaimed` each file that the builder names as claimed by no kind, with `area` and `file`
#[test]
fn printed_units_list_the_unclaimed_files() {
    let mut reported = units_document();
    reported["unclaimed"] = json!(["desk/notes/Retry.txt", "shared/Spare.txt"]);
    let repo = Repo::desk_with_graph(&reported);
    let document = printed(&repo, UNITS);
    let unclaimed = document["unclaimed"].as_array().unwrap();
    assert_eq!(unclaimed.len(), 2, "{document:#}");
    for file in ["desk/notes/Retry.txt", "shared/Spare.txt"] {
        assert!(unclaimed.contains(&json!({ "area": "all", "file": file })), "{document:#}");
    }
}

// behavior-alpha-14-structure: The lists of `structure-units-1` and `structure-facts-1` are present and empty when there is nothing to list
#[test]
fn lists_with_nothing_to_list_are_present_and_empty() {
    let repo = Repo::desk_with_graph(&graph_document(json!({})));
    let units = printed(&repo, UNITS);
    for list in ["units", "unclaimed"] {
        assert_eq!(units[list], json!([]), "{list}: {units:#}");
    }
    let facts = printed(&repo, FACTS);
    for list in ["references", "implementations", "needs", "offers", "unreadable"] {
        assert_eq!(facts[list], json!([]), "{list}: {facts:#}");
    }
    let rows = facts["facts"].as_object().unwrap_or_else(|| panic!("no `facts`: {facts:#}"));
    assert!(rows.values().all(|rows| rows == &json!([])), "{facts:#}");
}

// A builder that fails

// behavior-alpha-14-structure: A `structure` command ends with status 2 when the program of a builder is missing
#[test]
fn a_missing_builder_ends_the_command_with_status_2() {
    let repo = desk_with_program("azimuth-graph-nowhere");
    expect_builder_fault(&repo, &["azimuth-graph-nowhere"]);
}

// behavior-alpha-14-structure: A `structure` command ends with status 2 when a builder ends with a failure
#[test]
fn a_builder_that_fails_ends_the_command_with_status_2() {
    let repo = desk_with_command("--fail the-sdk-is-missing");
    expect_builder_fault(&repo, &["the-sdk-is-missing"]);

    let graph = repo.beside("graph.json");
    repo.write_graph("graph.json", &units_document());
    let after_a_document = format!("--document {} --fail it-broke-late", graph.display());
    repo.write(GRAPH_PROFILE, &format!("{}\n{GRAPH_KINDS}", graph_builder_table(&after_a_document)));
    expect_builder_fault(&repo, &["it-broke-late"]);
}

// behavior-alpha-14-structure: A `structure` command ends with status 2 when a builder prints no document
#[test]
fn a_builder_that_prints_no_document_ends_the_command_with_status_2() {
    let repo = desk_with_command("");
    expect_builder_fault(&repo, &[GRAPH_PROFILE]);

    let graph = repo.beside("graph.json");
    std::fs::write(&graph, "reading the code of the desk\n").unwrap();
    repo.write(GRAPH_PROFILE, &format!("{}\n{GRAPH_KINDS}", graph_builder_table(&format!("--document {}", graph.display()))));
    expect_builder_fault(&repo, &[GRAPH_PROFILE]);
}

// behavior-alpha-14-structure: The message of such a failure names the structure profile and the fault
#[test]
fn the_message_names_the_profile_and_the_fault() {
    let repo = desk_with_command("--fail the-solution-does-not-load");
    expect_builder_fault(&repo, &[GRAPH_PROFILE, "the-solution-does-not-load"]);

    repo.write(GRAPH_PROFILE, &format!("[builder]\ncommand = \"azimuth-graph-nowhere\"\n\n{GRAPH_KINDS}"));
    expect_builder_fault(&repo, &[GRAPH_PROFILE, "azimuth-graph-nowhere"]);

    repo.write(GRAPH_PROFILE, &format!("{}\n{GRAPH_KINDS}", graph_builder_table("")));
    expect_builder_fault(&repo, &[GRAPH_PROFILE, "document"]);
}

// behavior-alpha-14-structure: For a missing builder of the CLI's own the message says how to install it
#[test]
fn a_missing_builder_of_the_cli_comes_with_its_install_line() {
    let mut repo = desk_with_program("dotnet azimuth-graph-dotnet");
    repo.set_env("PATH", &repo.path_without("dotnet"));
    let version = cli_version();
    expect_builder_fault(&repo, &[GRAPH_PROFILE, "dotnet tool install", "Azimuth.Graph.DotNet", &version]);
}

// behavior-alpha-14-structure: For any other missing builder the message names only the missing program
#[test]
fn another_missing_builder_is_only_named() {
    let repo = desk_with_program("azimuth-graph-nowhere --colour blue");
    for message in expect_builder_fault(&repo, &[GRAPH_PROFILE, "azimuth-graph-nowhere"]) {
        assert!(!message.to_lowercase().contains("install"), "{message}");
        assert!(!message.contains("--colour"), "{message}");
    }
}
