//! The behaviors of step R2 of docs/increments/graph-builder-rust.md: the offers, registering
//! references and needs that the Rust graph builder reads in the sample under
//! `tests/fixtures/graph-rust-axum`, a payouts service built on axum.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use azimuth_tests::serde_json::Value;
use azimuth_tests::*;

const PROFILE: &str = "azimuth/structure/api.toml";
const APP: &str = "api/src/lib.rs";

// The builder and the repositories

fn cargo() -> Command {
    Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string()))
}

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/graph-rust-axum")
}

/// Builds the builder, and fetches the crates of the sample, because the builder runs offline.
fn prepare_once() {
    static PREPARED: OnceLock<bool> = OnceLock::new();
    let prepared = *PREPARED.get_or_init(|| {
        let dir = binaries_dir();
        let folder = dir
            .file_name()
            .and_then(|name| name.to_str())
            .expect("a profile folder");
        let profile = if folder == "debug" { "dev" } else { folder };
        let built = cargo()
            .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
            .args([
                "build",
                "--quiet",
                "--profile",
                profile,
                "--package",
                "azimuth-graph-rust",
            ])
            .env("CARGO_TARGET_DIR", dir.parent().expect("a target folder"))
            .status()
            .expect("cargo starts")
            .success();
        let fetched = cargo()
            .current_dir(fixture())
            .args(["fetch", "--quiet", "--locked"])
            .status()
            .expect("cargo starts")
            .success();
        built && fetched
    });
    assert!(
        prepared,
        "cargo could not build the builder or fetch the crates of the sample"
    );
}

/// The sample as a repository with one commit.
fn sample_with(prepare: impl FnOnce(&Repo)) -> Repo {
    prepare_once();
    let repo = Repo::in_new_folder("payouts", "main");
    copy_tree(&fixture(), repo.root());
    let _ = std::fs::remove_dir_all(repo.path("target"));
    pin_to_the_cli(repo.root());
    prepare(&repo);
    repo.commit_all("the axum sample");
    repo
}

fn sample() -> Repo {
    sample_with(|_| {})
}

/// The environment that a started command loses and rustup needs, since each test has a home of its
/// own.
fn toolchain_env() -> Vec<(&'static str, String)> {
    let home = std::env::var("HOME").expect("a home folder");
    let folder = |name: &str, default: &str| {
        std::env::var(name).unwrap_or_else(|_| format!("{home}/{default}"))
    };
    vec![
        ("RUSTUP_HOME", folder("RUSTUP_HOME", ".rustup")),
        ("CARGO_HOME", folder("CARGO_HOME", ".cargo")),
        ("CARGO_NET_OFFLINE", "true".to_string()),
        ("CARGO_BUILD_JOBS", "4".to_string()),
    ]
}

fn read_facts(repo: &Repo) -> Value {
    let env = toolchain_env();
    let env: Vec<(&str, &str)> = env
        .iter()
        .map(|(name, value)| (*name, value.as_str()))
        .collect();
    let output = repo.azimuth_in(repo.root(), &["structure", "facts", "--json"], &env);
    output.expect_status(0);
    output.json()
}

/// What `structure facts` prints over the sample as it is, read once for the tests of it.
fn facts() -> &'static Value {
    static FACTS: OnceLock<Value> = OnceLock::new();
    FACTS.get_or_init(|| read_facts(&sample()))
}

/// The document of the builder itself, which holds what `structure facts` does not print.
fn document() -> &'static Value {
    static DOCUMENT: OnceLock<Value> = OnceLock::new();
    DOCUMENT.get_or_init(|| document_of(&sample()))
}

fn document_of(repo: &Repo) -> Value {
    let mut command = Command::new(binaries_dir().join("azimuth-graph-rust"));
    command
        .current_dir(repo.root())
        .arg("--root")
        .arg(repo.root())
        .args([
            "--profile",
            PROFILE,
            "--area",
            "api",
            "--project-file",
            PROJECT_FILE,
            "--cache",
            ".azimuth/graph/api/",
        ])
        .envs(toolchain_env());
    let output = command.output().expect("the builder starts");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    azimuth_tests::serde_json::from_slice(&output.stdout).expect("a document")
}

/// The sample repository whose lines the tests look up, kept as long as the tests run.
fn source() -> &'static Repo {
    static SOURCE: OnceLock<Repo> = OnceLock::new();
    SOURCE.get_or_init(sample)
}

// Reading the documents

fn entries<'a>(document: &'a Value, list: &str) -> &'a [Value] {
    document[list]
        .as_array()
        .unwrap_or_else(|| panic!("no `{list}`: {document:#}"))
}

fn text<'a>(entry: &'a Value, key: &str) -> &'a str {
    entry[key]
        .as_str()
        .unwrap_or_else(|| panic!("no `{key}`: {entry:#}"))
}

fn line_of(file: &str, needle: &str) -> u64 {
    let content = source().read(file);
    let at = content
        .lines()
        .position(|line| line.contains(needle))
        .unwrap_or_else(|| panic!("no {needle:?} in {file}"));
    at as u64 + 1
}

/// The addresses of the offers, or of the needs, of one unit.
fn addresses_of(document: &Value, list: &str, unit: &str) -> BTreeSet<String> {
    entries(document, list)
        .iter()
        .filter(|entry| entry["unit"] == unit)
        .map(|entry| text(entry, "address").to_string())
        .collect()
}

fn offered(document: &Value) -> BTreeSet<String> {
    entries(document, "offers")
        .iter()
        .map(|offer| text(offer, "address").to_string())
        .collect()
}

fn api(addresses: &[&str]) -> BTreeSet<String> {
    addresses
        .iter()
        .map(|address| format!("api: {address}"))
        .collect()
}

fn expect_offers(unit: &str, addresses: &[&str]) {
    assert_eq!(
        addresses_of(facts(), "offers", unit),
        api(addresses),
        "{:#}",
        facts()["offers"]
    );
}

fn expect_needs(document: &Value, unit: &str, addresses: &[&str]) {
    assert_eq!(
        addresses_of(document, "needs", unit),
        api(addresses),
        "{:#}",
        document["needs"]
    );
}

/// Whether each reference from one unit to the member of another registers.
fn registrations(document: &Value, from: &str, to: &str, member: &str) -> Vec<bool> {
    let found: Vec<bool> = entries(document, "references")
        .iter()
        .filter(|reference| {
            reference["from"] == from && reference["to"] == to && reference["member"] == member
        })
        .map(|reference| reference["registers"] == true)
        .collect();
    assert!(
        !found.is_empty(),
        "no reference {from} -> {to}.{member}: {:#}",
        document["references"]
    );
    found
}

// Offers

// behavior-graph-builder-rust: With `routes = "axum"`, `.route` with `get`, `post`, `put`, `patch`, `delete` or `on` gives one offer for each handler, at the handler's unit
#[test]
fn get_gives_an_offer_at_its_handler() {
    expect_offers("Payouts/show", &["GET /api/payouts/{id}"]);
}

// behavior-graph-builder-rust: With `routes = "axum"`, `.route` with `get`, `post`, `put`, `patch`, `delete` or `on` gives one offer for each handler, at the handler's unit
#[test]
fn post_gives_an_offer_at_its_handler() {
    expect_offers("Payouts/create", &["POST /api/payouts"]);
}

// behavior-graph-builder-rust: With `routes = "axum"`, `.route` with `get`, `post`, `put`, `patch`, `delete` or `on` gives one offer for each handler, at the handler's unit
#[test]
fn put_gives_an_offer_at_its_handler() {
    expect_offers("Payouts/hold", &["PUT /api/payouts/{id}/hold"]);
    expect_offers("Payouts/replace", &["PUT /api/payouts/{id}"]);
}

// behavior-graph-builder-rust: With `routes = "axum"`, `.route` with `get`, `post`, `put`, `patch`, `delete` or `on` gives one offer for each handler, at the handler's unit
#[test]
fn patch_gives_an_offer_at_its_handler() {
    expect_offers("Payouts/note", &["PATCH /api/payouts/{id}/note"]);
    expect_offers("Payouts/amend", &["PATCH /api/payouts/{id}"]);
}

// behavior-graph-builder-rust: With `routes = "axum"`, `.route` with `get`, `post`, `put`, `patch`, `delete` or `on` gives one offer for each handler, at the handler's unit
#[test]
fn delete_gives_an_offer_at_its_handler() {
    expect_offers("Payouts/clear", &["DELETE /api/payouts/{id}/lines"]);
    expect_offers("Payouts/cancel", &["DELETE /api/payouts/{id}"]);
}

// behavior-graph-builder-rust: With `routes = "axum"`, `.route` with `get`, `post`, `put`, `patch`, `delete` or `on` gives one offer for each handler, at the handler's unit
#[test]
fn on_gives_an_offer_with_the_method_of_its_filter() {
    expect_offers("Payouts/approve", &["POST /api/payouts/{id}/approve"]);
}

// behavior-graph-builder-rust: `.route("/api/payouts", get(list).post(create))` gives `GET /api/payouts` at `list` and `POST /api/payouts` at `create`
#[test]
fn a_chain_of_methods_gives_each_offer_at_its_handler() {
    expect_offers("Payouts/list", &["GET /api/payouts"]);
    expect_offers("Payouts/create", &["POST /api/payouts"]);
}

// behavior-graph-builder-rust: With no `routes` key the Rust builder reports no offers
#[test]
fn without_routes_there_are_no_offers() {
    assert!(!offered(facts()).is_empty(), "{:#}", facts());
    let repo = sample_with(|repo| repo.replace(PROFILE, "routes = \"axum\"\n", ""));
    let found = read_facts(&repo);
    assert_eq!(offered(&found), BTreeSet::new(), "{:#}", found["offers"]);
}

// behavior-graph-builder-rust: `.nest` gives the offers of a function of the workspace under its prefix
#[test]
fn nest_puts_its_prefix_before_the_routes_of_the_function() {
    expect_offers("Refunds/refund", &["POST /api/refunds/{id}/refund"]);
}

// behavior-graph-builder-rust: `.merge` gives the offers of the other router with no prefix
#[test]
fn merge_adds_the_routes_as_they_are() {
    expect_offers("Health/check", &["GET /api/health"]);
}

/// The offers hold the routes of `.route`, so the absence of another says something.
fn expect_no_offer_under(prefix: &str) {
    let offers = offered(facts());
    assert!(offers.contains("api: GET /api/payouts"), "{offers:?}");
    assert!(
        !offers.iter().any(|address| address.contains(prefix)),
        "{offers:?}"
    );
}

// behavior-graph-builder-rust: `route_service`, `fallback` and `nest_service` give no offer
#[test]
fn route_service_gives_no_offer() {
    expect_no_offer_under(" /api/export");
    expect_offers("Payouts/export", &[]);
}

// behavior-graph-builder-rust: `route_service`, `fallback` and `nest_service` give no offer
#[test]
fn fallback_gives_no_offer() {
    expect_no_offer_under("not_found");
    expect_offers("Payouts/not_found", &[]);
}

// behavior-graph-builder-rust: `route_service`, `fallback` and `nest_service` give no offer
#[test]
fn nest_service_gives_no_offer() {
    expect_no_offer_under(" /files");
    expect_offers("Payouts/download", &[]);
}

// behavior-graph-builder-rust: `.nest` of a router whose handlers lie in another area gives no offer
#[test]
fn a_nested_router_of_another_area_gives_no_offer() {
    expect_no_offer_under(" /api/schedules");
}

// Registering references

// behavior-graph-builder-rust: The reference to each handler that `.route` names carries `registers`
#[test]
fn the_reference_to_each_routed_handler_registers() {
    for handler in [
        "list", "create", "show", "replace", "amend", "cancel", "hold", "note", "clear", "approve",
    ] {
        let found = registrations(facts(), "ApiRoot", &format!("Payouts/{handler}"), handler);
        assert!(found.iter().all(|registers| *registers), "{handler}");
    }
}

// behavior-graph-builder-rust: The reference to each handler that `.route` names carries `registers`
#[test]
fn a_call_of_a_handler_outside_a_route_does_not_register() {
    let repo = sample_with(|repo| {
        repo.append(
            "api/src/health.rs",
            "\npub async fn probe() -> &'static str {\n    crate::payouts::show::show().await\n}\n",
        )
    });
    let found = read_facts(&repo);
    assert_eq!(
        registrations(&found, "Health", "Payouts/show", "show"),
        vec![false]
    );
    assert_eq!(
        registrations(&found, "ApiRoot", "Payouts/show", "show"),
        vec![true]
    );
}

// behavior-graph-builder-rust: The reference to a router that `.nest` adds under a prefix carries `registers`
#[test]
fn the_reference_to_a_nested_router_registers() {
    assert_eq!(
        registrations(facts(), "ApiRoot", "Refunds", "routes"),
        vec![true],
        "at line {}",
        line_of(APP, ".nest(\"/api/refunds\"")
    );
}

// behavior-graph-builder-rust: The reference to a router that `.merge` adds carries `registers`
#[test]
fn the_reference_to_a_merged_router_registers() {
    assert_eq!(
        registrations(facts(), "ApiRoot", "Health", "routes"),
        vec![true]
    );
}

// Needs

// behavior-graph-builder-rust: A chain `Request::builder().method("POST").uri(…)` under an entry with `verb_call = "method"` gives a need with POST
#[test]
fn the_method_is_read_from_the_named_call_of_the_chain() {
    expect_needs(facts(), "tests/builder_chain", &["POST /api/payouts"]);
}

// behavior-graph-builder-rust: A call `client.request(Method::POST, url)` under an entry with `verb_argument = 0` gives a need with POST
#[test]
fn the_method_is_read_from_the_named_argument() {
    expect_needs(
        facts(),
        "tests/method_argument",
        &["POST /api/payouts/8/approve"],
    );
}

// behavior-graph-builder-rust: `format!("{base}/api/payouts/{id}")` under an entry with `base = "base"` gives the need `api: GET /api/payouts/{id}`
#[test]
fn a_path_joined_to_a_base_is_a_need() {
    expect_needs(facts(), "tests/by_base", &["GET /api/payouts/{id}"]);
}

// behavior-graph-builder-rust: Each `{…}` placeholder of a `format!` address is a hole, and one at the start is the base
#[test]
fn each_placeholder_is_a_hole_and_the_first_is_the_base() {
    let found = addresses_of(facts(), "needs", "tests/placeholders");
    assert!(
        found.contains("api: GET /api/payouts/{}/lines/{line}"),
        "{found:?}"
    );
}

// behavior-graph-builder-rust: Each `{…}` placeholder of a `format!` address is a hole, and one at the start is the base
#[test]
fn a_placeholder_inside_a_segment_keeps_its_fixed_text() {
    let found = addresses_of(facts(), "needs", "tests/placeholders");
    assert!(
        found.contains("api: GET /api/payouts/export-{month}.csv"),
        "{found:?}"
    );
}

// behavior-graph-builder-rust: Where two entries match one Rust call, the first declared one decides
#[test]
fn the_first_declared_entry_decides() {
    let repo = sample_with(|repo| {
        for (name, component) in [
            ("tests-delete-first", "api"),
            ("tests-delete-second", "domain"),
        ] {
            repo.append(
                PROFILE,
                &format!("\n[[need]]\nname = \"{name}\"\nreceiver = \"api::testing::Client\"\nmethods = [\"delete\"]\ncomponent = \"{component}\"\n"),
            );
        }
    });
    let found = read_facts(&repo);
    expect_needs(&found, "tests/first_match", &["DELETE /api/payouts/7"]);
}

/// The sample with a `[[need]]` entry declared before all others that picks calls out by their
/// address alone, so no call of the method-argument test matches it.
fn with_an_earlier_entry(picks: &str) -> Value {
    let repo = sample_with(|repo| {
        repo.replace(
            PROFILE,
            "[[need]]\nname = \"tests-build-requests\"",
            &format!(
                "[[need]]\nname = \"tests-call-elsewhere\"\n{picks}\ncomponent = \"domain\"\n\n[[need]]\nname = \"tests-build-requests\""
            ),
        )
    });
    read_facts(&repo)
}

// behavior-graph-builder-rust: Where two entries match one Rust call, the first declared one decides
#[test]
fn an_earlier_base_that_does_not_match_leaves_the_route_argument_of_a_later_entry() {
    let found = with_an_earlier_entry("base = \"gateway\"");
    expect_needs(
        &found,
        "tests/method_argument",
        &["POST /api/payouts/8/approve"],
    );
}

// behavior-graph-builder-rust: Where two entries match one Rust call, the first declared one decides
#[test]
fn an_earlier_host_that_does_not_match_leaves_the_route_argument_of_a_later_entry() {
    let found = with_an_earlier_entry("host = \"bank.example\"");
    expect_needs(
        &found,
        "tests/method_argument",
        &["POST /api/payouts/8/approve"],
    );
}

// behavior-graph-builder-rust: A Rust call that no entry matches gives no need
#[test]
fn a_call_that_no_entry_matches_gives_no_need() {
    expect_needs(facts(), "tests/unmatched", &["GET /api/payouts/matched"]);
}

// behavior-graph-builder-rust: A Rust helper whose path parameter goes straight into the call gives the need of the path that its caller passes
#[test]
fn a_helper_gives_the_need_of_its_caller() {
    expect_needs(facts(), "tests/helper", &["GET /api/payouts/summary"]);
}

// behavior-graph-builder-rust: A Rust call inside a loop gives no need
#[test]
fn a_call_in_a_loop_gives_no_need() {
    expect_needs(facts(), "tests/looped", &["GET /api/payouts/pending"]);
}

// behavior-graph-builder-rust: A landing call of the Rust sample with `address = "path"`, `"glob"` or `"regex"` gives the need that its form states
#[test]
fn a_landing_path_is_the_need() {
    let found = addresses_of(facts(), "needs", "tests/landing");
    assert!(found.contains("api: GET /payouts/41"), "{found:?}");
}

// behavior-graph-builder-rust: A landing call of the Rust sample with `address = "path"`, `"glob"` or `"regex"` gives the need that its form states
#[test]
fn a_landing_glob_loses_its_stars_query_and_fragment() {
    let found = addresses_of(facts(), "needs", "tests/landing");
    assert!(found.contains("api: GET /payouts/42"), "{found:?}");
}

// behavior-graph-builder-rust: A landing call of the Rust sample with `address = "path"`, `"glob"` or `"regex"` gives the need that its form states
#[test]
fn a_landing_pattern_that_is_a_plain_path_is_the_need() {
    let found = addresses_of(facts(), "needs", "tests/landing");
    assert!(found.contains("api: GET /payouts/43"), "{found:?}");
}

// behavior-graph-builder-rust: A landing call of the Rust sample with `address = "path"`, `"glob"` or `"regex"` gives the need that its form states
#[test]
fn a_landing_pattern_that_is_no_plain_path_gives_no_need() {
    let repo = sample_with(|repo| {
        repo.append(
            "api/tests/landing.rs",
            "\n#[test]\nfn a_row_leads_to_some_payout() {\n    Page.url_matches(r\"/payouts/\\d+\");\n}\n",
        )
    });
    let found = read_facts(&repo);
    expect_needs(
        &found,
        "tests/landing",
        &["GET /payouts/41", "GET /payouts/42", "GET /payouts/43"],
    );
}

// behavior-graph-builder-rust: A Rust need names under `finder` the `[[need]]` entry that picked out its call
#[test]
fn a_need_names_its_finder() {
    let found: Vec<(&str, &str)> = entries(document(), "needs")
        .iter()
        .filter(|need| {
            need["unit"] == "tests/builder_chain" || need["unit"] == "tests/method_argument"
        })
        .map(|need| (text(need, "unit"), text(need, "finder")))
        .collect();
    assert_eq!(
        found.into_iter().collect::<BTreeSet<_>>(),
        BTreeSet::from([
            ("tests/builder_chain", "tests-build-requests"),
            ("tests/method_argument", "tests-send-requests"),
        ])
    );
}

const UNREAD: &str = "api/tests/unread.rs";

// behavior-graph-builder-rust: A Rust call that an entry picks out and whose route the builder cannot read is listed under `unread`, and also in the test's entry of `tests`
#[test]
fn a_route_that_cannot_be_read_is_listed_as_unread() {
    let found: Vec<&Value> = entries(document(), "unread")
        .iter()
        .filter(|entry| entry["file"] == UNREAD)
        .collect();
    assert_eq!(found.len(), 1, "{:#}", document()["unread"]);
    assert_eq!(found[0]["unit"], "tests/unread");
    assert_eq!(found[0]["finder"], "tests-call-api");
    assert_eq!(
        found[0]["line"].as_u64(),
        Some(line_of(UNREAD, "Client.get(computed_route())"))
    );
    assert!(!text(found[0], "reason").is_empty());
}

// behavior-graph-builder-rust: A Rust call that an entry picks out and whose route the builder cannot read is listed under `unread`, and also in the test's entry of `tests`
#[test]
fn an_unread_call_of_a_test_is_in_its_entry() {
    let test = entries(document(), "tests")
        .iter()
        .find(|test| test["file"] == UNREAD)
        .unwrap_or_else(|| panic!("no test in {UNREAD}: {:#}", document()["tests"]));
    let found: Vec<(&str, Option<u64>)> = entries(test, "unread")
        .iter()
        .map(|entry| (text(entry, "file"), entry["line"].as_u64()))
        .collect();
    assert_eq!(
        found,
        vec![(
            UNREAD,
            Some(line_of(UNREAD, "Client.get(computed_route())"))
        )]
    );
}

const SHORT_TEST: &str = "api/tests/uploads.rs";

/// Adds a test whose call passes no argument where its entry states the path. The profile's
/// `tests-call-by-base` entry names no receiver, stands before the added one and states its path at
/// an earlier position.
fn write_short_call(repo: &Repo) {
    repo.append(
        "api/src/testing.rs",
        "\npub struct Uploader;\n\nimpl Uploader {\n    pub fn send(&self, _tag: &str) {}\n}\n",
    );
    repo.write(
        SHORT_TEST,
        "use api::testing::Uploader;\n\n#[test]\nfn a_receipt_is_uploaded() {\n    Uploader.send(\"/receipt\");\n}\n",
    );
    repo.append(
        PROFILE,
        "\n[[need]]\nname = \"tests-upload\"\nreceiver = \"api::testing::Uploader\"\nroute_argument = 1\nverb = \"POST\"\ncomponent = \"api\"\n",
    );
}

fn short_call_document() -> &'static Value {
    static DOCUMENT: OnceLock<Value> = OnceLock::new();
    DOCUMENT.get_or_init(|| document_of(&sample_with(write_short_call)))
}

/// The finder and line of each entry of `unread` in the file of the short call.
fn unread_short_calls(document: &Value) -> Vec<(&str, Option<u64>)> {
    entries(document, "unread")
        .iter()
        .filter(|entry| entry["file"] == SHORT_TEST)
        .map(|entry| (text(entry, "finder"), entry["line"].as_u64()))
        .collect()
}

// behavior-graph-builder-rust: A Rust call that an entry picks out and whose route the builder cannot read is listed under `unread`, and also in the test's entry of `tests`
#[test]
fn a_call_with_no_argument_for_the_route_is_unread() {
    let repo = sample_with(|repo| {
        write_short_call(repo);
        repo.replace(
            PROFILE,
            "[[need]]\nname = \"tests-call-by-base\"\nbase = \"base\"\ncomponent = \"api\"\n",
            "",
        );
    });
    let found = document_of(&repo);
    assert_eq!(
        unread_short_calls(&found),
        vec![("tests-upload", Some(5))],
        "{:#}",
        found["unread"]
    );
}

// behavior-graph-builder-rust: A Rust call that an entry picks out and whose route the builder cannot read is listed under `unread`, and also in the test's entry of `tests`
#[test]
fn an_address_entry_with_no_receiver_leaves_the_short_call_unread() {
    assert_eq!(
        unread_short_calls(short_call_document()),
        vec![("tests-upload", Some(5))],
        "{:#}",
        short_call_document()["unread"]
    );
}

// behavior-graph-builder-rust: A Rust call that an entry picks out and whose route the builder cannot read is listed under `unread`, and also in the test's entry of `tests`
#[test]
fn an_address_entry_with_no_receiver_leaves_the_short_call_in_the_test_entry() {
    let test = entries(short_call_document(), "tests")
        .iter()
        .find(|test| test["file"] == SHORT_TEST)
        .unwrap_or_else(|| panic!("no test in {SHORT_TEST}: {:#}", short_call_document()));
    let found: Vec<(&str, Option<u64>)> = entries(test, "unread")
        .iter()
        .map(|entry| (text(entry, "file"), entry["line"].as_u64()))
        .collect();
    assert_eq!(found, vec![(SHORT_TEST, Some(5))], "{test:#}");
}
