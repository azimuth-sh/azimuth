//! Step 25 of docs/increments/graph-builder-dotnet.md: the resource finders of the .NET graph
//! builder. These tests start the real builder of `builders/dotnet/` against the sample of
//! `tests/fixtures/graph-dotnet-resources/`, so they need the .NET SDK and run only with
//! `cargo test --features dotnet`.
//!
//! The builder is packed and pinned as in `graph_builder_dotnet.rs`. A test that only reads the
//! facts of the unchanged sample shares one run with the others, and every other test works on a
//! copy of its own.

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

const API_PROFILE: &str = "azimuth/structure/api.toml";
const FACTS: [&str; 3] = ["structure", "facts", "--json"];

const APPROVE: &str = "Payouts/ApprovePayout.cs";
const EXPORT: &str = "Payouts/ExportPayouts.cs";
const READ_SETTING: &str = "Payouts/ReadSetting.cs";
const CONFIGURATION: &str = "Database/PayoutConfiguration.cs";
const APP_SETTINGS: &str = "appsettings.json";
const DEVELOPMENT_SETTINGS: &str = "appsettings.Development.json";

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
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../builders/dotnet");
        assert!(
            source.is_dir(),
            "the builder's code is not in {} yet",
            source.display()
        );
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let folder = binaries_dir().join(format!("azimuth-graph-dotnet-resources-feed-{stamp}"));
        std::fs::create_dir_all(&folder).unwrap();
        let version = format!("0.0.0-test.{stamp}");
        dotnet(
            &source,
            &[
                "pack",
                "--configuration",
                "Release",
                "--output",
                folder.to_str().unwrap(),
                "-maxcpucount:4",
                &format!("-p:Version={version}"),
            ],
            &[],
        )
        .expect_status(0);
        let shared = folder.join("shared");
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

/// The payouts sample of resources as a repository of its own with one commit.
fn copy_of_sample() -> Repo {
    let repo = Repo::in_new_folder("payouts", "main");
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/graph-dotnet-resources"),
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

fn pin_and_restore(repo: &Repo, feed: &Feed) {
    let manifest = json!({
        "version": 1,
        "isRoot": true,
        "tools": { MANIFEST_ID: { "version": feed.version, "commands": [COMMAND], "rollForward": false } }
    });
    repo.write(".config/dotnet-tools.json", &format!("{manifest:#}\n"));
    let config = repo.beside("tool-feed.config");
    std::fs::write(
        &config,
        format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<configuration>\n  <packageSources>\n    <clear />\n    <add key=\"local\" value=\"{}\" />\n  </packageSources>\n</configuration>\n",
            feed.folder.display()
        ),
    )
    .unwrap();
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

// What the commands print

fn facts_of(repo: &Repo) -> Value {
    let output = repo.azimuth(&FACTS);
    output.expect_status(0);
    output.json()
}

/// The facts of the unchanged sample.
fn facts() -> &'static Value {
    static DOCUMENT: OnceLock<Value> = OnceLock::new();
    DOCUMENT.get_or_init(|| facts_of(&sample()))
}

fn rows(document: &Value) -> &[Value] {
    document["facts"]["resource"]
        .as_array()
        .unwrap_or_else(|| panic!("no fact `resource`: {document:#}"))
}

fn rows_at<'a>(document: &'a Value, file: &str) -> Vec<&'a Value> {
    rows(document)
        .iter()
        .filter(|row| row["file"] == file)
        .collect()
}

fn column<'a>(row: &'a Value, name: &str) -> &'a str {
    row["columns"][name]
        .as_str()
        .unwrap_or_else(|| panic!("no column `{name}`: {row:#}"))
}

fn names_at<'a>(document: &'a Value, file: &str) -> BTreeSet<&'a str> {
    rows_at(document, file)
        .into_iter()
        .map(|row| column(row, "name"))
        .collect()
}

/// The one row at the file with the name.
fn row_of<'a>(document: &'a Value, file: &str, name: &str) -> &'a Value {
    let found: Vec<&Value> = rows_at(document, file)
        .into_iter()
        .filter(|row| column(row, "name") == name)
        .collect();
    assert_eq!(found.len(), 1, "rows of `{name}` at {file}: {document:#}");
    found[0]
}

fn line_in_sample(file: &str, needle: &str) -> u64 {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/graph-dotnet-resources")
        .join(file);
    let text = std::fs::read_to_string(&path).unwrap();
    let at = text.lines().position(|line| line.contains(needle));
    at.unwrap_or_else(|| panic!("{file} has no line with {needle:?}")) as u64 + 1
}

// The entries of the profile

// behavior-graph-builder-dotnet: A `[[resource]]` entry with `select` gives a row of `resource` for each call it picks out, with the name from `name`
#[test]
fn a_select_entry_gives_a_row_for_each_picked_call() {
    let rows: BTreeSet<(&str, u64, &str)> = [APPROVE, EXPORT]
        .into_iter()
        .flat_map(|file| {
            rows_at(facts(), file)
                .into_iter()
                .map(move |row| (file, row["line"].as_u64().unwrap(), column(row, "name")))
        })
        .collect();

    assert_eq!(
        rows,
        BTreeSet::from([
            (
                APPROVE,
                line_in_sample(APPROVE, "GetValue"),
                "Payouts:Limits"
            ),
            (
                EXPORT,
                line_in_sample(EXPORT, "GetSection"),
                "Payouts:Limits"
            ),
        ])
    );
}

// behavior-graph-builder-dotnet: A `[[resource]]` entry with `files` and `keys = "json"` gives a row for each key of the files, such as `appsettings.json`
#[test]
fn a_files_entry_gives_a_row_for_each_key_that_holds_a_value() {
    assert_eq!(
        names_at(facts(), APP_SETTINGS),
        BTreeSet::from(["AllowedHosts", "Payouts:Limits", "Payouts:Export:Folder"])
    );
    assert_eq!(
        names_at(facts(), DEVELOPMENT_SETTINGS),
        BTreeSet::from(["Ledger:Verbose"])
    );
}

// behavior-graph-builder-dotnet: The `edge` of a row is the `edge` of its entry
#[test]
fn a_row_has_the_edge_of_its_entry() {
    let repo = sample();
    repo.replace(API_PROFILE, "edge = \"uses\"", "edge = \"defines\"");

    let document = facts_of(&repo);

    assert_eq!(
        column(row_of(&document, APPROVE, "Payouts:Limits"), "edge"),
        "defines"
    );
}

// behavior-graph-builder-dotnet: `GetValue("Payouts:Limits")` in a slice gives a `setting` that the slice uses
#[test]
fn a_read_of_the_configuration_is_a_setting_that_the_slice_uses() {
    let row = row_of(facts(), APPROVE, "Payouts:Limits");

    assert_eq!(
        (column(row, "kind"), column(row, "edge"), &row["unit"]),
        ("setting", "uses", &json!("Payouts/ApprovePayout"))
    );
}

// behavior-graph-builder-dotnet: With `separators = [":", "__"]` the spellings `Payouts:Limits` and `Payouts__Limits` give rows with one name
#[test]
fn two_spellings_of_a_setting_give_one_name() {
    let names: Vec<&str> = [APPROVE, EXPORT]
        .into_iter()
        .flat_map(|file| rows_at(facts(), file))
        .map(|row| column(row, "name"))
        .collect();

    assert_eq!(names.len(), 2, "{names:?}");
    assert_eq!(names[0], names[1]);
}

// behavior-graph-builder-dotnet: A setting read as `Payouts__Limits` is written `Payouts:Limits` when the finder's first separator is `:`
#[test]
fn a_name_is_written_with_the_first_separator() {
    assert_eq!(
        names_at(facts(), EXPORT),
        BTreeSet::from(["Payouts:Limits"])
    );
}

// behavior-graph-builder-dotnet: With `keys = "json"`, a nested key gives the path of its names joined with the first separator
#[test]
fn a_nested_key_is_joined_with_the_first_separator() {
    let repo = sample();
    repo.replace(
        API_PROFILE,
        "keys = \"json\"\nseparators = [\":\", \"__\"]",
        "keys = \"json\"\nseparators = [\"__\", \":\"]",
    );

    let document = facts_of(&repo);

    assert_eq!(
        names_at(&document, APP_SETTINGS),
        BTreeSet::from(["AllowedHosts", "Payouts__Limits", "Payouts__Export__Folder"])
    );
}

// behavior-graph-builder-dotnet: A `ToTable("payouts")` call that an entry picks out gives a row that defines the table `payouts`
#[test]
fn a_to_table_call_defines_the_table() {
    let row = row_of(facts(), CONFIGURATION, "payouts");

    assert_eq!(
        (column(row, "kind"), column(row, "edge"), &row["unit"]),
        ("table", "defines", &json!("configuration/Payout"))
    );
}

// Names that the builder cannot read

// behavior-graph-builder-dotnet: A name that the builder cannot read gives no row
#[test]
fn a_name_from_a_variable_gives_no_row() {
    assert_eq!(
        names_at(facts(), READ_SETTING),
        BTreeSet::from(["Payouts:Fallback"])
    );
}

// behavior-graph-builder-dotnet: A name that the builder cannot read gives no row
#[test]
fn a_call_with_an_unreadable_name_is_listed_as_unread() {
    let line = line_in_sample(READ_SETTING, "GetValue<string>(key)");
    let unread: Vec<&Value> = facts()["unread"]
        .as_array()
        .unwrap_or_else(|| panic!("no `unread`: {:#}", facts()))
        .iter()
        .filter(|call| call["file"] == READ_SETTING)
        .collect();

    assert_eq!(unread.len(), 1, "{unread:#?}");
    assert_eq!(unread[0]["line"], line, "{unread:#?}");
}

// Areas and units

// behavior-graph-builder-dotnet: The `area` of a row is the area that the structure profile reads
#[test]
fn a_row_has_the_area_of_its_profile() {
    let areas: BTreeSet<&str> = rows(facts())
        .iter()
        .map(|row| column(row, "area"))
        .collect();

    assert_eq!(areas, BTreeSet::from(["api"]));
}

// behavior-graph-builder-dotnet: A row from `files` names the unit that claims the file, and has no unit where no kind claims it
#[test]
fn a_row_from_a_claimed_file_names_its_unit() {
    let row = row_of(facts(), APP_SETTINGS, "Payouts:Limits");

    assert_eq!(row["unit"], "app-settings", "{row:#}");
    assert_eq!(row["columns"]["unit"], "app-settings", "{row:#}");
}

// behavior-graph-builder-dotnet: A row from `files` names the unit that claims the file, and has no unit where no kind claims it
#[test]
fn a_row_from_an_unclaimed_file_has_no_unit() {
    let row = row_of(facts(), DEVELOPMENT_SETTINGS, "Ledger:Verbose");

    assert_eq!(row.get("unit"), None, "{row:#}");
    assert_eq!(row["columns"].get("unit"), None, "{row:#}");
}

// behavior-graph-builder-dotnet: A `[[resource]]` entry with `files` gives no row for a file of another area
#[test]
fn a_files_entry_reads_no_file_of_another_area() {
    let settings: BTreeSet<&str> = rows(facts())
        .iter()
        .filter_map(|row| row["file"].as_str())
        .filter(|file| file.ends_with(".json"))
        .collect();

    assert_eq!(
        settings,
        BTreeSet::from([APP_SETTINGS, DEVELOPMENT_SETTINGS])
    );
}
