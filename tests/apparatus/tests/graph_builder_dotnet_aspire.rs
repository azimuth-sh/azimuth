//! Step 24 of docs/increments/graph-builder-dotnet.md: the Aspire wiring reader of the .NET graph
//! builder. These tests start the real builder of `builders/dotnet/` against the payouts sample of
//! `tests/fixtures/graph-dotnet-aspire/`, so they need the .NET SDK and run only with
//! `cargo test --features dotnet`.
//!
//! In the sample `worker` calls other components, the AppHost of the area `apphost` wires them, and
//! only `worker` has a structure profile. The component `website` lies in the area `site`, and the
//! AppHost names its resource `portal`, so a test tells the three names apart.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

use azimuth_tests::*;
use serde_json::Value;

const COMMAND: &str = "azimuth-graph-dotnet";
/// The package id as `dotnet tool` writes it into a tool manifest.
const MANIFEST_ID: &str = "azimuth.graph.dotnet";

const SOLUTION: &str = "Payouts.sln";
const APP_HOST: &str = "apphost/AppHost.cs";
const WORKER_PROFILE: &str = "azimuth/structure/worker.toml";
const WORKER_CACHE: &str = ".azimuth/graph/worker/";
const FACTS: [&str; 3] = ["structure", "facts", "--json"];

const ARCHIVE: &str = "worker/Calls/ReadArchive.cs";
const BANK: &str = "worker/Calls/CheckBank.cs";
const CORE: &str = "worker/Calls/ReadCore.cs";
const FORTY_TWO: &str = "worker/Calls/ReadFortyTwo.cs";
const HISTORY: &str = "worker/Calls/ReadHistory.cs";
const LEDGER: &str = "worker/Calls/ReadLedger.cs";
const PAYOUT: &str = "worker/Calls/ReadPayout.cs";
const RECEIPT: &str = "worker/Calls/ReadReceipt.cs";
const REPORT: &str = "worker/Calls/ReadReport.cs";
const STATEMENT: &str = "worker/Calls/ReadStatement.cs";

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
        let folder = binaries_dir().join(format!("azimuth-graph-dotnet-aspire-feed-{stamp}"));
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

/// The payouts sample with an AppHost as a repository of its own with one commit.
fn copy_of_sample() -> Repo {
    let repo = Repo::in_new_folder("payouts", "main");
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/graph-dotnet-aspire"),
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

// What the builder prints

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

fn at_file<'a>(document: &'a Value, list: &str, file: &str) -> Vec<&'a Value> {
    document[list]
        .as_array()
        .unwrap_or_else(|| panic!("`{list}` is no list: {document:#}"))
        .iter()
        .filter(|entry| entry["area"] == "worker" && entry["file"] == file)
        .collect()
}

fn expect_need(document: &Value, file: &str, address: &str) {
    let found: Vec<&str> = at_file(document, "needs", file)
        .into_iter()
        .filter_map(|need| need["address"].as_str())
        .collect();
    assert_eq!(found, [address], "needs of {file}: {document:#}");
}

fn expect_unread(document: &Value, file: &str, finder: &str) {
    let needs = at_file(document, "needs", file);
    assert!(needs.is_empty(), "needs of {file}: {needs:#?}");
    let found: Vec<&str> = at_file(document, "unread", file)
        .into_iter()
        .filter_map(|call| call["finder"].as_str())
        .collect();
    assert_eq!(found, [finder], "unread calls of {file}: {document:#}");
}

/// One pass of the builder over `worker` as the core starts it, with what it printed on both streams.
fn worker_pass(repo: &Repo) -> Output {
    let root = repo.root().display().to_string();
    let output = dotnet(
        repo.root(),
        &[
            COMMAND,
            "--root",
            &root,
            "--profile",
            WORKER_PROFILE,
            "--area",
            "worker",
            "--project-file",
            PROJECT_FILE,
            "--cache",
            WORKER_CACHE,
        ],
        &dotnet_folders(&feed().shared),
    );
    output.expect_status(0);
    output
}

/// Takes the AppHost out of the solution, so the wiring is read by no one.
fn leave_app_host_out(repo: &Repo) {
    repo.replace(
        SOLUTION,
        "Project(\"{FAE04EC0-301F-11D3-BF4B-00C04F79EFBC}\") = \"AppHost\", \"apphost/AppHost.csproj\", \"{44444444-4444-4444-4444-444444444444}\"\nEndProject\n",
        "",
    );
    for line in ["ActiveCfg", "Build.0"] {
        repo.replace(
            SOLUTION,
            &format!("\t\t{{44444444-4444-4444-4444-444444444444}}.Debug|Any CPU.{line} = Debug|Any CPU\n"),
            "",
        );
    }
}

// The component that the wiring gives

// behavior-graph-builder-dotnet: A call that an entry picks out by its base, where the entry names no component, gets the component from the AppHost of the sample
#[test]
fn a_call_by_a_base_gets_its_component_from_the_app_host() {
    expect_need(facts(), PAYOUT, "api: GET /api/payouts/{id}");
}

// behavior-graph-builder-dotnet: The component is that of the project whose address the AppHost puts into the setting that holds the base
#[test]
fn the_component_follows_the_address_that_the_setting_gets() {
    let repo = sample();
    repo.replace(
        APP_HOST,
        "\"API_URL\", api.GetEndpoint",
        "\"API_URL\", portal.GetEndpoint",
    );
    expect_need(&facts_of(&repo), PAYOUT, "website: GET /api/payouts/{id}");
}

// behavior-graph-builder-dotnet: An entry that names a component keeps it, also with an AppHost that fills the setting
#[test]
fn an_entry_that_names_a_component_keeps_it() {
    expect_need(facts(), ARCHIVE, "website: GET /payouts/archive");
}

// behavior-graph-builder-dotnet: Where the AppHost is not in the solution, an entry's own component is the need's component
#[test]
fn without_an_app_host_in_the_solution_the_entry_names_the_component() {
    let repo = sample();
    leave_app_host_out(&repo);
    repo.replace(
        WORKER_PROFILE,
        "base = \"ApiUrl\"",
        "base = \"ApiUrl\"\ncomponent = \"api\"",
    );
    expect_need(&facts_of(&repo), PAYOUT, "api: GET /api/payouts/{id}");
}

// behavior-graph-builder-dotnet: A project that the AppHost starts with `AddProject` is the component whose area holds its folder
#[test]
fn a_started_project_is_the_component_whose_area_holds_its_folder() {
    expect_need(facts(), HISTORY, "website: GET /payouts/history");
}

// behavior-graph-builder-dotnet: `WithEnvironment` on a started project fills its setting with the address of another project
#[test]
fn with_environment_fills_a_setting_of_the_started_project() {
    expect_need(facts(), PAYOUT, "api: GET /api/payouts/{id}");
}

// behavior-graph-builder-dotnet: `WithEnvironment` on a started project fills its setting with the address of another project
#[test]
fn with_environment_on_another_project_fills_no_setting_of_this_one() {
    expect_unread(facts(), REPORT, "reports-by-base");
}

// behavior-graph-builder-dotnet: A base whose value is read from a setting that a `[[resource]]` setting entry picks out holds that setting
#[test]
fn a_base_holds_the_setting_that_its_code_reads() {
    expect_need(facts(), CORE, "api: GET /api/payouts/limits");
}

// behavior-graph-builder-dotnet: A base whose value is read from a setting that a `[[resource]]` setting entry picks out holds that setting
#[test]
fn a_base_read_in_a_way_no_resource_entry_picks_holds_no_setting() {
    expect_unread(facts(), LEDGER, "ledger-by-base");
}

// behavior-graph-builder-dotnet: A call by a base, under an entry with no component and with no wiring for the base, is unread
#[test]
fn a_call_by_a_base_that_no_wiring_fills_is_unread() {
    expect_unread(facts(), BANK, "bank-by-base");
}

// behavior-graph-builder-dotnet: An edit of the AppHost takes a full pass
#[test]
fn an_edit_of_the_app_host_takes_a_full_pass() {
    let repo = sample();
    worker_pass(&repo);
    repo.replace(
        APP_HOST,
        "\"API_URL\", api.GetEndpoint",
        "\"API_URL\", portal.GetEndpoint",
    );
    let second = worker_pass(&repo);
    assert!(
        second
            .stderr
            .lines()
            .any(|line| line.starts_with("full pass: ")),
        "no full pass:\n{}",
        second.stderr
    );
}

// behavior-graph-builder-dotnet: The wiring reader takes the wiring from an AppHost that lies in another area
#[test]
fn the_wiring_comes_from_an_app_host_of_another_area() {
    expect_need(facts(), PAYOUT, "api: GET /api/payouts/{id}");
}

// The names of referenced resources

// behavior-graph-builder-dotnet: `WithReference(api)` on a started project gives it the address of the project that the resource `api` starts
#[test]
fn with_reference_gives_the_address_of_the_project_of_the_resource() {
    expect_need(facts(), STATEMENT, "website: GET /payouts/statement");
}

// behavior-graph-builder-dotnet: `WithReference(api)` on a started project gives it the address of the project that the resource `api` starts
#[test]
fn a_resource_that_the_project_does_not_reference_gives_no_address() {
    let repo = sample();
    repo.replace(APP_HOST, "\n    .WithReference(portal);", ";");
    expect_unread(&facts_of(&repo), STATEMENT, "by-client");
}

// behavior-graph-builder-dotnet: A call by a base whose host is the name of a referenced resource gets the component of that resource
#[test]
fn a_base_with_the_name_of_a_resource_as_its_host_reaches_its_component() {
    expect_need(facts(), RECEIPT, "api: GET /api/payouts/7/receipt");
}

// behavior-graph-builder-dotnet: In the sample, a call of `/api/payouts/42` on the client of `worker` with the base `https+http://api` gives the need `api: GET /api/payouts/42`
#[test]
fn a_call_on_a_client_with_a_service_discovery_base_gives_the_need() {
    expect_need(facts(), FORTY_TWO, "api: GET /api/payouts/42");
}
