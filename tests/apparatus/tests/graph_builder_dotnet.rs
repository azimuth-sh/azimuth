//! Steps 21 to 23 of docs/increments/graph-builder-dotnet.md: the .NET graph builder, its cold pass,
//! its disk cache, and the needs and landing addresses it reads. These
//! tests start the real builder of `builders/dotnet/` against the payouts sample of
//! `tests/fixtures/graph-dotnet/`, so they need the .NET SDK and run only with
//! `cargo test --features dotnet`.
//!
//! The tests pack the builder once into a local folder feed and pin it in each test's own copy of
//! the sample with a tool manifest, as a team pins it. Until `builders/dotnet/` holds the builder,
//! every test here fails at the pack. A test that only reads the facts of the unchanged sample
//! shares one run of its command with the others, and every other test works on a copy of its own.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

use azimuth_tests::*;
use serde_json::Value;

const COMMAND: &str = "azimuth-graph-dotnet";
/// The package id as `dotnet tool` writes it into a tool manifest.
const MANIFEST_ID: &str = "azimuth.graph.dotnet";
const BUILDER: &str = "builders/dotnet/Azimuth.Graph.DotNet.csproj";

const API_PROFILE: &str = "azimuth/structure/api.toml";
const API_TEST_KINDS: &str = "azimuth/structure/api-tests.toml";

const UNITS: [&str; 3] = ["structure", "units", "--json"];
const FACTS: [&str; 3] = ["structure", "facts", "--json"];
const LINT: [&str; 3] = ["structure", "lint", "--json"];

// The builder and the sample

struct Feed {
    folder: PathBuf,
    version: String,
    /// The package folder and the .NET home that the copies of this test binary share.
    shared: PathBuf,
}

fn dotnet(dir: &Path, args: &[&str], env: &[(&str, String)]) -> Output {
    let mut command = Command::new("dotnet");
    command
        .args(args)
        .current_dir(dir)
        .envs(env.iter().map(|(name, value)| (name, value)));
    run_with_time_limit(command, Duration::from_secs(600), None)
}

/// The package folder is new for each run, so no builder of an earlier pack stands in. The
/// packages of the sample come from the machine's own folder where it has them.
fn dotnet_folders(shared: &Path) -> Vec<(&'static str, String)> {
    let mut folders = vec![
        (
            "NUGET_PACKAGES",
            shared.join("packages").display().to_string(),
        ),
        ("DOTNET_CLI_HOME", shared.join("home").display().to_string()),
        ("DOTNET_NOLOGO", "1".to_string()),
        ("DOTNET_CLI_TELEMETRY_OPTOUT", "1".to_string()),
    ];
    if let Some(home) = std::env::var_os("HOME") {
        let machine = Path::new(&home).join(".nuget/packages");
        if machine.is_dir() {
            folders.push(("NUGET_FALLBACK_PACKAGES", machine.display().to_string()));
        }
    }
    if let Ok(root) = std::env::var("DOTNET_ROOT") {
        folders.push(("DOTNET_ROOT", root));
    }
    folders
}

fn feed() -> &'static Feed {
    static FEED: OnceLock<Feed> = OnceLock::new();
    FEED.get_or_init(|| {
        let version = format!("0.0.0-test.h{}", &pack_source_digest(BUILDER)[..16]);
        let folder = packed_project(BUILDER, &version, PackPackages::Machine);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let shared = binaries_dir().join(format!("azimuth-graph-dotnet-feed-{stamp}/shared"));
        let feed = Feed {
            folder,
            version,
            shared,
        };
        // One restore before the tests, so their parallel restores only read the shared folder.
        let first = copy_of_sample();
        pin_and_restore(&first, &feed);
        feed
    })
}

/// The payouts sample as a repository of its own with one commit.
fn copy_of_sample() -> Repo {
    let repo = Repo::in_new_folder("payouts", "main");
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/graph-dotnet"),
        repo.root(),
    );
    repo.replace(
        PROJECT_FILE,
        "cli = \"0.0.0\"",
        &format!("cli = \"{}\"", cli_version()),
    );
    repo.commit_all("the payouts sample");
    repo
}

fn tool_feed_config(repo: &Repo, folder: &Path) -> PathBuf {
    let config = repo.beside("tool-feed.config");
    std::fs::write(
        &config,
        format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<configuration>\n  <packageSources>\n    <clear />\n    <add key=\"local\" value=\"{}\" />\n  </packageSources>\n</configuration>\n",
            folder.display()
        ),
    )
    .unwrap();
    config
}

fn pin_and_restore(repo: &Repo, feed: &Feed) {
    let manifest = json!({
        "version": 1,
        "isRoot": true,
        "tools": { MANIFEST_ID: { "version": feed.version, "commands": [COMMAND], "rollForward": false } }
    });
    repo.write(".config/dotnet-tools.json", &format!("{manifest:#}\n"));
    let config = tool_feed_config(repo, &feed.folder);
    let env = dotnet_folders(&feed.shared);
    dotnet(
        repo.root(),
        &["tool", "restore", "--configfile", config.to_str().unwrap()],
        &env,
    )
    .expect_status(0);
    dotnet(
        repo.root(),
        &["restore", "Payouts.sln", "-maxcpucount:4"],
        &env,
    )
    .expect_status(0);
}

/// The sample with the builder pinned and the solution restored.
fn sample() -> Repo {
    let feed = feed();
    let mut repo = copy_of_sample();
    pin_and_restore(&repo, feed);
    for (name, value) in dotnet_folders(&feed.shared) {
        repo.set_env(name, &value);
    }
    repo
}

/// The sample where only the area `api` has a structure profile, for a test of `api` alone.
fn sample_of_api() -> Repo {
    let repo = sample();
    for area in ["domain", "worker"] {
        repo.replace(
            REPOSITORY_FILE,
            &format!("profile = \"azimuth/structure/{area}.toml\"\n"),
            "",
        );
    }
    repo
}

/// The sample of `api` whose structure profile has this one kind, of the name `probe`.
fn sample_with_one_kind(match_of_kind: &str, unit_name: &str) -> Repo {
    let repo = sample_of_api();
    repo.write(
        API_PROFILE,
        &format!(
            "[builder]\ncommand = \"dotnet {COMMAND}\"\nsolution = \"Payouts.sln\"\n\n[[kind]]\nname = \"probe\"\nrole = \"shared\"\nmatch = {match_of_kind}\nunit_name = \"{unit_name}\"\n"
        ),
    );
    repo
}

/// The names of the units of the one kind `probe`.
fn probed(match_of_kind: &str, unit_name: &str) -> BTreeSet<String> {
    let repo = sample_with_one_kind(match_of_kind, unit_name);
    let document = document(&repo, &UNITS);
    entries(&document, "units")
        .iter()
        .map(|unit| text(unit, "name").to_string())
        .collect()
}

/// Starts the builder of one area as the core does, and returns what it printed.
fn start_builder(repo: &Repo, area: &str, profiles: &[&str]) -> Output {
    let root = repo.root().display().to_string();
    let cache = format!(".azimuth/graph/{area}/");
    let mut args = vec![COMMAND, "--root", &root];
    for profile in profiles {
        args.extend(["--profile", profile]);
    }
    args.extend([
        "--area",
        area,
        "--project-file",
        PROJECT_FILE,
        "--cache",
        &cache,
    ]);
    dotnet(repo.root(), &args, &dotnet_folders(&feed().shared))
}

fn graph_of(repo: &Repo, area: &str, profiles: &[&str]) -> Value {
    let output = start_builder(repo, area, profiles);
    output.expect_status(0);
    output.json()
}

// What the commands print

fn document(repo: &Repo, args: &[&str]) -> Value {
    let output = repo.azimuth(args);
    output.expect_status(0);
    output.json()
}

/// The units of the unchanged sample.
fn units() -> &'static Value {
    static DOCUMENT: OnceLock<Value> = OnceLock::new();
    DOCUMENT.get_or_init(|| document(&sample(), &UNITS))
}

/// The facts of the unchanged sample.
fn facts() -> &'static Value {
    static DOCUMENT: OnceLock<Value> = OnceLock::new();
    DOCUMENT.get_or_init(|| document(&sample(), &FACTS))
}

/// The findings of structure lint over the unchanged sample, which may stop the merge.
fn findings() -> &'static Vec<Value> {
    static FINDINGS: OnceLock<Vec<Value>> = OnceLock::new();
    FINDINGS.get_or_init(|| {
        let output = sample().azimuth(&LINT);
        assert!(
            output.status == 0 || output.status == 1,
            "structure lint did not judge:\n{}",
            output.text()
        );
        let document = output.json();
        assert_eq!(document["format"], "structure-lint-1", "{document:#}");
        entries(&document, "findings").to_vec()
    })
}

fn line_in_sample(file: &str, needle: &str) -> u64 {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/graph-dotnet")
        .join(file);
    let text = std::fs::read_to_string(&path).unwrap();
    let at = text.lines().position(|line| line.contains(needle));
    at.unwrap_or_else(|| panic!("{file} has no line with {needle:?}")) as u64 + 1
}

fn entries<'a>(document: &'a Value, list: &str) -> &'a [Value] {
    document[list]
        .as_array()
        .unwrap_or_else(|| panic!("`{list}` is no list: {document:#}"))
}

fn of_area<'a>(document: &'a Value, list: &str, area: &str) -> Vec<&'a Value> {
    entries(document, list)
        .iter()
        .filter(|entry| entry["area"] == area)
        .collect()
}

fn text<'a>(entry: &'a Value, field: &str) -> &'a str {
    entry[field]
        .as_str()
        .unwrap_or_else(|| panic!("no text `{field}`: {entry:#}"))
}

fn unit<'a>(document: &'a Value, area: &str, name: &str) -> &'a Value {
    let found: Vec<&Value> = of_area(document, "units", area)
        .into_iter()
        .filter(|unit| unit["name"] == name)
        .collect();
    assert_eq!(
        found.len(),
        1,
        "{} units `{name}` in `{area}`: {document:#}",
        found.len()
    );
    found[0]
}

fn files_of(unit: &Value) -> Vec<&str> {
    entries(unit, "files")
        .iter()
        .map(|file| text(file, "file"))
        .collect()
}

/// The references of one area from a unit to a unit.
fn references<'a>(document: &'a Value, area: &str, from: &str, to: &str) -> Vec<&'a Value> {
    of_area(document, "references", area)
        .into_iter()
        .filter(|reference| reference["from"] == from && reference["to"] == to)
        .collect()
}

/// The references of one area from a unit into a file of another area or of none.
fn references_into<'a>(document: &'a Value, area: &str, from: &str, file: &str) -> Vec<&'a Value> {
    of_area(document, "references", area)
        .into_iter()
        .filter(|reference| reference["from"] == from && reference["to_file"] == file)
        .collect()
}

fn expect_member(references: &[&Value], member: &str) {
    assert!(
        references
            .iter()
            .any(|reference| reference["member"] == member),
        "no reference with `{member}`: {references:#?}"
    );
}

fn implementations<'a>(document: &'a Value, area: &str, unit: &str) -> Vec<&'a Value> {
    of_area(document, "implementations", area)
        .into_iter()
        .filter(|implementation| implementation["unit"] == unit)
        .collect()
}

fn implementation<'a>(document: &'a Value, area: &str, unit: &str) -> &'a Value {
    let found = implementations(document, area, unit);
    assert_eq!(found.len(), 1, "implementations of `{unit}`: {document:#}");
    found[0]
}

fn members(implementation: &Value) -> BTreeSet<&str> {
    entries(implementation, "members")
        .iter()
        .map(|member| member.as_str().unwrap())
        .collect()
}

/// The offers of one unit of `api`, as addresses with the component.
fn offers_of(document: &Value, unit: &str) -> BTreeSet<String> {
    of_area(document, "offers", "api")
        .into_iter()
        .filter(|offer| offer["unit"] == unit)
        .map(|offer| text(offer, "address").to_string())
        .collect()
}

fn addresses(offered: &[&str]) -> BTreeSet<String> {
    offered
        .iter()
        .map(|address| format!("api: {address}"))
        .collect()
}

/// The rows of a fact that the builder of an area reported.
fn rows<'a>(document: &'a Value, area: &str, fact: &str) -> Vec<&'a Value> {
    document["facts"][fact]
        .as_array()
        .unwrap_or_else(|| panic!("no fact `{fact}`: {document:#}"))
        .iter()
        .filter(|row| row["area"] == area)
        .collect()
}

/// A column as text, so that `true` reads the same whether it is written as a text or not.
fn column(row: &Value, name: &str) -> Option<String> {
    match &row["columns"][name] {
        Value::Null => None,
        Value::String(text) => Some(text.clone()),
        other => Some(other.to_string()),
    }
}

fn columns(rows: &[&Value], name: &str) -> Vec<String> {
    let mut values: Vec<String> = rows.iter().filter_map(|row| column(row, name)).collect();
    values.sort();
    values
}

/// The one row of a fact of `api` whose column holds the value.
fn row_with<'a>(document: &'a Value, fact: &str, name: &str, value: &str) -> &'a Value {
    let found: Vec<&Value> = rows(document, "api", fact)
        .into_iter()
        .filter(|row| column(row, name).as_deref() == Some(value))
        .collect();
    assert_eq!(
        found.len(),
        1,
        "rows of `{fact}` with {name} = {value}: {document:#}"
    );
    found[0]
}

/// The entry of `tests` whose lines hold the line with the text.
fn test_entry<'a>(document: &'a Value, file: &str, needle: &str) -> &'a Value {
    let line = line_in_sample(file, needle);
    let found: Vec<&Value> = of_area(document, "tests", "api")
        .into_iter()
        .filter(|test| {
            test["file"] == file
                && test["first_line"].as_u64() <= Some(line)
                && test["last_line"].as_u64() >= Some(line)
        })
        .collect();
    assert_eq!(
        found.len(),
        1,
        "entries of `tests` that hold {file}:{line}: {document:#}"
    );
    found[0]
}

fn test_references(test: &Value) -> BTreeSet<(String, String)> {
    entries(test, "references")
        .iter()
        .map(|reference| {
            let to = reference["to"]
                .as_str()
                .or(reference["to_file"].as_str())
                .unwrap_or_default();
            (
                to.to_string(),
                reference["member"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect()
}

fn pair(to: &str, member: &str) -> (String, String) {
    (to.to_string(), member.to_string())
}

/// A command that ends with status 2 and names each of the words.
fn expect_refusal(repo: &Repo, words: &[&str]) {
    let output = repo.azimuth(&UNITS);
    output.expect_status(2);
    for word in words {
        assert!(
            output.text().contains(word),
            "no {word:?}:\n{}",
            output.text()
        );
    }
}

const APPROVE_TESTS: &str = "tests/Api.Tests/ApprovePayoutTests.cs";

// Units and kinds

// behavior-graph-builder-dotnet: `azimuth structure units` over the .NET sample starts `dotnet azimuth-graph-dotnet` and lists the unit `slice Payouts/ApprovePayout` with the role operation
#[test]
fn units_lists_the_slice_of_the_sample() {
    let slice = unit(units(), "api", "Payouts/ApprovePayout");
    assert_eq!(
        (text(slice, "kind"), text(slice, "role")),
        ("slice", "operation"),
        "{slice:#}"
    );
}

// behavior-graph-builder-dotnet: The .NET builder puts a file that two kinds match into the unit of the kind that is declared first
#[test]
fn the_kind_that_is_declared_first_takes_the_file() {
    let setup = unit(units(), "api", "Payouts/PayoutsSetup");
    assert_eq!(text(setup, "kind"), "setup", "{setup:#}");
}

// behavior-graph-builder-dotnet: The .NET builder matches a kind by code, such as every class that implements `IPayoutRule`
#[test]
fn a_kind_matches_by_code() {
    let found = probed("{ implements = \"Payouts.Domain.IPayoutRule\" }", "{type}");
    assert_eq!(found, set_of(&["MaxAmountRule", "MinAmountRule"]));
}

// behavior-graph-builder-dotnet: A file is a unit of a kind for the .NET builder only when it meets every key of the kind's `match`
#[test]
fn a_kind_takes_a_file_only_when_every_key_holds() {
    let found = probed(
        "{ implements = \"Payouts.Domain.IPayoutRule\", path = \"Payouts/{Name}.cs\" }",
        "{type}",
    );
    assert_eq!(found, set_of(&["MaxAmountRule"]));
}

// behavior-graph-builder-dotnet: The .NET builder matches `path` against the path from the root of the repository
#[test]
fn a_path_pattern_starts_at_the_root() {
    let repo = sample_with_one_kind("{ path = \"{Name}.cs\" }", "{type}");
    let document = document(&repo, &UNITS);
    let files: Vec<&str> = entries(&document, "units")
        .iter()
        .flat_map(files_of)
        .collect();
    assert_eq!(files, ["Program.cs"], "{document:#}");
}

// behavior-graph-builder-dotnet: The .NET builder fills `unit_name` from the parts that `path` captures, and from `{file}`, `{type}` and `{T}`
#[test]
fn a_unit_name_holds_the_captured_parts() {
    let found = probed(
        "{ path = \"{Folder}/{Name}Policy.cs\" }",
        "{Name} of {Folder}",
    );
    assert_eq!(found, set_of(&["Approval of Payouts"]));
}

// behavior-graph-builder-dotnet: The .NET builder fills `unit_name` from the parts that `path` captures, and from `{file}`, `{type}` and `{T}`
#[test]
fn a_unit_name_holds_the_file() {
    let found = probed("{ path = \"Domain/{Name}.cs\" }", "{file}");
    assert_eq!(
        found,
        set_of(&["Domain/Payout.cs", "Domain/PayoutLimit.cs"])
    );
}

// behavior-graph-builder-dotnet: The .NET builder fills `unit_name` from the parts that `path` captures, and from `{file}`, `{type}` and `{T}`
#[test]
fn a_unit_name_holds_the_type() {
    let found = probed("{ path = \"Domain/{Name}.cs\" }", "stored/{type}");
    assert_eq!(found, set_of(&["stored/Payout", "stored/PayoutLimit"]));
}

// behavior-graph-builder-dotnet: The .NET builder fills `unit_name` from the parts that `path` captures, and from `{file}`, `{type}` and `{T}`
#[test]
fn a_unit_name_holds_the_type_argument() {
    let found = probed(
        "{ implements = \"Microsoft.EntityFrameworkCore.IEntityTypeConfiguration<>\" }",
        "configuration-of/{T}",
    );
    assert_eq!(found, set_of(&["configuration-of/Payout"]));
}

// behavior-graph-builder-dotnet: With `implements` the .NET builder matches the types that implement one of the named interfaces
#[test]
fn implements_matches_the_types_that_implement_an_interface() {
    let found = probed(
        "{ implements = [\"Payouts.Api.Common.IEndpoint\", \"Payouts.Api.Common.IExportFormat\"] }",
        "{type}",
    );
    assert_eq!(found, set_of(&["ExportPayouts", "CsvExportFormat"]));
}

// behavior-graph-builder-dotnet: With `nested_implements` it matches the types that hold a nested type that implements one of them
#[test]
fn nested_implements_matches_the_holders_of_an_implementing_type() {
    let found = probed(
        "{ nested_implements = \"Payouts.Api.Common.IEndpoint\" }",
        "{type}",
    );
    assert_eq!(
        found,
        set_of(&[
            "ApprovePayout",
            "ListPayouts",
            "ManageLimits",
            "ServeReports"
        ])
    );
}

// behavior-graph-builder-dotnet: With `derives_from` it matches the types that derive from one of the named classes
#[test]
fn derives_from_matches_the_derived_types() {
    let found = probed(
        "{ derives_from = \"Microsoft.AspNetCore.Mvc.ControllerBase\" }",
        "{type}",
    );
    assert_eq!(found, set_of(&["ReportsController"]));
}

// behavior-graph-builder-dotnet: With `method_attribute` it matches the types with a method that carries one of the named attributes
#[test]
fn method_attribute_matches_the_types_with_such_a_method() {
    let found = probed("{ method_attribute = \"Xunit.FactAttribute\" }", "{type}");
    assert_eq!(found, set_of(&["ApprovePayoutTests", "ListPayoutsTests"]));
}

// behavior-graph-builder-dotnet: With `dbset_of` it matches the types that a `DbSet` of one of the named contexts holds
#[test]
fn dbset_of_matches_the_entities_of_a_context() {
    let found = probed(
        "{ dbset_of = [\"Payouts.Api.Database.PayoutsDbContext\"] }",
        "{type}",
    );
    assert_eq!(found, set_of(&["Payout", "PayoutLimit"]));
}

// behavior-graph-builder-dotnet: With `any_type` it matches every type
#[test]
fn any_type_matches_every_type() {
    let found = probed("{ any_type = true }", "{type}");
    for name in [
        "ApprovePayout",
        "Payout",
        "ReportsController",
        "Messages",
        "IEndpoint",
        "ApprovePayoutTests",
    ] {
        assert!(found.contains(name), "no {name}: {found:?}");
    }
}

// behavior-graph-builder-dotnet: With `run_by_start_up` it matches the types that start-up runs
#[test]
fn run_by_start_up_matches_the_types_that_start_up_runs() {
    let found = probed("{ run_by_start_up = true }", "{type}");
    assert!(
        found.contains("ReminderService") && found.contains("RequestLogging"),
        "{found:?}"
    );
    assert!(
        !found.contains("Payout") && !found.contains("LooseFormat"),
        "{found:?}"
    );
}

// behavior-graph-builder-dotnet: With `bound_as_options` it matches the types that are bound to configuration as options
#[test]
fn bound_as_options_matches_the_options_types() {
    let found = probed("{ bound_as_options = true }", "{type}");
    assert_eq!(found, set_of(&["PayoutOptions"]));
}

// behavior-graph-builder-dotnet: With `under_suite_path` it matches the files under the path of a suite of the project file
#[test]
fn under_suite_path_matches_the_files_of_a_suite() {
    let found = probed("{ under_suite_path = true }", "{type}");
    assert_eq!(
        found,
        set_of(&["ApprovePayoutTests", "ListPayoutsTests", "PayoutsBuilder"])
    );
}

// behavior-graph-builder-dotnet: A partial class in two files is one unit of the .NET builder with two entries in `files`
#[test]
fn a_partial_class_is_one_unit_of_two_files() {
    let mut files = files_of(unit(units(), "api", "common/Ledger"));
    files.sort();
    assert_eq!(files, ["Common/Ledger.cs", "Common/LedgerTotals.cs"]);
}

// behavior-graph-builder-dotnet: Two classes of one file that two units claim are two units, each with its own `first_line` and `last_line`
#[test]
fn two_classes_of_one_file_are_two_units_with_their_own_lines() {
    for class in ["Cents", "Rate"] {
        let unit = unit(units(), "api", &format!("common/{class}"));
        let file = &entries(unit, "files")[0];
        assert_eq!(
            file["first_line"],
            line_in_sample("Common/Amounts.cs", &format!("class {class}")),
            "{unit:#}"
        );
        assert_eq!(
            file["last_line"],
            line_in_sample("Common/Amounts.cs", &format!("the last line of {class}")),
            "{unit:#}"
        );
    }
}

// behavior-graph-builder-dotnet: The endpoint, the request and the handler nested in one operation are parts of one unit and no units of their own
#[test]
fn the_nested_types_of_an_operation_are_no_units() {
    let document = units();
    assert_eq!(
        files_of(unit(document, "api", "Payouts/ApprovePayout")),
        ["Payouts/ApprovePayout.cs"]
    );
    for unit in of_area(document, "units", "api") {
        let name = text(unit, "name");
        assert!(
            name == "Payouts/ApprovePayout" || !name.starts_with("Payouts/ApprovePayout"),
            "{unit:#}"
        );
        let last = name.rsplit(['/', '.', '+']).next().unwrap_or(name);
        assert!(
            !["Endpoint", "Request", "Handler"].contains(&last),
            "{unit:#}"
        );
    }
}

// behavior-graph-builder-dotnet: The .NET builder reads the profile and its concern files as one profile, so a concern file's kind claims code
#[test]
fn a_kind_of_a_concern_file_claims_code() {
    let tests = unit(units(), "api", "ApprovePayoutTests");
    assert_eq!(text(tests, "kind"), "slice-test", "{tests:#}");
}

// behavior-graph-builder-dotnet: The .NET builder names under `unclaimed` a `.cs` file of its area that no kind claims
#[test]
fn a_file_that_no_kind_claims_is_unclaimed() {
    let unclaimed: Vec<&str> = of_area(units(), "unclaimed", "api")
        .iter()
        .map(|entry| text(entry, "file"))
        .collect();
    assert_eq!(unclaimed, ["Payouts/Internal/Retry.cs"]);
}

// behavior-graph-builder-dotnet: A `README.md` beside the code is not among the unclaimed files of the .NET builder
#[test]
fn a_readme_is_not_unclaimed() {
    let unclaimed = of_area(units(), "unclaimed", "api");
    assert!(!unclaimed.is_empty(), "{:#}", units());
    assert!(
        !unclaimed
            .iter()
            .any(|entry| text(entry, "file").ends_with(".md")),
        "{unclaimed:#?}"
    );
}

// References

// behavior-graph-builder-dotnet: `azimuth structure facts` shows a reference from the slice to the approval policy with the member that the slice calls
#[test]
fn the_slice_references_the_policy_with_its_member() {
    expect_member(
        &references(
            facts(),
            "api",
            "Payouts/ApprovePayout",
            "Payouts/ApprovalPolicy",
        ),
        "Allows",
    );
}

// behavior-graph-builder-dotnet: A reference of the .NET builder that names a type only, such as a base type or a parameter type, has no `member`
#[test]
fn a_reference_to_a_type_alone_has_no_member() {
    let found = references(
        facts(),
        "api",
        "Payouts/ApprovePayout",
        "entity/PayoutLimit",
    );
    assert!(!found.is_empty(), "{:#}", facts());
    assert!(
        found
            .iter()
            .all(|reference| reference.get("member").is_none()),
        "{found:#?}"
    );
}

// behavior-graph-builder-dotnet: The .NET builder reports no reference to a type of a framework or a package
#[test]
fn no_reference_leads_to_a_framework_or_a_package() {
    let document = facts();
    let names: BTreeSet<&str> = of_area(units(), "units", "api")
        .iter()
        .map(|unit| text(unit, "name"))
        .collect();
    let found = of_area(document, "references", "api");
    assert!(!found.is_empty(), "{document:#}");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/graph-dotnet");
    for reference in found {
        match reference["to"].as_str() {
            Some(to) => assert!(names.contains(to), "no unit: {reference:#}"),
            None => assert!(
                root.join(text(reference, "to_file")).is_file(),
                "no file of the repository: {reference:#}"
            ),
        }
        let member = reference["member"].as_str().unwrap_or_default();
        assert!(
            ![
                "MapPost",
                "MapGroup",
                "WriteLine",
                "AddDbContext",
                "AddScoped",
                "Find"
            ]
            .contains(&member),
            "{reference:#}"
        );
    }
}

// behavior-graph-builder-dotnet: The references from a test class of the sample name the units and members that its tests call
#[test]
fn a_test_class_references_what_its_tests_call() {
    let document = facts();
    expect_member(
        &references(
            document,
            "api",
            "ApprovePayoutTests",
            "Payouts/ApprovePayout",
        ),
        "Approve",
    );
    expect_member(
        &references(
            document,
            "api",
            "ApprovePayoutTests",
            "Payouts/ApprovalPolicy",
        ),
        "Refuses",
    );
}

// behavior-graph-builder-dotnet: The top-level statements of `Program.cs` are in the start-up unit, and their references are reported from it
#[test]
fn start_up_references_what_the_top_level_statements_call() {
    let document = facts();
    let found = references(document, "api", "start-up", "Payouts/PayoutsSetup");
    expect_member(&found, "AddPayouts");
    assert_eq!(found[0]["file"], "Program.cs", "{found:#?}");
    assert_eq!(files_of(unit(units(), "api", "start-up")), ["Program.cs"]);
}

// Implementations

// behavior-graph-builder-dotnet: `azimuth structure facts` lists an implementation for a slice that implements `IEndpoint`, with its members
#[test]
fn a_slice_implements_the_endpoint_interface() {
    let found = implementation(facts(), "api", "Payouts/ApprovePayout");
    assert_eq!(found["interface"], "common/IEndpoint", "{found:#}");
    assert_eq!(
        found["interface_type"], "Payouts.Api.Common.IEndpoint",
        "{found:#}"
    );
    assert_eq!(members(found), BTreeSet::from(["Map"]), "{found:#}");
}

// behavior-graph-builder-dotnet: The members of an implementation are those of the interface that the class implements or overrides
#[test]
fn the_members_are_those_that_the_class_overrides() {
    let found = implementation(facts(), "api", "entity/Payout");
    assert_eq!(members(found), BTreeSet::from(["Describe"]), "{found:#}");
}

// behavior-graph-builder-dotnet: A member of the interface whose own code calls an implemented member is also among them
#[test]
fn a_member_that_calls_an_implemented_one_is_listed() {
    let found = implementation(facts(), "api", "common/CsvExportFormat");
    assert_eq!(
        members(found),
        BTreeSet::from(["Write", "WriteAll"]),
        "{found:#}"
    );
}

// behavior-graph-builder-dotnet: The .NET builder reports a class that derives from a base class as an implementation of it
#[test]
fn a_base_class_counts_as_an_interface() {
    let found = implementation(facts(), "api", "entity/Payout");
    assert_eq!(found["interface"], "common/Entity", "{found:#}");
    assert_eq!(
        found["interface_type"], "Payouts.Api.Common.Entity",
        "{found:#}"
    );
}

// behavior-graph-builder-dotnet: A class that overrides no member of its base class and implements none is not listed as an implementation
#[test]
fn a_class_that_overrides_nothing_is_not_listed() {
    let document = facts();
    implementation(document, "api", "entity/Payout");
    assert!(
        implementations(document, "api", "entity/PayoutLimit").is_empty(),
        "{document:#}"
    );
}

// behavior-graph-builder-dotnet: A class with the members of an interface that it does not declare is no implementation
#[test]
fn a_class_that_declares_no_interface_is_no_implementation() {
    let document = facts();
    implementation(document, "api", "common/CsvExportFormat");
    assert!(
        implementations(document, "api", "common/LooseFormat").is_empty(),
        "{document:#}"
    );
}

// behavior-graph-builder-dotnet: An implementation of an interface outside the repository that a kind's `discovered_through` names is listed with `interface_type` and no `interface`
#[test]
fn an_outside_discovery_interface_is_listed_by_its_type() {
    let document = facts();
    let found = implementation(document, "api", "ReminderService");
    assert_eq!(
        found["interface_type"], "Microsoft.Extensions.Hosting.IHostedService",
        "{found:#}"
    );
    assert_eq!(found.get("interface"), None, "{found:#}");
    assert!(
        implementations(document, "api", "PayoutConfiguration").is_empty(),
        "{document:#}"
    );
}

// behavior-graph-builder-dotnet: With `reached_with = "T"` the unit of a handler holds under `reached_with` the unit of its type argument
#[test]
fn a_handler_is_reached_with_the_unit_of_its_type_argument() {
    let repo = sample();
    repo.write(
        API_PROFILE,
        &format!(
            "[builder]\ncommand = \"dotnet {COMMAND}\"\nsolution = \"Payouts.sln\"\n\n[[kind]]\nname = \"handler\"\nrole = \"shared\"\nmatch = {{ implements = \"Microsoft.EntityFrameworkCore.IEntityTypeConfiguration<>\" }}\nunit_name = \"{{type}}\"\nreached_with = \"T\"\n\n[[kind]]\nname = \"entity\"\nrole = \"shared\"\nmatch = {{ path = \"Domain/{{Name}}.cs\" }}\nunit_name = \"entity/{{Name}}\"\n"
        ),
    );
    let graph = graph_of(&repo, "api", &[API_PROFILE]);
    let handler = entries(&graph, "units")
        .iter()
        .find(|unit| unit["name"] == "PayoutConfiguration");
    assert_eq!(
        handler.map(|unit| &unit["reached_with"]),
        Some(&json!(["entity/Payout"])),
        "{graph:#}"
    );
}

// behavior-graph-builder-dotnet: With `reached_with` an EF configuration unit names the unit of its entity
#[test]
fn a_configuration_unit_names_the_unit_of_its_entity() {
    let repo = sample();
    let graph = graph_of(&repo, "api", &[API_PROFILE, API_TEST_KINDS]);
    let configuration = entries(&graph, "units")
        .iter()
        .find(|unit| unit["name"] == "PayoutConfiguration");
    assert_eq!(
        configuration.map(|unit| &unit["reached_with"]),
        Some(&json!(["entity/Payout"])),
        "{graph:#}"
    );
}

// Offers

// behavior-graph-builder-dotnet: A call of `MapPost` in a slice gives an offer at the slice, with the method and the path, and the component of the area in front
#[test]
fn map_post_gives_an_offer_with_the_component() {
    let document = facts();
    let offer = of_area(document, "offers", "api")
        .into_iter()
        .find(|offer| offer["address"] == "api: POST /api/payouts/{id}/approve")
        .unwrap_or_else(|| panic!("no offer: {document:#}"));
    assert_eq!(offer["unit"], "Payouts/ApprovePayout", "{offer:#}");
    assert_eq!(offer["kind"], "route", "{offer:#}");
    assert_eq!(offer["file"], "Payouts/ApprovePayout.cs", "{offer:#}");
    assert_eq!(
        offer["line"],
        line_in_sample("Payouts/ApprovePayout.cs", "app.MapPost"),
        "{offer:#}"
    );
}

// behavior-graph-builder-dotnet: `app.MapPost("/api/payouts/{id:guid}/approve", Handle)` in the slice gives the offer `POST /api/payouts/{id}/approve` at the slice
#[test]
fn the_slice_offers_its_approve_route() {
    assert_eq!(
        offers_of(facts(), "Payouts/ApprovePayout"),
        addresses(&["POST /api/payouts/{id}/approve"])
    );
}

// behavior-graph-builder-dotnet: A reference to a handler that such a call registers carries `registers`
#[test]
fn the_reference_to_a_registered_handler_registers() {
    let found = references(facts(), "api", "start-up", "Payouts/ListPayouts");
    assert!(
        found
            .iter()
            .any(|reference| reference["member"] == "Handle" && reference["registers"] == true),
        "{found:#?}"
    );
}

// behavior-graph-builder-dotnet: Routes mapped on a `MapGroup` group carry its prefix
#[test]
fn a_route_on_a_group_carries_the_prefix() {
    assert!(
        offers_of(facts(), "Payouts/ListPayouts").contains("api: GET /api/admin/limits"),
        "{:#}",
        facts()
    );
}

// behavior-graph-builder-dotnet: A call that adds the routes of another unit under a prefix, such as `MapGroup`, gives its offers with the prefix and registers that unit
#[test]
fn routes_added_under_a_prefix_carry_it_and_register_their_unit() {
    let document = facts();
    assert_eq!(
        offers_of(document, "Payouts/RefundPayout"),
        addresses(&["POST /api/refunds/{id}/refund"])
    );
    let found = references(document, "api", "start-up", "Payouts/RefundRoutes");
    assert!(
        found.iter().any(|reference| reference["registers"] == true),
        "{found:#?}"
    );
}

// behavior-graph-builder-dotnet: A group passed into a method of its own area gives the offers of that method with the prefix, and the reference to that unit registers
#[test]
fn a_group_passed_to_a_method_keeps_its_prefix() {
    let document = facts();
    assert_eq!(
        offers_of(document, "Payouts/GetPayout"),
        addresses(&["GET /api/payouts/{id}"])
    );
    let found = references(document, "api", "start-up", "Payouts/PayoutRoutes");
    assert!(
        found.iter().any(|reference| reference["registers"] == true),
        "{found:#?}"
    );
}

// behavior-graph-builder-dotnet: The offer of `{id:guid}` has the parameter `{id}`
#[test]
fn a_constraint_is_no_part_of_the_address() {
    let document = facts();
    assert!(
        offers_of(document, "Payouts/GetPayout").contains("api: GET /api/payouts/{id}"),
        "{document:#}"
    );
    for offer in of_area(document, "offers", "api") {
        assert!(!text(offer, "address").contains(":guid"), "{offer:#}");
    }
}

// behavior-graph-builder-dotnet: A `MapGet`, `MapPost`, `MapPut`, `MapPatch` or `MapDelete` call gives one offer, with the method of its name
#[test]
fn each_verb_call_gives_one_offer() {
    let mut found = offers_of(facts(), "Payouts/ManageLimits");
    found.retain(|address| !address.ends_with("/flags"));
    assert_eq!(
        found,
        addresses(&[
            "GET /api/limits",
            "POST /api/limits",
            "PUT /api/limits/{id}",
            "PATCH /api/limits/{id}/raise",
            "DELETE /api/limits/{id}",
        ])
    );
}

// behavior-graph-builder-dotnet: A `MapMethods` call gives one offer for each method that it lists
#[test]
fn map_methods_gives_an_offer_for_each_method() {
    let mut found = offers_of(facts(), "Payouts/ManageLimits");
    found.retain(|address| address.ends_with("/flags"));
    assert_eq!(
        found,
        addresses(&[
            "PUT /api/limits/{id}/flags",
            "DELETE /api/limits/{id}/flags"
        ])
    );
}

// behavior-graph-builder-dotnet: A controller action, `MapFallback` and a catch-all parameter give no offer
#[test]
fn a_controller_a_fallback_and_a_catch_all_give_no_offer() {
    let document = facts();
    assert!(
        !offers_of(document, "Payouts/ManageLimits").is_empty(),
        "{document:#}"
    );
    assert!(
        offers_of(document, "Payouts/ReportsController").is_empty(),
        "{document:#}"
    );
    assert!(
        offers_of(document, "Payouts/ServeReports").is_empty(),
        "{document:#}"
    );
}

// Declared facts

// behavior-graph-builder-dotnet: `azimuth structure facts` prints a row of a declared fact with the unit, the file, the line and its columns
#[test]
fn a_row_holds_its_unit_file_line_and_columns() {
    let found = rows(facts(), "api", "http_call");
    assert_eq!(found.len(), 1, "{found:#?}");
    let file = "tests/Api.Tests/ListPayoutsTests.cs";
    assert_eq!(found[0]["unit"], "ListPayoutsTests", "{found:#?}");
    assert_eq!(found[0]["file"], file, "{found:#?}");
    assert_eq!(
        found[0]["line"],
        line_in_sample(file, "GetAsync"),
        "{found:#?}"
    );
    assert_eq!(
        column(found[0], "method").as_deref(),
        Some("GetAsync"),
        "{found:#?}"
    );
    assert_eq!(
        column(found[0], "route_at_call").as_deref(),
        Some("literal"),
        "{found:#?}"
    );
    assert_eq!(
        column(found[0], "route").as_deref(),
        Some("/api/payouts"),
        "{found:#?}"
    );
}

// behavior-graph-builder-dotnet: A call that no selection of a `[[fact]]` picks out gives no row
#[test]
fn a_call_that_no_selection_picks_gives_no_row() {
    // The test that calls `GetAsync` also creates the client and writes a line.
    assert_eq!(
        columns(&rows(facts(), "api", "http_call"), "method"),
        ["GetAsync"]
    );
}

// behavior-graph-builder-dotnet: Code that any one selection of a `[[fact]]` picks out gives a row
#[test]
fn any_one_selection_gives_a_row() {
    assert_eq!(
        columns(&rows(facts(), "api", "low_level_http"), "api"),
        [
            "System.Net.Sockets.Socket.Connect",
            "new System.Net.Sockets.Socket"
        ]
    );
}

// behavior-graph-builder-dotnet: A `call` selection picks calls by `receiver`, `receiver_not` and `method`
#[test]
fn a_call_selection_picks_by_receiver_and_method() {
    let found = rows(facts(), "api", "limit_reads");
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(
        found[0]["line"],
        line_in_sample("Common/LimitReader.cs", "store.Read"),
        "{found:#?}"
    );
}

// behavior-graph-builder-dotnet: A `creation` selection picks the creations of an object of a type
#[test]
fn a_creation_selection_picks_creations() {
    let found = rows(facts(), "api", "money_created");
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(
        found[0]["line"],
        line_in_sample("Common/Audit.cs", "new Money"),
        "{found:#?}"
    );
}

// behavior-graph-builder-dotnet: A `declaration` selection picks the types that declare one of the named interfaces
#[test]
fn a_declaration_selection_picks_declaring_types() {
    let found = rows(facts(), "api", "endpoint_type");
    let mut files: Vec<&str> = found.iter().map(|row| text(row, "file")).collect();
    files.sort();
    assert_eq!(
        files,
        [
            "Payouts/ApprovePayout.cs",
            "Payouts/ExportPayouts.cs",
            "Payouts/ListPayouts.cs",
            "Payouts/ManageLimits.cs",
            "Payouts/ServeReports.cs",
        ]
    );
}

// behavior-graph-builder-dotnet: An `argument` selection picks arguments of a type
#[test]
fn an_argument_selection_picks_arguments_of_a_type() {
    assert_eq!(
        columns(&rows(facts(), "api", "payouts_passed"), "callee"),
        [
            "Microsoft.EntityFrameworkCore.DbContext.Add",
            "Payouts.Api.Common.ApprovalLog.Note",
            "Payouts.Api.Common.Audit.Record",
        ]
    );
}

// behavior-graph-builder-dotnet: With `callee_outside_repository = true` an `argument` selection keeps only calls of code outside the repository
#[test]
fn an_argument_selection_may_keep_only_outside_calls() {
    assert_eq!(
        columns(&rows(facts(), "api", "payouts_leaving"), "callee"),
        ["Microsoft.EntityFrameworkCore.DbContext.Add"]
    );
}

// behavior-graph-builder-dotnet: A `statements` selection gives every statement of the methods named `in_method`, in units of `in_role`
#[test]
fn a_statements_selection_gives_every_statement() {
    let found = rows(facts(), "api", "registration");
    let mut lines: Vec<u64> = found
        .iter()
        .map(|row| row["line"].as_u64().unwrap())
        .collect();
    lines.sort();
    let first = line_in_sample("Payouts/PayoutsSetup.cs", "AddScoped");
    assert_eq!(
        lines,
        [first, first + 1, first + 2, first + 3],
        "{found:#?}"
    );
}

// behavior-graph-builder-dotnet: A `members` selection gives the members of the named types that are nested in a unit of `nested_in_kind`
#[test]
fn a_members_selection_gives_the_members_of_nested_types() {
    let found = rows(facts(), "api", "request_member");
    assert_eq!(columns(&found, "name"), ["Amount", "Note"]);
    assert!(
        found
            .iter()
            .all(|row| row["unit"] == "Payouts/ApprovePayout"),
        "{found:#?}"
    );
}

// behavior-graph-builder-dotnet: A column `callee_name` holds the name of the called method
#[test]
fn callee_name_holds_the_method_name() {
    assert_eq!(
        columns(&rows(facts(), "api", "log_write"), "callee_name"),
        ["Write"; 4]
    );
}

// behavior-graph-builder-dotnet: A column `callee` holds the full name of the called method, or `new` and the created type
#[test]
fn callee_holds_the_full_name() {
    assert_eq!(
        columns(&rows(facts(), "api", "log_write"), "callee"),
        ["Payouts.Api.Common.ApprovalLog.Write"; 4]
    );
}

// behavior-graph-builder-dotnet: A column `callee` holds the full name of the called method, or `new` and the created type
#[test]
fn callee_holds_new_and_the_created_type() {
    assert_eq!(
        columns(&rows(facts(), "api", "money_created"), "callee"),
        ["new Payouts.Domain.Money"]
    );
}

// behavior-graph-builder-dotnet: A column `argument_form:<n>` holds `literal`, `interpolated`, `constant` or `none`
#[test]
fn argument_form_tells_how_the_argument_is_written() {
    assert_eq!(
        columns(&rows(facts(), "api", "log_write"), "form"),
        ["constant", "interpolated", "literal", "none"]
    );
}

// behavior-graph-builder-dotnet: A column `argument_text:<n>` holds the text of the argument where the builder can read it
#[test]
fn argument_text_holds_the_readable_text() {
    let document = facts();
    assert_eq!(
        column(row_with(document, "log_write", "form", "literal"), "text").as_deref(),
        Some("recorded")
    );
    assert_eq!(
        column(row_with(document, "log_write", "form", "constant"), "text").as_deref(),
        Some("approved")
    );
    assert_eq!(
        column(row_with(document, "log_write", "form", "none"), "text"),
        None
    );
}

// behavior-graph-builder-dotnet: A column `type_argument:<n>` holds a type argument, and `first` and `last` are read in place of `n`
#[test]
fn type_argument_holds_the_type_arguments() {
    let found = rows(facts(), "api", "type_list");
    assert_eq!(found.len(), 1, "{found:#?}");
    for (name, ending) in [("zeroth", "Money"), ("first", "Money"), ("last", "Payout")] {
        let value = column(found[0], name).unwrap_or_default();
        assert!(value.ends_with(ending), "{name}: {found:#?}");
    }
}

// behavior-graph-builder-dotnet: A column `only_argument_type` holds the type of the argument of a call with one argument
#[test]
fn only_argument_type_holds_the_type_of_the_one_argument() {
    let found = rows(facts(), "api", "log_note");
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(
        column(found[0], "type").as_deref(),
        Some("Payouts.Api.Domain.Payout"),
        "{found:#?}"
    );
}

// behavior-graph-builder-dotnet: Columns `member_name` and `member_type` hold the name and the type of a member
#[test]
fn member_columns_hold_name_and_type() {
    let found = row_with(facts(), "request_member", "name", "Amount");
    let type_of_member = column(found, "type").unwrap_or_default();
    assert!(
        type_of_member.to_lowercase().ends_with("decimal"),
        "{found:#}"
    );
}

// behavior-graph-builder-dotnet: A column `type_name` holds the name of a declared type
#[test]
fn type_name_holds_the_declared_name() {
    let found = rows(facts(), "api", "endpoint_type");
    let of_export: Vec<&&Value> = found
        .iter()
        .filter(|row| row["file"] == "Payouts/ExportPayouts.cs")
        .collect();
    assert_eq!(of_export.len(), 1, "{found:#?}");
    assert!(
        column(of_export[0], "type_name")
            .unwrap_or_default()
            .ends_with("ExportPayouts"),
        "{found:#?}"
    );
}

// behavior-graph-builder-dotnet: Columns `container_kind` and `container_static` hold what a declared type is nested in and whether that is static
#[test]
fn container_columns_hold_what_a_type_is_nested_in() {
    let found = rows(facts(), "api", "endpoint_type");
    let row = |file: &str| {
        *found
            .iter()
            .find(|row| row["file"] == file)
            .unwrap_or_else(|| panic!("{found:#?}"))
    };
    let nested = row("Payouts/ApprovePayout.cs");
    assert_eq!(
        column(nested, "container_kind")
            .unwrap_or_default()
            .to_lowercase(),
        "class",
        "{nested:#}"
    );
    assert_eq!(
        column(nested, "container_static").as_deref(),
        Some("true"),
        "{nested:#}"
    );
    let top_level = row("Payouts/ExportPayouts.cs");
    assert_ne!(
        column(top_level, "container_static").as_deref(),
        Some("true"),
        "{top_level:#}"
    );
}

// behavior-graph-builder-dotnet: A `first_of` column holds the first value form that gives a value
#[test]
fn first_of_holds_the_first_value() {
    let found = row_with(facts(), "log_write", "form", "literal");
    assert_eq!(
        column(found, "first").as_deref(),
        Some("recorded"),
        "{found:#}"
    );
}

// behavior-graph-builder-dotnet: A `call_on` column is `true` when a statement is a call on a name of the type and every column in `reads` was read
#[test]
fn call_on_is_true_only_with_every_read_column() {
    let found = rows(facts(), "api", "registration");
    let first = line_in_sample("Payouts/PayoutsSetup.cs", "AddScoped");
    let on: Vec<bool> = (first..first + 4)
        .map(|line| {
            let row = found
                .iter()
                .find(|row| row["line"] == line)
                .unwrap_or_else(|| panic!("{found:#?}"));
            column(row, "on_services").as_deref() == Some("true")
        })
        .collect();
    assert_eq!(on, [true, true, false, false], "{found:#?}");
}

// behavior-graph-builder-dotnet: A `declared_at` column holds the file that declares the type of another column, or `outside`
#[test]
fn declared_at_holds_the_declaring_file() {
    let found = rows(facts(), "api", "log_note");
    assert_eq!(columns(&found, "declared"), ["Domain/Payout.cs"]);
}

// behavior-graph-builder-dotnet: A `declared_at` column holds the file that declares the type of another column, or `outside`
#[test]
fn declared_at_holds_outside_for_a_type_of_the_framework() {
    assert_eq!(
        columns(&rows(facts(), "api", "log_write"), "declared"),
        ["outside"; 4]
    );
}

// behavior-graph-builder-dotnet: A rule that requires every class implementing `IEndpoint` to be nested in a static class reports one that is not
#[test]
fn an_endpoint_outside_a_static_class_is_reported() {
    let files: Vec<&str> = findings()
        .iter()
        .filter(|finding| finding["rule"] == "endpoints-are-nested-in-a-static-class")
        .map(|finding| text(finding, "file"))
        .collect();
    assert_eq!(files, ["Payouts/ExportPayouts.cs"], "{:#?}", findings());
}

// behavior-graph-builder-dotnet: `azimuth structure facts` lists under `package` each package of each project whose project file lies in its area
#[test]
fn the_packages_of_the_projects_of_the_area_are_listed() {
    let found = rows(facts(), "api", "package");
    let listed: BTreeSet<(String, String, &str)> = found
        .iter()
        .map(|row| {
            (
                column(row, "project").unwrap_or_default(),
                column(row, "package").unwrap_or_default(),
                text(row, "file"),
            )
        })
        .collect();
    let expected = BTreeSet::from([
        (
            "Api".to_string(),
            "Microsoft.EntityFrameworkCore".to_string(),
            "Api.csproj",
        ),
        (
            "Api.Tests".to_string(),
            "xunit".to_string(),
            "tests/Api.Tests/Api.Tests.csproj",
        ),
    ]);
    assert_eq!(listed, expected, "{found:#?}");
    assert!(
        found.iter().all(|row| row.get("unit").is_none()),
        "{found:#?}"
    );
    assert!(
        rows(facts(), "worker", "package").is_empty(),
        "{:#}",
        facts()
    );
}

// Files that cannot be read, and edits

// behavior-graph-builder-dotnet: A half-written `.cs` file is listed under `unreadable` with a reason, and the facts of the other files are still reported
#[test]
fn a_half_written_file_is_unreadable_and_the_rest_is_reported() {
    let repo = sample_of_api();
    repo.write("Payouts/HalfWritten.cs", "namespace Payouts.Api.Payouts;\n\npublic static class HalfWritten\n{\n    public static void Run(\n");
    let document = document(&repo, &FACTS);
    let unreadable = of_area(&document, "unreadable", "api");
    assert_eq!(unreadable.len(), 1, "{document:#}");
    assert_eq!(
        unreadable[0]["file"], "Payouts/HalfWritten.cs",
        "{document:#}"
    );
    assert!(!text(unreadable[0], "reason").is_empty(), "{document:#}");
    expect_member(
        &references(
            &document,
            "api",
            "Payouts/ApprovePayout",
            "Payouts/ApprovalPolicy",
        ),
        "Allows",
    );
}

/// A file whose first error stands on line 17 and whose second error follows it.
fn file_with_two_errors() -> String {
    format!(
        "namespace Payouts.Api.Payouts;\n\npublic static class Broken\n{{\n{}    public static int First() => missingFirst;\n    public static int Second() => missingSecond;\n}}\n",
        "\n".repeat(12)
    )
}

// behavior-graph-builder-dotnet: A `.cs` file with a compile error is listed under `unreadable`
#[test]
fn a_file_with_a_compile_error_is_unreadable() {
    let repo = sample_of_api();
    repo.write("Payouts/Broken.cs", &file_with_two_errors());
    let document = document(&repo, &FACTS);
    let files: Vec<&str> = of_area(&document, "unreadable", "api")
        .iter()
        .map(|entry| text(entry, "file"))
        .collect();
    assert_eq!(files, ["Payouts/Broken.cs"], "{document:#}");
}

// behavior-graph-builder-dotnet: The reason of an unreadable file is its first compile error, with its line
#[test]
fn the_reason_is_the_first_error_with_its_line() {
    let repo = sample_of_api();
    repo.write("Payouts/Broken.cs", &file_with_two_errors());
    let line = repo
        .line_of("Payouts/Broken.cs", "missingFirst")
        .to_string();
    let document = document(&repo, &FACTS);
    let reason = text(of_area(&document, "unreadable", "api")[0], "reason");
    assert!(
        reason.contains("missingFirst") && !reason.contains("missingSecond"),
        "{reason}"
    );
    assert!(
        reason
            .split(|c: char| !c.is_ascii_digit())
            .any(|number| number == line),
        "no line {line}: {reason}"
    );
}

/// The sample whose project `Api.csproj` was never restored.
fn sample_with_api_not_restored() -> Repo {
    let repo = sample_of_api();
    std::fs::remove_dir_all(repo.path("obj")).unwrap();
    repo
}

// behavior-graph-builder-dotnet: With a project that it compiles not restored, the builder ends with a failure
#[test]
fn a_project_that_is_not_restored_fails_the_builder() {
    let repo = sample_with_api_not_restored();
    let output = start_builder(&repo, "api", &[API_PROFILE, API_TEST_KINDS]);
    assert_ne!(output.status, 0, "{}", output.text());
}

// behavior-graph-builder-dotnet: The builder's message names the project that is not restored and `dotnet restore`
#[test]
fn the_failure_names_the_project_and_the_command() {
    let repo = sample_with_api_not_restored();
    let output = start_builder(&repo, "api", &[API_PROFILE, API_TEST_KINDS]);
    let message = &output.stderr;
    assert!(
        message.contains("Api.csproj") && message.contains("dotnet restore"),
        "{message}"
    );
}

// behavior-graph-builder-dotnet: After an edit of a file the next run reports the facts of the edited text
#[test]
fn the_next_run_reports_the_edited_text() {
    let repo = sample_of_api();
    expect_member(
        &references(
            &document(&repo, &FACTS),
            "api",
            "Payouts/ApprovePayout",
            "Payouts/ApprovalPolicy",
        ),
        "Allows",
    );
    repo.replace(
        "Payouts/ApprovePayout.cs",
        "policy.Allows(amount)",
        "policy.Refuses(amount)",
    );
    let after = document(&repo, &FACTS);
    let found = references(
        &after,
        "api",
        "Payouts/ApprovePayout",
        "Payouts/ApprovalPolicy",
    );
    expect_member(&found, "Refuses");
    assert!(
        !found
            .iter()
            .any(|reference| reference["member"] == "Allows"),
        "{found:#?}"
    );
}

// Counting by use

// behavior-graph-builder-dotnet: With `follow = "used properties"` a reference from a DbSet member of the context to its entity carries the property
#[test]
fn a_dbset_reference_carries_its_property() {
    for (entity, property) in [
        ("entity/Payout", "Payouts"),
        ("entity/PayoutLimit", "PayoutLimits"),
    ] {
        let found = references(facts(), "api", "PayoutsDbContext", entity);
        assert!(
            found
                .iter()
                .any(|reference| reference["in_property"] == property),
            "{entity}: {found:#?}"
        );
    }
}

// behavior-graph-builder-dotnet: With `follow`, a reference that stands in a property of the context names that property under `in_property`
#[test]
fn only_a_reference_in_a_property_names_it() {
    let document = facts();
    let in_method = references(document, "api", "PayoutsDbContext", "PayoutConfiguration");
    assert!(!in_method.is_empty(), "{document:#}");
    assert!(
        in_method
            .iter()
            .all(|reference| reference.get("in_property").is_none()),
        "{in_method:#?}"
    );
    let of_payouts = references(document, "api", "PayoutsDbContext", "entity/Payout");
    assert!(
        of_payouts
            .iter()
            .any(|reference| reference["in_property"] == "Payouts"),
        "{of_payouts:#?}"
    );
}

// behavior-graph-builder-dotnet: With `follow`, a reference that stands in a property of the context names that property under `in_property`
#[test]
fn without_follow_no_reference_names_a_property() {
    let repo = sample_of_api();
    repo.replace(API_PROFILE, "follow = \"used properties\"\n", "");
    let document = document(&repo, &FACTS);
    assert!(
        !references(&document, "api", "PayoutsDbContext", "entity/Payout").is_empty(),
        "{document:#}"
    );
    for reference in of_area(&document, "references", "api") {
        assert_eq!(reference.get("in_property"), None, "{reference:#}");
    }
}

// Keys and mounts

// behavior-graph-builder-dotnet: A `[builder]` key that neither the core nor the .NET builder reads stops the command as a reading error, with status 2
#[test]
fn an_unknown_builder_key_is_a_reading_error() {
    let repo = sample_of_api();
    repo.replace(
        API_PROFILE,
        "solution = \"Payouts.sln\"\n",
        "solution = \"Payouts.sln\"\nfrobnicate = true\n",
    );
    expect_refusal(&repo, &["frobnicate", "api.toml"]);
}

// behavior-graph-builder-dotnet: A profile of the .NET builder without `solution` under `[builder]` is a reading error
#[test]
fn a_profile_without_a_solution_is_a_reading_error() {
    let repo = sample_of_api();
    repo.replace(API_PROFILE, "solution = \"Payouts.sln\"\n", "");
    expect_refusal(&repo, &["solution", "api.toml"]);
}

// behavior-graph-builder-dotnet: A Rust match key such as `fn_attribute` on a kind of a .NET profile is a reading error
#[test]
fn a_rust_match_key_is_a_reading_error() {
    let repo = sample_with_one_kind("{ fn_attribute = [\"test\"] }", "{type}");
    expect_refusal(&repo, &["fn_attribute", "api.toml"]);
}

// behavior-graph-builder-dotnet: A TypeScript `[[need]]` key such as `options_argument` in a .NET profile is a reading error
#[test]
fn a_typescript_need_key_is_a_reading_error() {
    let repo = sample_of_api();
    repo.append(
        API_PROFILE,
        "\n[[need]]\nname = \"tests-call-api\"\nreceiver = \"System.Net.Http.HttpClient\"\noptions_argument = 1\n",
    );
    expect_refusal(&repo, &["options_argument", "api.toml"]);
}

// behavior-graph-builder-dotnet: The .NET builder takes the mounts of its own area and of the other areas from `azimuth/repository.toml` at the root
#[test]
fn the_mounts_come_from_the_repository_file() {
    let repo = sample_of_api();
    repo.replace(REPOSITORY_FILE, "\"Harnesses\", ", "");
    let document = document(&repo, &UNITS);
    unit(&document, "api", "Payouts/ApprovePayout");
    let files: Vec<&str> = of_area(&document, "units", "api")
        .into_iter()
        .flat_map(files_of)
        .chain(
            of_area(&document, "unclaimed", "api")
                .into_iter()
                .map(|entry| text(entry, "file")),
        )
        .collect();
    assert!(files.contains(&"Payouts/ApprovePayout.cs"), "{document:#}");
    assert!(
        !files.iter().any(|file| file.starts_with("Harnesses/")),
        "{document:#}"
    );
}

// Code across areas

// behavior-graph-builder-dotnet: A call from `worker` of the .NET sample into `Payouts.Domain`, which lies in the library area `domain`, gives a reference with `to_file` and `to_line` in place of `to`
#[test]
fn a_call_into_another_area_names_a_place() {
    let found = references_into(
        facts(),
        "worker",
        "start-up",
        "Payouts.Domain/PayoutSchedule.cs",
    );
    assert!(!found.is_empty(), "{:#}", facts());
    for reference in found {
        assert!(reference["to_line"].is_u64(), "{reference:#}");
        assert_eq!(reference.get("to"), None, "{reference:#}");
    }
}

// behavior-graph-builder-dotnet: The `to_line` of such a reference is the line of the name of the called member in its declaration
#[test]
fn to_line_is_the_line_of_the_name() {
    let found = references_into(
        facts(),
        "worker",
        "start-up",
        "Payouts.Domain/PayoutSchedule.cs",
    );
    let line = line_in_sample("Payouts.Domain/PayoutSchedule.cs", "Next(DateOnly");
    assert!(
        found
            .iter()
            .any(|reference| reference["member"] == "Next" && reference["to_line"] == line),
        "{found:#?}"
    );
}

// behavior-graph-builder-dotnet: A reference into another area keeps its `member`, and `registers` where it registers
#[test]
fn a_reference_into_another_area_keeps_member_and_registers() {
    let call = references_into(
        facts(),
        "worker",
        "start-up",
        "Payouts.Domain/PayoutSchedule.cs",
    );
    assert!(
        call.iter()
            .any(|reference| reference["member"] == "Next" && reference.get("registers").is_none()),
        "{call:#?}"
    );
    let registered = references_into(
        facts(),
        "api",
        "start-up",
        "Payouts.Domain/ScheduleHandlers.cs",
    );
    assert!(
        registered
            .iter()
            .any(|reference| reference["member"] == "Get" && reference["registers"] == true),
        "{registered:#?}"
    );
}

// behavior-graph-builder-dotnet: The builder of `worker` lists no unit, no unclaimed file, no unreadable file and no fact row of `Payouts.Domain`
#[test]
fn the_builder_of_worker_lists_nothing_of_the_library() {
    let repo = sample();
    repo.write(
        "Payouts.Domain/Broken.cs",
        "namespace Payouts.Domain;\n\npublic static class Broken\n{\n    public static int Run() => missing;\n}\n",
    );
    let document = document(&repo, &FACTS);
    let listed_units = self::document(&repo, &UNITS);
    let files: Vec<&str> = of_area(&listed_units, "units", "worker")
        .into_iter()
        .flat_map(files_of)
        .chain(
            of_area(&listed_units, "unclaimed", "worker")
                .into_iter()
                .map(|entry| text(entry, "file")),
        )
        .chain(
            of_area(&document, "unreadable", "worker")
                .into_iter()
                .map(|entry| text(entry, "file")),
        )
        .chain(
            rows(&document, "worker", "approvals_created")
                .into_iter()
                .map(|row| text(row, "file")),
        )
        .collect();
    assert!(
        files.contains(&"worker/Program.cs"),
        "{listed_units:#}\n{document:#}"
    );
    assert!(
        !files.iter().any(|file| file.starts_with("Payouts.Domain/")),
        "{files:?}"
    );
}

// behavior-graph-builder-dotnet: A reference into a file of the repository that lies in no area carries `to_file` and `to_line`
#[test]
fn a_reference_into_no_area_names_a_place() {
    let file = "shared/ServiceDefaults/Defaults.cs";
    let found = references_into(facts(), "api", "start-up", file);
    let line = line_in_sample(file, "void Apply");
    assert!(
        found
            .iter()
            .any(|reference| reference["to_line"] == line && reference.get("to").is_none()),
        "{found:#?}"
    );
}

// behavior-graph-builder-dotnet: Over the .NET sample, structure lint reports no unreached code for `PayoutSchedule`, which only `worker` calls
#[test]
fn code_that_another_area_calls_is_not_unreached() {
    let unreached: Vec<&str> = findings()
        .iter()
        .filter(|finding| finding["rule"] == "code-is-reached-or-loaded")
        .map(|finding| text(finding, "file"))
        .collect();
    assert!(
        unreached.contains(&"Payouts.Domain/PayoutArchive.cs"),
        "{:#?}",
        findings()
    );
    assert!(
        !unreached.contains(&"Payouts.Domain/PayoutSchedule.cs"),
        "{:#?}",
        findings()
    );
}

// Library areas

const REFERENCE_ID: &str = "code-references-only-its-own-component-and-libraries";

/// The places of the findings of the rule on references, among these findings.
fn reference_places(findings: &[Value]) -> Vec<(&str, u64)> {
    findings
        .iter()
        .filter(|finding| finding["rule"] == REFERENCE_ID)
        .map(|finding| {
            (
                text(finding, "file"),
                finding["line"].as_u64().unwrap_or_default(),
            )
        })
        .collect()
}

// behavior-library-areas: In the .NET fixture, where `domain` is a library area, structure lint gives no finding of the rule on references
#[test]
fn a_call_into_the_library_area_is_no_finding() {
    let found = reference_places(findings());
    assert!(found.is_empty(), "{found:?}");
}

// behavior-library-areas: In the .NET fixture with `domain` listed in the `areas` of `api`, the call of `PayoutSchedule.Next` in `worker` is a finding of the rule on references
#[test]
fn a_call_into_an_area_that_api_lists_is_a_finding() {
    let repo = sample();
    repo.replace(
        PROJECT_FILE,
        "areas = [\"api\"]",
        "areas = [\"api\", \"domain\"]",
    );
    let output = repo.azimuth(&LINT);
    output.expect_status(1);
    let document = output.json();
    let line = line_in_sample("worker/Program.cs", "PayoutSchedule.Next");
    assert!(
        reference_places(entries(&document, "findings")).contains(&("worker/Program.cs", line)),
        "{document:#}"
    );
}

/// The sample where `domain` holds a clock of a global kind that runs a type, which the start-up of
/// `worker` runs too, and a kind that matches what start-up runs.
fn sample_with_a_clock_in_the_library() -> Repo {
    let repo = sample();
    repo.write(
        "Payouts.Domain/Clock/Resolver.cs",
        "namespace Payouts.Domain;\n\npublic static class Resolver\n{\n    public static T GetService<T>() where T : new() => new();\n}\n",
    );
    repo.write(
        "Payouts.Domain/Clock/PayoutHolidays.cs",
        "namespace Payouts.Domain;\n\npublic sealed class PayoutHolidays\n{\n}\n",
    );
    repo.write(
        "Payouts.Domain/Clock/PayoutClock.cs",
        "namespace Payouts.Domain;\n\npublic static class PayoutClock\n{\n    public static void Start() => Resolver.GetService<PayoutHolidays>();\n}\n",
    );
    repo.append(
        "worker/Program.cs",
        "Payouts.Domain.Resolver.GetService<Payouts.Domain.PayoutHolidays>();\n",
    );
    repo.append(
        "azimuth/structure/domain.toml",
        "\n[[kind]]\nname = \"clock\"\nrole = \"global\"\nmatch = { path = \"Payouts.Domain/Clock/PayoutClock.cs\" }\nunit_name = \"clock\"\n\n[[kind]]\nname = \"run-at-start\"\nrole = \"shared\"\nmatch = { run_by_start_up = true }\nunit_name = \"run/{type}\"\n",
    );
    repo.commit_all("a clock in the library");
    repo
}

/// The names of the units of this kind in the area.
fn units_of_kind<'a>(document: &'a Value, area: &str, kind: &str) -> Vec<&'a str> {
    of_area(document, "units", area)
        .into_iter()
        .filter(|unit| unit["kind"] == kind)
        .map(|unit| text(unit, "name"))
        .collect()
}

// behavior-library-areas: In a library area the .NET builder reads the files of a global kind as global units, and reports no start roots
#[test]
fn a_file_of_a_global_kind_in_a_library_area_is_a_global_unit() {
    let document = document(&sample_with_a_clock_in_the_library(), &UNITS);
    let clock = unit(&document, "domain", "clock");
    assert_eq!(text(clock, "role"), "global", "{clock:#}");
}

// behavior-library-areas: In a library area a kind with `run_by_start_up = true` matches no type, also a type that the start-up of a component runs
#[test]
fn run_by_start_up_matches_nothing_in_a_library_area() {
    let document = document(&sample_with_a_clock_in_the_library(), &UNITS);
    assert_eq!(
        units_of_kind(&document, "domain", "clock"),
        ["clock"],
        "{document:#}"
    );
    let run = units_of_kind(&document, "domain", "run-at-start");
    assert!(run.is_empty(), "{run:?}");
}

// behavior-library-areas: In an area of a component a file of a global kind is still read as start-up code
#[test]
fn a_file_of_a_global_kind_in_a_component_area_is_start_up_code() {
    let repo = sample();
    repo.write(
        "worker/Boot/NightlyCache.cs",
        "namespace Payouts.Worker.Boot;\n\npublic sealed class NightlyCache\n{\n}\n",
    );
    repo.write(
        "worker/Boot/Warmup.cs",
        "namespace Payouts.Worker.Boot;\n\npublic static class Warmup\n{\n    public static void Start() => GetService<NightlyCache>();\n\n    static T GetService<T>() where T : new() => new();\n}\n",
    );
    repo.append(
        "azimuth/structure/worker.toml",
        "\n[[kind]]\nname = \"warm-up\"\nrole = \"global\"\nmatch = { path = \"worker/Boot/Warmup.cs\" }\nunit_name = \"warm-up\"\n\n[[kind]]\nname = \"run-at-start\"\nrole = \"shared\"\nmatch = { run_by_start_up = true }\nunit_name = \"run/{type}\"\n",
    );
    repo.commit_all("a warm-up in the worker");
    let document = document(&repo, &UNITS);
    assert_eq!(
        units_of_kind(&document, "worker", "run-at-start"),
        ["run/NightlyCache"],
        "{document:#}"
    );
}

// behavior-graph-builder-dotnet: A handler in another area that `MapPost` names gives no offer
#[test]
fn a_handler_in_another_area_gives_no_offer() {
    let document = facts();
    let offered = of_area(document, "offers", "api");
    assert!(!offered.is_empty(), "{document:#}");
    assert!(
        !offered
            .iter()
            .any(|offer| text(offer, "address").contains("schedule")),
        "{offered:#?}"
    );
}

// behavior-graph-builder-dotnet: The reference to such a handler carries `registers` with `to_file` and `to_line`
#[test]
fn the_reference_to_a_handler_in_another_area_registers() {
    let file = "Payouts.Domain/ScheduleHandlers.cs";
    let found = references_into(facts(), "api", "start-up", file);
    let line = line_in_sample(file, "string Get()");
    assert!(
        found
            .iter()
            .any(|reference| reference["registers"] == true && reference["to_line"] == line),
        "{found:#?}"
    );
}

// behavior-graph-builder-dotnet: A class of `worker` that implements an interface of `Payouts.Domain` is listed with `interface_file` and `interface_line` in place of `interface`
#[test]
fn an_interface_of_another_area_is_named_by_its_place() {
    let found = implementation(facts(), "worker", "worker/NightlyCutoffRule");
    let file = "Payouts.Domain/IPayoutRule.cs";
    assert_eq!(found["interface_file"], file, "{found:#}");
    assert_eq!(
        found["interface_line"],
        line_in_sample(file, "interface IPayoutRule"),
        "{found:#}"
    );
    assert_eq!(found.get("interface"), None, "{found:#}");
}

// behavior-graph-builder-dotnet: With `reached_with`, a type argument of another area is written as a file and a line
#[test]
fn a_type_argument_of_another_area_is_a_place() {
    let repo = sample();
    let graph = graph_of(&repo, "worker", &["azimuth/structure/worker.toml"]);
    let handler = entries(&graph, "units")
        .iter()
        .find(|unit| unit["name"] == "on/PayoutApproved");
    let file = "Payouts.Domain/PayoutApproved.cs";
    let expected = json!([{ "file": file, "line": line_in_sample(file, "record PayoutApproved") }]);
    assert_eq!(
        handler.map(|unit| &unit["reached_with"]),
        Some(&expected),
        "{graph:#}"
    );
}

// behavior-graph-builder-dotnet: A project of another area that no project of its area references does not stop the builder when it is not restored
#[test]
fn a_project_that_nothing_of_the_area_references_may_be_unrestored() {
    let repo = sample();
    std::fs::remove_dir_all(repo.path("worker/obj")).unwrap();
    start_builder(&repo, "api", &[API_PROFILE, API_TEST_KINDS]).expect_status(0);
}

// What each test calls

// behavior-graph-builder-dotnet: `azimuth structure facts` lists under `tests` each test of the sample with its unit, its file and its first and last line
#[test]
fn each_test_of_the_sample_is_listed() {
    let document = facts();
    let listed: BTreeSet<(&str, &str)> = of_area(document, "tests", "api")
        .into_iter()
        .map(|test| (text(test, "unit"), text(test, "file")))
        .collect();
    assert_eq!(
        listed,
        BTreeSet::from([
            ("ApprovePayoutTests", APPROVE_TESTS),
            ("ListPayoutsTests", "tests/Api.Tests/ListPayoutsTests.cs"),
        ])
    );
    assert_eq!(of_area(document, "tests", "api").len(), 4, "{document:#}");
    let test = test_entry(document, APPROVE_TESTS, "handler.Approve");
    assert_eq!(
        test["last_line"],
        line_in_sample(APPROVE_TESTS, "the last line of ApprovesAPendingPayout"),
        "{test:#}"
    );
}

// behavior-graph-builder-dotnet: Two tests of one test class that call different members have different `references` in their entries of `tests`
#[test]
fn two_tests_of_one_class_have_their_own_references() {
    let document = facts();
    let approves = test_references(test_entry(document, APPROVE_TESTS, "handler.Approve"));
    let refuses = test_references(test_entry(document, APPROVE_TESTS, "Refuses(10_000)"));
    assert!(
        approves.contains(&pair("Payouts/ApprovePayout", "Approve")),
        "{approves:?}"
    );
    assert!(
        !approves.contains(&pair("Payouts/ApprovalPolicy", "Refuses")),
        "{approves:?}"
    );
    assert!(
        refuses.contains(&pair("Payouts/ApprovalPolicy", "Refuses")),
        "{refuses:?}"
    );
    assert!(
        !refuses.contains(&pair("Payouts/ApprovePayout", "Approve")),
        "{refuses:?}"
    );
}

// behavior-graph-builder-dotnet: A call that a test makes through a method of its own unit is among the `references` of its entry of `tests`
#[test]
fn a_call_through_a_method_of_the_class_belongs_to_the_test() {
    let found = test_references(test_entry(facts(), APPROVE_TESTS, "handler.Approve"));
    assert!(
        found.contains(&pair("helper/PayoutsBuilder", "Options")),
        "{found:?}"
    );
}

// behavior-graph-builder-dotnet: A reference of a test into another area carries `to_file` and `to_line` in its entry of `tests`
#[test]
fn a_test_reference_into_another_area_names_a_place() {
    let test = test_entry(facts(), APPROVE_TESTS, "PayoutSchedule.Next");
    let file = "Payouts.Domain/PayoutSchedule.cs";
    let found = entries(test, "references")
        .iter()
        .find(|reference| reference["to_file"] == file)
        .unwrap_or_else(|| panic!("{test:#}"));
    assert_eq!(
        found["to_line"],
        line_in_sample(file, "Next(DateOnly"),
        "{found:#}"
    );
    assert_eq!(found.get("to"), None, "{found:#}");
}

// behavior-graph-builder-dotnet: The `first_line` of a test's entry of `tests` is the line of the first attribute or doc comment of the test method, such as `[Fact]`
#[test]
fn a_test_starts_at_its_attribute() {
    let test = test_entry(facts(), APPROVE_TESTS, "handler.Approve");
    let method = line_in_sample(APPROVE_TESTS, "void ApprovesAPendingPayout");
    assert_eq!(test["first_line"], method - 1, "{test:#}");
}

// behavior-graph-builder-dotnet: The `first_line` of a test's entry of `tests` is the line of the first attribute or doc comment of the test method, such as `[Fact]`
#[test]
fn a_test_starts_at_its_doc_comment() {
    let test = test_entry(facts(), APPROVE_TESTS, "Refuses(10_000)");
    assert_eq!(
        test["first_line"],
        line_in_sample(APPROVE_TESTS, "/// <summary>"),
        "{test:#}"
    );
}

// The disk cache

const API_CACHE: &str = ".azimuth/graph/api";
const APPROVE_SLICE: &str = "Payouts/ApprovePayout.cs";
const SCHEDULE: &str = "Payouts.Domain/PayoutSchedule.cs";

/// One pass of the builder over `api`, with what it printed on both streams.
fn api_pass(repo: &Repo) -> Output {
    let output = start_builder(repo, "api", &[API_PROFILE, API_TEST_KINDS]);
    output.expect_status(0);
    output
}

fn worker_pass(repo: &Repo) -> Output {
    let output = start_builder(repo, "worker", &["azimuth/structure/worker.toml"]);
    output.expect_status(0);
    output
}

fn expect_full_pass(output: &Output) {
    assert!(
        output
            .stderr
            .lines()
            .any(|line| line.starts_with("full pass: ")),
        "no full pass:\n{}",
        output.stderr
    );
}

/// The number of files that a warm pass bound, from `warm pass: <n> of <m> files bound`.
fn bound_in_warm_pass(output: &Output) -> u64 {
    output
        .stderr
        .lines()
        .find_map(|line| {
            line.strip_prefix("warm pass: ")?
                .strip_suffix(" files bound")?
                .split_once(" of ")?
                .0
                .parse()
                .ok()
        })
        .unwrap_or_else(|| panic!("no warm pass:\n{}", output.stderr))
}

fn msbuild_ran(output: &Output) -> bool {
    output.stderr.lines().any(|line| line == "MSBuild ran")
}

/// The sample with these files added to it before any pass.
fn sample_with_files(files: &[(&str, &str)]) -> Repo {
    let repo = sample();
    for (file, text) in files {
        repo.write(file, text);
    }
    repo
}

/// The count of files bound by the warm pass that follows the edit.
fn bound_after(repo: &Repo, edit: impl FnOnce(&Repo)) -> u64 {
    api_pass(repo);
    edit(repo);
    bound_in_warm_pass(&api_pass(repo))
}

fn expect_full_pass_after(repo: &Repo, edit: impl FnOnce(&Repo)) {
    api_pass(repo);
    edit(repo);
    expect_full_pass(&api_pass(repo));
}

/// The warm pass after the edit prints what a pass with no cache prints over the same tree.
fn expect_warm_equals_cold(
    repo: &Repo,
    pass: fn(&Repo) -> Output,
    cache: &str,
    edit: impl FnOnce(&Repo),
) {
    let before = pass(repo).json();
    edit(repo);
    let warm = pass(repo);
    bound_in_warm_pass(&warm);
    std::fs::remove_dir_all(repo.path(cache))
        .unwrap_or_else(|e| panic!("no cache in {cache}: {e}"));
    let cold = pass(repo);
    expect_full_pass(&cold);
    let cold = cold.json();
    assert_ne!(before, cold, "the edit changes no fact");
    assert_eq!(warm.json(), cold);
}

fn edit_inside_a_body(repo: &Repo) {
    repo.replace(
        APPROVE_SLICE,
        "return policy.Allows(amount);",
        "_ = policy.Refuses(amount);\n            return policy.Allows(amount);",
    );
}

const TALLY: &str = "Common/PayoutTally.cs";
const TALLY_FILES: [(&str, &str); 2] = [
    (
        TALLY,
        "public static class PayoutTally\n{\n    public static int CountApproved() => 0;\n}\n",
    ),
    (
        "Common/TallyReport.cs",
        "public static class TallyReport\n{\n    public static int Summarize() => PayoutTally.CountApproved();\n}\n",
    ),
];

fn rename_the_tally_method(repo: &Repo) {
    repo.replace(TALLY, "CountApproved", "CountSettled");
}

const DAILY_TALLY: &str = "Common/DailyTally.cs";
/// Two files call a member of each of the two base types, and none of them names `DailyTally`.
const BASE_TYPE_FILES: [(&str, &str); 6] = [
    (
        "Common/Tallies.cs",
        "public class PaidTally\n{\n    public int SettledTotal() => 0;\n}\n\npublic class HeldTally\n{\n    public int FrozenTotal() => 0;\n}\n\npublic static class Tallies\n{\n    public static PaidTally Paid = new();\n    public static HeldTally Held = new();\n}\n",
    ),
    (DAILY_TALLY, "public sealed class DailyTally : PaidTally;\n"),
    (
        "Common/PaidReader.cs",
        "public static class PaidReader\n{\n    public static int Show() => Tallies.Paid.SettledTotal();\n}\n",
    ),
    (
        "Common/PaidPrinter.cs",
        "public static class PaidPrinter\n{\n    public static int Print() => Tallies.Paid.SettledTotal();\n}\n",
    ),
    (
        "Common/HeldReader.cs",
        "public static class HeldReader\n{\n    public static int Look() => Tallies.Held.FrozenTotal();\n}\n",
    ),
    (
        "Common/HeldPrinter.cs",
        "public static class HeldPrinter\n{\n    public static int Write() => Tallies.Held.FrozenTotal();\n}\n",
    ),
];

fn change_the_base_type(repo: &Repo) {
    repo.replace(DAILY_TALLY, ": PaidTally", ": HeldTally");
}

const ADDED: &str = "Common/PayoutBoard.cs";
const ADDED_TEXT: &str =
    "public static class PayoutBoard\n{\n    public static void RefreshBoard() { }\n}\n";
/// Does not compile until `PayoutBoard` is added.
const BOARD_USER: (&str, &str) = (
    "Common/BoardRefresh.cs",
    "public static class BoardRefresh\n{\n    public static void Start() => PayoutBoard.RefreshBoard();\n}\n",
);

fn add_the_board(repo: &Repo) {
    repo.write(ADDED, ADDED_TEXT);
}

fn delete_the_board(repo: &Repo) {
    repo.remove(ADDED);
}

/// Inserts lines above the declaration that `worker` calls, so only its line numbers change.
fn move_the_schedule_down(repo: &Repo) {
    repo.replace(
        SCHEDULE,
        "public static class PayoutSchedule",
        "// one\n// two\n// three\npublic static class PayoutSchedule",
    );
}

const POLICY_PATH: &str = "path = \"{Domain}/{Name}Policy.cs\"";

fn change_the_match_of_the_policy_kind(repo: &Repo) {
    repo.replace(
        API_PROFILE,
        POLICY_PATH,
        "path = \"{Domain}/{Name}Rule.cs\"",
    );
}

// behavior-graph-builder-dotnet: After a first run the builder has written its cache into `.azimuth/graph/<area>/`
#[test]
fn a_first_run_writes_the_cache() {
    let repo = sample();
    api_pass(&repo);
    for file in ["meta.json", "compile.json", "files.json", "names.json"] {
        let path = repo.path(API_CACHE).join(file);
        assert!(path.is_file(), "no {}", path.display());
    }
}

// behavior-graph-builder-dotnet: A second worktree of the sample keeps its own cache, and its first pass is a cold pass
#[test]
fn a_new_worktree_starts_with_a_cold_pass() {
    let repo = sample();
    api_pass(&repo);
    let second = repo.beside("second-worktree");
    repo.git(&[
        "worktree",
        "add",
        "--quiet",
        second.to_str().unwrap(),
        "-b",
        "second",
    ]);
    std::fs::create_dir_all(second.join(".config")).unwrap();
    std::fs::copy(
        repo.path(".config/dotnet-tools.json"),
        second.join(".config/dotnet-tools.json"),
    )
    .unwrap();
    let env = dotnet_folders(&feed().shared);
    let config = repo.beside("tool-feed.config");
    dotnet(
        &second,
        &["tool", "restore", "--configfile", config.to_str().unwrap()],
        &env,
    )
    .expect_status(0);
    dotnet(&second, &["restore", "Payouts.sln", "-maxcpucount:4"], &env).expect_status(0);

    let root = second.display().to_string();
    let cache = format!("{API_CACHE}/");
    let output = dotnet(
        &second,
        &[
            COMMAND,
            "--root",
            &root,
            "--profile",
            API_PROFILE,
            "--profile",
            API_TEST_KINDS,
            "--area",
            "api",
            "--project-file",
            PROJECT_FILE,
            "--cache",
            &cache,
        ],
        &env,
    );
    output.expect_status(0);
    expect_full_pass(&output);
    assert!(second.join(API_CACHE).join("meta.json").is_file());
}

// behavior-graph-builder-dotnet: A second run with a cache is a warm pass
#[test]
fn a_second_run_is_a_warm_pass() {
    let repo = sample();
    api_pass(&repo);
    bound_in_warm_pass(&api_pass(&repo));
}

// behavior-graph-builder-dotnet: A run with no cache takes a full pass
#[test]
fn a_run_with_no_cache_takes_a_full_pass() {
    expect_full_pass(&api_pass(&sample()));
}

// behavior-graph-builder-dotnet: After an edit inside a body a warm pass binds the edited file alone
#[test]
fn an_edit_inside_a_body_binds_one_file() {
    assert_eq!(bound_after(&sample(), edit_inside_a_body), 1);
}

// behavior-graph-builder-dotnet: After an edit of a declaration it also binds the files that mention a changed name
#[test]
fn an_edit_of_a_declaration_binds_the_files_that_mention_the_name() {
    let repo = sample_with_files(&TALLY_FILES);
    assert_eq!(bound_after(&repo, rename_the_tally_method), 2);
}

// behavior-graph-builder-dotnet: After a change of a base type it also binds the files that mention a member name of either base type
#[test]
fn a_change_of_a_base_type_binds_the_files_that_mention_a_member_of_either() {
    let repo = sample_with_files(&BASE_TYPE_FILES);
    let bound = bound_after(&repo, change_the_base_type);
    // The edited file and two users of each base type; the file that declares both bases may count.
    assert!((5..=6).contains(&bound), "{bound} files bound");
}

// behavior-graph-builder-dotnet: After a file is added it binds the new file and the files that mention its names
#[test]
fn an_added_file_binds_itself_and_the_files_that_mention_its_names() {
    let repo = sample_with_files(&[BOARD_USER]);
    assert_eq!(bound_after(&repo, add_the_board), 2);
}

// behavior-graph-builder-dotnet: An added file runs the project evaluation again and nothing else of MSBuild
#[test]
fn an_added_file_runs_only_the_project_evaluation() {
    let repo = sample();
    let marker = "msbuild-targets-ran.txt";
    // A design-time build runs these targets, and an evaluation alone runs none.
    repo.replace(
        "Api.csproj",
        "</Project>",
        &format!(
            "  <Target Name=\"RecordTargetRun\" BeforeTargets=\"ResolveAssemblyReferences;CoreCompile\">\n    <WriteLinesToFile File=\"$(MSBuildProjectDirectory)/{marker}\" Lines=\"ran\" />\n  </Target>\n\n</Project>"
        ),
    );
    api_pass(&repo);
    assert!(
        repo.path(marker).is_file(),
        "the first pass ran no target, so the marker shows nothing"
    );
    repo.remove(marker);
    add_the_board(&repo);
    let output = api_pass(&repo);
    bound_in_warm_pass(&output);
    assert!(msbuild_ran(&output), "{}", output.stderr);
    assert!(!repo.path(marker).exists(), "a target of MSBuild ran");
}

// behavior-graph-builder-dotnet: After a file is deleted it binds the files that mention its names, and MSBuild does not run
#[test]
fn a_deleted_file_binds_the_files_that_mention_its_names_without_msbuild() {
    let repo = sample_with_files(&[(ADDED, ADDED_TEXT), BOARD_USER]);
    api_pass(&repo);
    delete_the_board(&repo);
    let output = api_pass(&repo);
    assert_eq!(bound_in_warm_pass(&output), 1);
    assert!(!msbuild_ran(&output), "{}", output.stderr);
}

// behavior-graph-builder-dotnet: A change of a project file of the solution takes a full pass
#[test]
fn a_change_of_a_project_file_takes_a_full_pass() {
    expect_full_pass_after(&sample(), |repo| {
        repo.replace(
            "Api.csproj",
            "<Nullable>enable</Nullable>",
            "<Nullable>enable</Nullable>\n    <NoWarn>CS0618</NoWarn>",
        );
    });
}

// behavior-graph-builder-dotnet: A change of an implicit conversion takes a full pass
#[test]
fn a_change_of_an_implicit_conversion_takes_a_full_pass() {
    let repo = sample_with_files(&[(
        "Common/MinorUnits.cs",
        "public readonly record struct MinorUnits(long Value)\n{\n    public static implicit operator decimal(MinorUnits units) => units.Value;\n}\n",
    )]);
    expect_full_pass_after(&repo, |repo| {
        repo.replace(
            "Common/MinorUnits.cs",
            "operator decimal",
            "operator double",
        );
    });
}

// behavior-graph-builder-dotnet: A change of an operator takes a full pass
#[test]
fn a_change_of_an_operator_takes_a_full_pass() {
    let repo = sample_with_files(&[(
        "Common/MinorUnits.cs",
        "public readonly record struct MinorUnits(long Value)\n{\n    public static MinorUnits operator +(MinorUnits left, int right) => new(left.Value + right);\n}\n",
    )]);
    expect_full_pass_after(&repo, |repo| {
        repo.replace("Common/MinorUnits.cs", "int right", "long right");
    });
}

// behavior-graph-builder-dotnet: A change of a global using takes a full pass
#[test]
fn a_change_of_a_global_using_takes_a_full_pass() {
    let repo = sample_with_files(&[("Common/GlobalNames.cs", "global using System.Text;\n")]);
    expect_full_pass_after(&repo, |repo| {
        repo.replace(
            "Common/GlobalNames.cs",
            "System.Text",
            "System.Globalization",
        );
    });
}

// behavior-graph-builder-dotnet: An edit of a kind's `match` changes the units of the next warm pass
#[test]
fn an_edit_of_a_match_changes_the_units_of_a_warm_pass() {
    let repo = sample();
    let kind_of_policy = |output: &Output| {
        entries(&output.json(), "units")
            .iter()
            .find(|unit| unit["name"] == "Payouts/ApprovalPolicy")
            .map(|unit| text(unit, "kind").to_string())
    };
    assert_eq!(kind_of_policy(&api_pass(&repo)).as_deref(), Some("policy"));
    change_the_match_of_the_policy_kind(&repo);
    let output = api_pass(&repo);
    bound_in_warm_pass(&output);
    assert_eq!(kind_of_policy(&output).as_deref(), Some("slice"));
}

// behavior-graph-builder-dotnet: A warm pass after each of these edits prints the same `graph-1` document as a cold pass over the same tree
#[test]
fn warm_equals_cold_after_an_edit_inside_a_body() {
    expect_warm_equals_cold(&sample(), api_pass, API_CACHE, edit_inside_a_body);
}

// behavior-graph-builder-dotnet: A warm pass after each of these edits prints the same `graph-1` document as a cold pass over the same tree
#[test]
fn warm_equals_cold_after_an_edit_of_a_declaration() {
    let repo = sample_with_files(&TALLY_FILES);
    expect_warm_equals_cold(&repo, api_pass, API_CACHE, rename_the_tally_method);
}

// behavior-graph-builder-dotnet: A warm pass after each of these edits prints the same `graph-1` document as a cold pass over the same tree
#[test]
fn warm_equals_cold_after_a_change_of_a_base_type() {
    let repo = sample_with_files(&BASE_TYPE_FILES);
    repo.write(
        "Common/DailyReader.cs",
        "public static class DailyReader\n{\n    public static int Read() => new DailyTally().SettledTotal();\n}\n",
    );
    expect_warm_equals_cold(&repo, api_pass, API_CACHE, change_the_base_type);
}

// behavior-graph-builder-dotnet: A warm pass after each of these edits prints the same `graph-1` document as a cold pass over the same tree
#[test]
fn warm_equals_cold_after_an_added_file() {
    let repo = sample_with_files(&[BOARD_USER]);
    expect_warm_equals_cold(&repo, api_pass, API_CACHE, add_the_board);
}

// behavior-graph-builder-dotnet: A warm pass after each of these edits prints the same `graph-1` document as a cold pass over the same tree
#[test]
fn warm_equals_cold_after_a_deleted_file() {
    let repo = sample_with_files(&[(ADDED, ADDED_TEXT), BOARD_USER]);
    expect_warm_equals_cold(&repo, api_pass, API_CACHE, delete_the_board);
}

// behavior-graph-builder-dotnet: A warm pass after each of these edits prints the same `graph-1` document as a cold pass over the same tree
#[test]
fn warm_equals_cold_after_an_edit_of_a_match() {
    expect_warm_equals_cold(
        &sample(),
        api_pass,
        API_CACHE,
        change_the_match_of_the_policy_kind,
    );
}

// behavior-graph-builder-dotnet: A change of `obj/project.assets.json` after a restore takes a full pass
#[test]
fn a_change_of_the_assets_file_takes_a_full_pass() {
    expect_full_pass_after(&sample(), |repo| {
        repo.append("obj/project.assets.json", "\n");
    });
}

// behavior-graph-builder-dotnet: A change of `Directory.Build.props` takes a full pass
#[test]
fn an_edit_of_directory_build_props_takes_a_full_pass() {
    let repo = sample_with_files(&[("Directory.Build.props", "<Project>\n</Project>\n")]);
    expect_full_pass_after(&repo, |repo| {
        repo.replace(
            "Directory.Build.props",
            "</Project>",
            "  <PropertyGroup>\n    <TreatWarningsAsErrors>false</TreatWarningsAsErrors>\n  </PropertyGroup>\n</Project>",
        );
    });
}

// behavior-graph-builder-dotnet: A change of `Directory.Build.props` takes a full pass
#[test]
fn a_new_directory_build_props_takes_a_full_pass() {
    expect_full_pass_after(&sample(), |repo| {
        repo.write("Directory.Build.props", "<Project>\n</Project>\n");
    });
}

// behavior-graph-builder-dotnet: An edit of a `[[fact]]`, `[[need]]` or `[[resource]]` entry takes a full pass
#[test]
fn an_edit_of_a_fact_entry_takes_a_full_pass() {
    expect_full_pass_after(&sample(), |repo| {
        repo.replace(
            API_PROFILE,
            "columns = { api = \"callee\" }",
            "columns = { called = \"callee\" }",
        );
    });
}

// behavior-graph-builder-dotnet: An edit of a `[[fact]]`, `[[need]]` or `[[resource]]` entry takes a full pass
#[test]
fn an_edit_of_a_need_entry_takes_a_full_pass() {
    let repo = sample();
    repo.append(
        API_PROFILE,
        "\n[[need]]\nname = \"sitemap\"\nreceiver = \"System.Net.Http.HttpClient\"\ncomponent = \"website\"\n",
    );
    expect_full_pass_after(&repo, |repo| {
        repo.replace(
            API_PROFILE,
            "component = \"website\"",
            "component = \"worker\"",
        );
    });
}

// behavior-graph-builder-dotnet: An edit of a `[[fact]]`, `[[need]]` or `[[resource]]` entry takes a full pass
#[test]
fn an_edit_of_a_resource_entry_takes_a_full_pass() {
    let repo = sample();
    repo.append(
        API_PROFILE,
        "\n[[resource]]\nkind = \"setting\"\nedge = \"uses\"\nselect = [{ call = { receiver = [\"Microsoft.Extensions.Configuration.IConfiguration\"], method = [\"GetValue\"] } }]\nname = \"argument_text:0\"\n",
    );
    expect_full_pass_after(&repo, |repo| {
        repo.replace(API_PROFILE, "edge = \"uses\"", "edge = \"defines\"");
    });
}

// behavior-graph-builder-dotnet: A change of the builder's version or of the .NET SDK takes a full pass
#[test]
fn another_version_of_the_builder_takes_a_full_pass() {
    let feed = feed();
    let repo = sample();
    api_pass(&repo);
    let version = format!("{}.1", feed.version);
    let folder = packed_project(BUILDER, &version, PackPackages::Machine);
    repo.replace(".config/dotnet-tools.json", &feed.version, &version);
    let config = tool_feed_config(&repo, &folder);
    dotnet(
        repo.root(),
        &["tool", "restore", "--configfile", config.to_str().unwrap()],
        &dotnet_folders(&feed.shared),
    )
    .expect_status(0);
    expect_full_pass(&api_pass(&repo));
}

// behavior-graph-builder-dotnet: A change of the builder's version or of the .NET SDK takes a full pass
#[test]
fn another_sdk_takes_a_full_pass() {
    let repo = sample();
    api_pass(&repo);
    let asked = dotnet(repo.root(), &["--version"], &dotnet_folders(&feed().shared));
    asked.expect_status(0);
    let sdk = asked.stdout.trim();
    // A second SDK cannot be counted on, so the cache is made to name one that is not here.
    let meta = format!("{API_CACHE}/meta.json");
    repo.replace(&meta, sdk, "0.0.1");
    expect_full_pass(&api_pass(&repo));
}

// behavior-graph-builder-dotnet: A cache that the builder cannot read takes a full pass
#[test]
fn a_cache_that_is_no_json_takes_a_full_pass() {
    expect_full_pass_after(&sample(), |repo| {
        for file in ["meta.json", "compile.json", "files.json", "names.json"] {
            repo.write(&format!("{API_CACHE}/{file}"), "not a cache");
        }
    });
}

// behavior-graph-builder-dotnet: A cache that the builder cannot read takes a full pass
#[test]
fn a_cache_with_one_cut_file_takes_a_full_pass() {
    expect_full_pass_after(&sample(), |repo| {
        repo.write(&format!("{API_CACHE}/files.json"), "{\"");
    });
}

// behavior-graph-builder-dotnet: After an edit that moves the lines of a file of another area, a warm pass binds again the files of its area that reference code in that file
#[test]
fn a_move_of_lines_in_another_area_binds_the_files_that_reference_them() {
    let repo = sample();
    worker_pass(&repo);
    move_the_schedule_down(&repo);
    // `worker/Program.cs` is the one file of `worker` that references the schedule.
    assert_eq!(bound_in_warm_pass(&worker_pass(&repo)), 1);
}

// behavior-graph-builder-dotnet: After such an edit, a warm pass gives the same `to_line` as a cold pass
#[test]
fn a_warm_pass_gives_the_to_line_of_a_cold_pass() {
    let repo = sample();
    expect_warm_equals_cold(
        &repo,
        worker_pass,
        ".azimuth/graph/worker",
        move_the_schedule_down,
    );
}

// Needs and landing addresses

/// Code and tests that the needs read, laid over the sample.
const NEEDS_SAMPLE: &str = "tests/fixtures/graph-dotnet-needs";

const CALLS: &str = "Client/Calls.cs";
const SERVER_CALLS: &str = "Backend/ServerCalls.cs";
const NEEDS_TESTS: &str = "tests/Api.Tests/NeedsTests.cs";

/// The entries in the order of the profile, because the first that matches a call decides.
const NEEDS: &str = r#"
[[need]]
name = "bank"
client = "bank"
component = "worker"

[[need]]
name = "sitemap"
base = "WebsiteUrl"
component = "worker"

[[need]]
name = "ledger-host"
host = "ledger.internal"
component = "worker"

[[need]]
name = "twin-first"
receiver = "Payouts.Api.Client.Twin"
component = "worker"

[[need]]
name = "twin-second"
receiver = "Payouts.Api.Client.Twin"
component = "api"

[[need]]
name = "fetch"
function = "Fetch"
verb = "GET"
component = "api"

[[need]]
name = "http"
receiver = "System.Net.Http.HttpClient"
component = "api"

[[need]]
name = "wire"
receiver = "Payouts.Api.Client.Wire"
methods = ["Get"]
component = "api"

[[need]]
name = "browser-beacon"
receiver = "Payouts.Api.Client.Beacon"
from_side = "browser"
component = "api"

[[need]]
name = "grpc"
kind = "grpc"
receiver = "Payouts.Api.Client.Grpc"
component = "api"

[[need]]
name = "dispatch"
receiver = "Payouts.Api.Client.Dispatcher"
methods = ["Dispatch"]
verb = "POST"
component = "api"

[[need]]
name = "forward"
receiver = "Payouts.Api.Client.Dispatcher"
methods = ["Forward"]
component = "api"

[[need]]
name = "routed"
receiver = "Payouts.Api.Client.Routed"
route_argument = 1
component = "api"

[[need]]
name = "custom"
receiver = "Payouts.Api.Client.Custom"
verb_argument = 0
route_argument = 1
component = "api"

[[need]]
name = "chain"
receiver = "Payouts.Api.Client.Chain"
methods = ["Uri"]
verb_call = "Method"
component = "api"

[[need]]
name = "page-opens"
receiver = "Payouts.Api.Client.Page"
methods = ["GotoAsync"]
verb = "GET"
component = "worker"

[[need]]
name = "page-path"
receiver = "Payouts.Api.Client.Page"
methods = ["WaitForPathAsync"]
verb = "GET"
component = "worker"

[[need]]
name = "page-glob"
receiver = "Payouts.Api.Client.Page"
methods = ["WaitForURLAsync"]
verb = "GET"
address = "glob"
component = "worker"

[[need]]
name = "page-regex"
receiver = "Payouts.Api.Client.Page"
methods = ["ToHaveURLAsync"]
verb = "GET"
address = "regex"
component = "worker"
"#;

/// The sample of `api` with the calls of `NEEDS_SAMPLE` and the `[[need]]` entries that read them.
/// The client code has two kinds, one of each side.
fn needs_sample() -> Repo {
    let repo = sample_of_api();
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join(NEEDS_SAMPLE),
        repo.root(),
    );
    repo.replace(
        REPOSITORY_FILE,
        "\"Harnesses\", ",
        "\"Harnesses\", \"Client\", \"Backend\", ",
    );
    repo.replace(
        API_PROFILE,
        "[builder]",
        "link_kinds = [\"grpc\"]\n\n[builder]",
    );
    let sided: String = [("Client", "browser"), ("Backend", "server")]
        .iter()
        .map(|(folder, side)| {
            format!(
                "[[kind]]\nname = \"{side}-code\"\nrole = \"shared\"\nside = \"{side}\"\nmatch = {{ path = \"{folder}/{{Name}}.cs\" }}\nunit_name = \"{side}/{{type}}\"\n\n"
            )
        })
        .collect();
    repo.replace(
        API_PROFILE,
        "[[kind]]\nname = \"start-up\"",
        &format!("{sided}[[kind]]\nname = \"start-up\""),
    );
    repo.append(API_PROFILE, NEEDS);
    repo
}

/// The facts of the unchanged needs sample.
fn needs_facts() -> &'static Value {
    static DOCUMENT: OnceLock<Value> = OnceLock::new();
    DOCUMENT.get_or_init(|| document(&needs_sample(), &FACTS))
}

fn line_in_needs_sample(file: &str, needle: &str) -> u64 {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(NEEDS_SAMPLE)
        .join(file);
    let text = std::fs::read_to_string(&path).unwrap();
    let at = text.lines().position(|line| line.contains(needle));
    at.unwrap_or_else(|| panic!("{file} has no line with {needle:?}")) as u64 + 1
}

/// The entries of a list that stand at the line with the text.
fn at_line<'a>(list: &str, file: &str, needle: &str) -> Vec<&'a Value> {
    let line = line_in_needs_sample(file, needle);
    of_area(needs_facts(), list, "api")
        .into_iter()
        .filter(|entry| entry["file"] == file && entry["line"] == line)
        .collect()
}

fn needs_at(file: &str, needle: &str) -> Vec<&'static str> {
    at_line("needs", file, needle)
        .into_iter()
        .map(|need| text(need, "address"))
        .collect()
}

fn expect_need(needle: &str, address: &str) {
    assert_eq!(
        needs_at(CALLS, needle),
        [address],
        "the needs at {needle:?}: {:#}",
        needs_facts()["needs"]
    );
}

fn expect_no_need(file: &str, needle: &str) {
    assert!(
        needs_at(file, needle).is_empty(),
        "needs at {needle:?}: {:?}",
        needs_at(file, needle)
    );
}

/// The one unread call at the line, which names the entry that picked it out.
fn expect_unread(file: &str, needle: &str, finder: &str) {
    let found = at_line("unread", file, needle);
    assert_eq!(
        found.len(),
        1,
        "unread calls at {needle:?}: {:#}",
        needs_facts()["unread"]
    );
    assert_eq!(found[0]["finder"], finder, "{found:#?}");
}

/// The entry of `tests` whose lines hold the line with the text.
fn needs_test(needle: &str) -> &'static Value {
    let line = line_in_needs_sample(NEEDS_TESTS, needle);
    let found: Vec<&Value> = of_area(needs_facts(), "tests", "api")
        .into_iter()
        .filter(|test| {
            test["file"] == NEEDS_TESTS
                && test["first_line"].as_u64() <= Some(line)
                && test["last_line"].as_u64() >= Some(line)
        })
        .collect();
    assert_eq!(found.len(), 1, "tests that hold line {line}: {found:#?}");
    found[0]
}

fn needs_of_test(needle: &str) -> BTreeSet<&'static str> {
    entries(needs_test(needle), "needs")
        .iter()
        .map(|address| address.as_str().unwrap())
        .collect()
}

fn expect_needs_of_test(needle: &str, expected: &[&str]) {
    assert_eq!(
        needs_of_test(needle),
        expected.iter().copied().collect(),
        "{:#}",
        needs_test(needle)
    );
}

// behavior-graph-builder-dotnet: A `GetAsync` call of `HttpClient` that a `[[need]]` entry picks out gives a need with the component, the method and the path
#[test]
fn a_get_of_an_http_client_is_a_need() {
    expect_need("\"/api/read\"", "api: GET /api/read");
    let need = at_line("needs", CALLS, "\"/api/read\"")[0];
    assert_eq!(need["unit"], "browser/Calls", "{need:#}");
}

// behavior-graph-builder-dotnet: An entry with `receiver` picks out calls on that type
#[test]
fn an_entry_picks_calls_by_their_receiver() {
    expect_need("\"/api/wired\"", "api: GET /api/wired");
}

// behavior-graph-builder-dotnet: An entry with `function` picks out calls of that function
#[test]
fn an_entry_picks_calls_by_the_function() {
    expect_need("\"/api/function\"", "api: GET /api/function");
}

// behavior-graph-builder-dotnet: An entry with `client`, such as `bank`, picks out calls on `factory.CreateClient("bank")`
#[test]
fn an_entry_picks_calls_by_the_client_name() {
    expect_need("\"/api/transfers\"", "worker: GET /api/transfers");
}

// behavior-graph-builder-dotnet: An entry with `client`, such as `bank`, picks out calls on `factory.CreateClient("bank")`
#[test]
fn a_client_kept_in_a_variable_keeps_its_name() {
    expect_need("\"/api/held-transfers\"", "worker: GET /api/held-transfers");
}

// behavior-graph-builder-dotnet: An entry with `base` picks out calls whose path is joined to that base, as in `new Uri(WebsiteUrl, "sitemap.xml")`
#[test]
fn an_entry_picks_calls_by_the_base() {
    expect_need("sitemap.xml", "worker: GET /sitemap.xml");
}

// behavior-graph-builder-dotnet: An entry with `host` picks out calls to that host
#[test]
fn an_entry_picks_calls_by_the_host() {
    expect_need("ledger.internal", "worker: GET /api/entries");
}

// behavior-graph-builder-dotnet: With `methods` an entry picks out only those methods of the receiver
#[test]
fn methods_limits_what_an_entry_picks() {
    expect_need("\"/api/wired\"", "api: GET /api/wired");
    expect_no_need(CALLS, "\"/api/wired-post\"");
}

// behavior-graph-builder-dotnet: With `from_side` an entry picks out only calls in units of that side
#[test]
fn from_side_limits_the_calls_to_units_of_the_side() {
    expect_need("\"/api/beacon\"", "api: GET /api/beacon");
    expect_no_need(SERVER_CALLS, "server-beacon");
}

// behavior-graph-builder-dotnet: A need carries the `kind` of its entry, and `route` where the entry declares none
#[test]
fn a_need_has_the_kind_of_its_entry() {
    let found = at_line("needs", CALLS, "payouts.v1.Payouts/Approve");
    assert_eq!(found.len(), 1, "{:#}", needs_facts()["needs"]);
    assert_eq!(found[0]["kind"], "grpc", "{found:#?}");
}

// behavior-graph-builder-dotnet: A need carries the `kind` of its entry, and `route` where the entry declares none
#[test]
fn a_need_of_an_entry_without_a_kind_is_a_route() {
    let found = at_line("needs", CALLS, "\"/api/read\"");
    assert_eq!(found.len(), 1, "{:#}", needs_facts()["needs"]);
    assert_eq!(found[0]["kind"], "route", "{found:#?}");
}

// behavior-graph-builder-dotnet: A call that names no method takes the `verb` of the entry
#[test]
fn a_call_that_names_no_method_takes_the_verb() {
    expect_need("\"/api/dispatched\"", "api: POST /api/dispatched");
}

// behavior-graph-builder-dotnet: A call that names no method, under an entry with no `verb`, gives no need
#[test]
fn a_call_with_no_method_and_no_verb_gives_no_need() {
    expect_need("\"/api/dispatched\"", "api: POST /api/dispatched");
    expect_no_need(CALLS, "\"/api/forwarded\"");
}

// behavior-graph-builder-dotnet: With `route_argument` the path is read from the argument at that position
#[test]
fn route_argument_names_the_argument_of_the_path() {
    expect_need("\"/api/routed\"", "api: GET /api/routed");
}

// behavior-graph-builder-dotnet: With `verb_argument` the method is read from the argument at that position
#[test]
fn verb_argument_reads_an_http_method() {
    expect_need("\"/api/custom\"", "api: POST /api/custom");
}

// behavior-graph-builder-dotnet: With `verb_argument` the method is read from the argument at that position
#[test]
fn verb_argument_reads_a_text() {
    expect_need("/api/custom-removed", "api: DELETE /api/custom-removed");
}

// behavior-graph-builder-dotnet: With `verb_call` the method is read from the named call in the same chain
#[test]
fn verb_call_reads_the_method_of_the_chain() {
    expect_need("\"/api/chained\"", "api: PUT /api/chained");
}

// behavior-graph-builder-dotnet: Where two entries match one call, the need has the component of the first declared one
#[test]
fn the_first_declared_entry_decides() {
    expect_need("\"/api/twin\"", "worker: GET /api/twin");
}

// behavior-graph-builder-dotnet: A call that no entry matches gives no need
#[test]
fn a_call_that_no_entry_matches_gives_no_need() {
    expect_need("\"/api/wired\"", "api: GET /api/wired");
    expect_no_need(CALLS, "\"/api/unlisted\"");
}

// behavior-graph-builder-dotnet: A segment of an interpolated path that holds a hole keeps its fixed text in the need's address
#[test]
fn a_segment_with_a_hole_keeps_its_fixed_text() {
    expect_need("export-{month}", "api: GET /api/payouts/export-{month}.csv");
}

// behavior-graph-builder-dotnet: `$"/api/payouts/{id}"` gives a need with the hole `{id}`
#[test]
fn a_hole_of_one_variable_has_its_name() {
    expect_need("\"/api/payouts/{id}\"", "api: GET /api/payouts/{id}");
}

// behavior-graph-builder-dotnet: A hole that an expression other than one variable fills is written `{}`
#[test]
fn a_hole_of_another_expression_has_no_name() {
    expect_need("{holder.Id}", "api: GET /api/payouts/{}/history");
}

// behavior-graph-builder-dotnet: A helper whose path parameter goes straight into the call gives the need of the path that its caller passes
#[test]
fn a_helper_gives_the_need_of_its_caller() {
    expect_needs_of_test("await Open(", &["api: GET /api/helped"]);
}

// behavior-graph-builder-dotnet: A call inside a loop gives no need
#[test]
fn a_call_in_a_loop_gives_no_need() {
    expect_need("\"/api/read\"", "api: GET /api/read");
    expect_no_need(CALLS, "/api/looped/");
}

// behavior-graph-builder-dotnet: A call inside a loop gives no need
#[test]
fn a_call_in_a_loop_is_unread() {
    expect_unread(CALLS, "/api/looped/", "http");
}

// behavior-graph-builder-dotnet: A landing call of an entry gives a need, as a page that the test opens does
#[test]
fn a_landing_call_is_a_need_as_an_opened_page_is() {
    expect_needs_of_test(
        "\"**/payouts/42\"",
        &["worker: GET /payouts", "worker: GET /payouts/42"],
    );
}

// behavior-graph-builder-dotnet: A click whose test states no landing address gives no need
#[test]
fn a_click_with_no_stated_address_adds_no_need() {
    expect_needs_of_test("\"text=Raise\"", &["worker: GET /limits"]);
}

// behavior-graph-builder-dotnet: With `address = "path"`, the default, the builder reads the argument as a path
#[test]
fn a_landing_path_is_read_as_it_is() {
    expect_needs_of_test("\"/payouts/44\"", &["worker: GET /payouts/44"]);
}

// behavior-graph-builder-dotnet: With `address = "glob"` it reads the path without a leading `**`, the query and the fragment
#[test]
fn a_glob_loses_its_stars_query_and_fragment() {
    expect_needs_of_test("\"**/payouts/45", &["worker: GET /payouts/45"]);
}

// behavior-graph-builder-dotnet: With `address = "regex"` it reads a pattern that is a plain path
#[test]
fn a_regex_that_is_a_plain_path_is_read() {
    expect_needs_of_test("\"/payouts/43\"", &["worker: GET /payouts/43"]);
}

// behavior-graph-builder-dotnet: With `address = "regex"` it reads a pattern that is a plain path
#[test]
fn a_regex_that_is_no_plain_path_is_unread() {
    expect_needs_of_test(r#"@"/batches/"#, &["worker: GET /batches"]);
    expect_unread(NEEDS_TESTS, r#"@"/batches/"#, "page-regex");
}

// behavior-graph-builder-dotnet: A landing call whose pattern names only part of a path gives no need
#[test]
fn a_part_of_a_path_gives_no_need() {
    expect_needs_of_test("\"**/refunds/**\"", &["worker: GET /refunds"]);
}

// behavior-graph-builder-dotnet: A landing call whose pattern names only part of a path gives no need
#[test]
fn a_part_of_a_path_is_unread() {
    expect_unread(NEEDS_TESTS, "\"**/refunds/**\"", "page-glob");
}

// behavior-graph-builder-dotnet: The builder reads a landing call of a test library only through a `[[need]]` entry of the profile
#[test]
fn a_landing_call_with_no_entry_is_not_read() {
    expect_needs_of_test("/other-library", &["worker: GET /reports"]);
}

// behavior-graph-builder-dotnet: An assertion on the text of the page's address in the test's own code gives no need
#[test]
fn an_assertion_on_the_address_gives_no_need() {
    expect_needs_of_test("Assert.EndsWith", &["worker: GET /archive"]);
}

// behavior-graph-builder-dotnet: `azimuth structure facts` prints each call that the builder could not read, with the reason
#[test]
fn facts_print_an_unread_call_with_its_reason() {
    let found = at_line("unread", CALLS, "PAYOUTS_ROUTE");
    assert_eq!(found.len(), 1, "{:#}", needs_facts()["unread"]);
    assert_eq!(found[0]["unit"], "browser/Calls", "{found:#?}");
    assert!(!text(found[0], "reason").is_empty(), "{found:#?}");
}

// behavior-graph-builder-dotnet: A call that an entry picks out and whose route the builder cannot read is listed under `unread`, with the entry's name
#[test]
fn an_unread_route_names_its_entry() {
    expect_unread(CALLS, "PAYOUTS_ROUTE", "http");
}

const SHORT_CALL: &str = "Client/Uploads.cs";
const SHORT_TEST: &str = "tests/Api.Tests/UploadTests.cs";

/// The needs sample with one call of `api` and one of a test that pass no argument where their
/// entry states the path, in files of their own.
fn short_call_sample() -> Repo {
    let repo = needs_sample();
    repo.write(
        SHORT_CALL,
        r#"namespace Payouts.Api.Client;

public sealed class Uploader
{
    public void Send(string tag, string path = "/api/uploads") { }
}

public static class Uploads
{
    public static void Start(Uploader uploader)
    {
        uploader.Send("/receipt");
    }
}
"#,
    );
    repo.write(
        SHORT_TEST,
        r#"using Payouts.Api.Client;
using Xunit;

namespace Payouts.Api.Tests;

public sealed class UploadTests
{
    [Fact]
    public void UploadsAReceipt()
    {
        new Uploader().Send("/receipt");
    }
}
"#,
    );
    repo.append(
        API_PROFILE,
        r#"
[[need]]
name = "upload"
receiver = "Payouts.Api.Client.Uploader"
route_argument = 1
verb = "POST"
component = "api"
"#,
    );
    repo
}

fn short_call_facts() -> &'static Value {
    static DOCUMENT: OnceLock<Value> = OnceLock::new();
    DOCUMENT.get_or_init(|| document(&short_call_sample(), &FACTS))
}

// behavior-graph-builder-dotnet: A call that an entry picks out and whose route the builder cannot read is listed under `unread`, with the entry's name
#[test]
fn a_call_with_no_argument_for_the_route_is_unread() {
    let found: Vec<(&str, &str)> = of_area(short_call_facts(), "unread", "api")
        .into_iter()
        .filter(|call| call["file"] == SHORT_CALL)
        .map(|call| (text(call, "file"), text(call, "finder")))
        .collect();
    assert_eq!(
        found,
        [(SHORT_CALL, "upload")],
        "{:#}",
        short_call_facts()["unread"]
    );
}

// behavior-graph-builder-dotnet: A call of a test whose route the builder cannot read is also in the `unread` of the test's entry of `tests`
#[test]
fn a_test_call_with_no_argument_for_the_route_is_in_its_entry() {
    let found: Vec<&Value> = of_area(short_call_facts(), "tests", "api")
        .into_iter()
        .filter(|test| test["file"] == SHORT_TEST)
        .collect();
    assert_eq!(found.len(), 1, "{found:#?}");
    let lines: Vec<&Value> = entries(found[0], "unread")
        .iter()
        .map(|call| &call["file"])
        .collect();
    assert_eq!(lines, [SHORT_TEST], "{:#}", found[0]);
}

// behavior-graph-builder-dotnet: A request that no entry picks out, such as one through a `Socket`, is not listed under `unread`
#[test]
fn a_socket_call_is_not_listed_as_unread() {
    expect_unread(CALLS, "PAYOUTS_ROUTE", "http");
    let found = at_line("unread", CALLS, "socket.Send");
    assert!(found.is_empty(), "{found:#?}");
}

// behavior-graph-builder-dotnet: `PostAsJsonAsync` gives a need with POST, by the name of the called method
#[test]
fn post_as_json_names_post() {
    expect_need("\"/api/posted\"", "api: POST /api/posted");
}

// behavior-graph-builder-dotnet: `GetFromJsonAsync` gives a need with GET
#[test]
fn get_from_json_names_get() {
    expect_need("\"/api/fetched-json\"", "api: GET /api/fetched-json");
}

// behavior-graph-builder-dotnet: A call of `SendAsync` under an entry with no `verb` is unread
#[test]
fn send_async_with_no_verb_is_unread() {
    expect_unread(CALLS, "SendAsync(message)", "http");
}

// behavior-graph-builder-dotnet: A need names under `finder` the `[[need]]` entry that picked out its call
#[test]
fn a_need_names_its_finder() {
    let found = at_line("needs", CALLS, "\"/api/transfers\"");
    assert_eq!(found.len(), 1, "{:#}", needs_facts()["needs"]);
    assert_eq!(found[0]["finder"], "bank", "{found:#?}");
}

// behavior-graph-builder-dotnet: The need of a call that a test makes is also in the test's entry of `tests`
#[test]
fn a_need_of_a_test_is_in_its_entry() {
    expect_needs_of_test("\"/api/tested\"", &["api: GET /api/tested"]);
    assert_eq!(
        needs_at(NEEDS_TESTS, "\"/api/tested\""),
        ["api: GET /api/tested"]
    );
}

// behavior-graph-builder-dotnet: A call of a test whose route the builder cannot read is also in the `unread` of the test's entry of `tests`
#[test]
fn an_unread_call_of_a_test_is_in_its_entry() {
    let found = entries(needs_test("TESTED_ROUTE"), "unread");
    let expected = json!({
        "file": NEEDS_TESTS,
        "line": line_in_needs_sample(NEEDS_TESTS, "TESTED_ROUTE"),
    });
    assert_eq!(found, [expected]);
}

// The builder in the release

const PACKAGE_ID: &str = "Azimuth.Graph.DotNet";

/// The file with this name in the package that the feed was packed with, because a person receives
/// the package and only `dotnet pack` decides what goes into it.
fn package_file(name: &str) -> String {
    let output = Command::new("unzip")
        .arg("-p")
        .arg(package())
        .arg(name)
        .output()
        .expect("unzip can be started");
    assert!(
        output.status.success(),
        "{name} is not in {}: {}",
        package().display(),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn package() -> PathBuf {
    let feed = feed();
    feed.folder
        .join(format!("{PACKAGE_ID}.{}.nupkg", feed.version))
}

fn package_entries() -> Vec<String> {
    let output = Command::new("unzip")
        .arg("-Z1")
        .arg(package())
        .output()
        .expect("unzip can be started");
    assert!(
        output.status.success(),
        "{} cannot be listed",
        package().display()
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

fn nuspec() -> String {
    package_file(&format!("{PACKAGE_ID}.nuspec"))
}

fn element(xml: &str, name: &str) -> Option<String> {
    let start = xml.find(&format!("<{name}"))?;
    let after_tag = start + xml[start..].find('>')? + 1;
    let end = after_tag + xml[after_tag..].find(&format!("</{name}>"))?;
    Some(xml[after_tag..end].trim().to_string())
}

fn opening_tag(xml: &str, name: &str) -> String {
    let start = xml
        .find(&format!("<{name} "))
        .unwrap_or_else(|| panic!("no element {name}:\n{xml}"));
    let end = start + xml[start..].find('>').unwrap();
    xml[start..=end].to_string()
}

// behavior-graph-builder-dotnet: The builder packs as the dotnet tool `Azimuth.Graph.DotNet` with the command `azimuth-graph-dotnet`
#[test]
fn the_package_is_the_dotnet_tool_azimuth_graph_dotnet() {
    let spec = nuspec();
    assert_eq!(element(&spec, "id").as_deref(), Some(PACKAGE_ID), "{spec}");
    assert!(
        opening_tag(&spec, "packageType").contains("name=\"DotnetTool\""),
        "{spec}"
    );
}

// behavior-graph-builder-dotnet: The builder packs as the dotnet tool `Azimuth.Graph.DotNet` with the command `azimuth-graph-dotnet`
#[test]
fn the_tool_of_the_package_has_the_command_azimuth_graph_dotnet() {
    let settings: Vec<String> = package_entries()
        .into_iter()
        .filter(|entry| entry.ends_with("/DotnetToolSettings.xml"))
        .collect();
    assert_eq!(settings.len(), 1, "{:?}", package_entries());
    let settings = package_file(&settings[0]);
    assert!(
        opening_tag(&settings, "Command").contains(&format!("Name=\"{COMMAND}\"")),
        "{settings}"
    );
}

// behavior-graph-builder-dotnet: The sample pins the packed tool in `.config/dotnet-tools.json`, and `azimuth structure units` starts it from there
#[test]
fn structure_units_starts_the_builder_of_the_version_that_the_manifest_pins() {
    let repo = sample_of_api();
    repo.azimuth(&UNITS).expect_status(0);
    let cache = repo.root().join(".azimuth/graph/api/meta.json");
    let cache = std::fs::read_to_string(&cache).unwrap();
    assert!(
        cache.contains(&format!("\"{}\"", feed().version)),
        "the builder that ran is not the pinned {}:\n{cache}",
        feed().version
    );
}

// behavior-graph-builder-dotnet: With the tool not restored, `azimuth structure units` names the structure profile with the message of dotnet and ends with status 2
#[test]
fn a_tool_that_is_not_restored_is_named_with_the_message_of_dotnet() {
    let mut repo = copy_of_sample();
    for area in ["domain", "worker"] {
        repo.replace(
            REPOSITORY_FILE,
            &format!("profile = \"azimuth/structure/{area}.toml\"\n"),
            "",
        );
    }
    // A version that no feed and no earlier restore holds, with folders of dotnet that are empty.
    let manifest = json!({
        "version": 1,
        "isRoot": true,
        "tools": { MANIFEST_ID: { "version": "0.0.0-test.unrestored", "commands": [COMMAND], "rollForward": false } }
    });
    repo.write(".config/dotnet-tools.json", &format!("{manifest:#}\n"));
    let shared = repo.beside("unrestored");
    std::fs::create_dir_all(&shared).unwrap();
    for (name, value) in dotnet_folders(&shared) {
        repo.set_env(name, &value);
    }
    repo.set_env("DOTNET_CLI_UI_LANGUAGE", "en");
    expect_refusal(&repo, &[API_PROFILE, "dotnet tool restore"]);
}

// behavior-graph-builder-dotnet: The package names its license, the project's site and the source repository, and carries a readme
#[test]
fn the_package_names_its_license() {
    let spec = nuspec();
    assert!(
        opening_tag(&spec, "license").contains("type=\"expression\""),
        "{spec}"
    );
    assert_eq!(
        element(&spec, "license").as_deref(),
        Some("Apache-2.0"),
        "{spec}"
    );
}

// behavior-graph-builder-dotnet: The package names its license, the project's site and the source repository, and carries a readme
#[test]
fn the_package_names_the_site_of_the_project() {
    let spec = nuspec();
    // NuGet writes the site with a trailing slash, and no project setting stops it.
    let site = element(&spec, "projectUrl").map(|url| url.trim_end_matches('/').to_string());
    assert_eq!(site.as_deref(), Some("https://azimuth.sh"), "{spec}");
}

// behavior-graph-builder-dotnet: The package names its license, the project's site and the source repository, and carries a readme
#[test]
fn the_package_names_the_source_repository() {
    let spec = nuspec();
    assert!(
        opening_tag(&spec, "repository").contains("url=\"https://github.com/azimuth-sh/azimuth\""),
        "{spec}"
    );
}

// behavior-graph-builder-dotnet: The package names its license, the project's site and the source repository, and carries a readme
#[test]
fn the_package_carries_a_readme() {
    let spec = nuspec();
    let name =
        element(&spec, "readme").unwrap_or_else(|| panic!("the package names no readme:\n{spec}"));
    assert!(!package_file(&name).trim().is_empty());
}
