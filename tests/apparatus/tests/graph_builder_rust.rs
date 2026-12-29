//! The behaviors of step R1 of docs/increments/graph-builder-rust.md: the Rust graph builder reads
//! the Rust sample under `tests/fixtures/graph-rust`, a workspace of the invented payouts product,
//! through the real `rust-analyzer` of that workspace's toolchain.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;

use azimuth_tests::serde_json::Value;
use azimuth_tests::*;

const API_PROFILE: &str = "azimuth/structure/api.toml";
const CLI_PROFILE: &str = "azimuth/structure/cli.toml";
const SLICE: &str = "api/src/payouts/approve_payout.rs";
const POLICY: &str = "api/src/payouts/policy.rs";
const SLICE_UNIT: &str = "Payouts/approve_payout";
const SLICE_TESTS: &str = "api::payouts::approve_payout::tests";
const REJECT_TESTS: &str = "api::payouts::reject_payout::tests";

// The builder and the repositories

fn build_the_builder() {
    static BUILT: OnceLock<bool> = OnceLock::new();
    let built = *BUILT.get_or_init(|| {
        let dir = binaries_dir();
        let folder = dir
            .file_name()
            .and_then(|name| name.to_str())
            .expect("a profile folder");
        let profile = if folder == "debug" { "dev" } else { folder };
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string()))
            .current_dir(workspace)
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
            .success()
    });
    assert!(built, "cargo could not build azimuth-graph-rust");
}

/// The Rust sample as a repository with one commit.
fn sample_with(prepare: impl FnOnce(&Repo)) -> Repo {
    build_the_builder();
    let repo = Repo::in_new_folder("payouts", "main");
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/graph-rust"),
        repo.root(),
    );
    let _ = std::fs::remove_dir_all(repo.path("target"));
    pin_to_the_cli(repo.root());
    prepare(&repo);
    repo.commit_all("the Rust sample");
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

fn azimuth(repo: &Repo, args: &[&str], more: &[(&str, &str)]) -> Output {
    let env = toolchain_env();
    let mut all: Vec<(&str, &str)> = env
        .iter()
        .map(|(name, value)| (*name, value.as_str()))
        .collect();
    all.extend_from_slice(more);
    repo.azimuth_in(repo.root(), args, &all)
}

fn read_json(repo: &Repo, what: &str) -> Value {
    let output = azimuth(repo, &["structure", what, "--json"], &[]);
    output.expect_status(0);
    output.json()
}

/// What `structure units` prints over the sample as it is, read once for the tests of it.
fn units() -> &'static Value {
    static UNITS: OnceLock<Value> = OnceLock::new();
    UNITS.get_or_init(|| read_json(&sample(), "units"))
}

/// What `structure facts` prints over the sample as it is, read once for the tests of it.
fn facts() -> &'static Value {
    static FACTS: OnceLock<Value> = OnceLock::new();
    FACTS.get_or_init(|| read_json(&sample(), "facts"))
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

fn line_of(repo: &Repo, file: &str, needle: &str) -> u64 {
    let content = repo.read(file);
    let at = content
        .lines()
        .position(|line| line.contains(needle))
        .unwrap_or_else(|| panic!("no {needle:?} in {file}"));
    at as u64 + 1
}

fn unit<'a>(document: &'a Value, name: &str) -> &'a Value {
    entries(document, "units")
        .iter()
        .find(|unit| unit["name"] == name)
        .unwrap_or_else(|| panic!("no unit `{name}`: {document:#}"))
}

fn files_of(unit: &Value) -> BTreeSet<String> {
    entries(unit, "files")
        .iter()
        .map(|file| text(file, "file").to_string())
        .collect()
}

fn units_of_kind(document: &Value, kind: &str) -> BTreeSet<String> {
    entries(document, "units")
        .iter()
        .filter(|unit| unit["kind"] == kind)
        .map(|unit| text(unit, "name").to_string())
        .collect()
}

fn names(names: &[&str]) -> BTreeSet<String> {
    set_of(names)
}

fn has_reference(document: &Value, from: &str, to: &str, member: &str) -> bool {
    entries(document, "references").iter().any(|reference| {
        reference["from"] == from && reference["to"] == to && reference["member"] == member
    })
}

fn expect_reference(document: &Value, from: &str, to: &str, member: &str) {
    assert!(
        has_reference(document, from, to, member),
        "no reference {from} -> {to}.{member}: {document:#}"
    );
}

fn references_with_member<'a>(document: &'a Value, member: &str) -> Vec<&'a Value> {
    entries(document, "references")
        .iter()
        .filter(|reference| reference["member"] == member)
        .collect()
}

fn rows<'a>(document: &'a Value, fact: &str) -> &'a [Value] {
    document["facts"][fact]
        .as_array()
        .unwrap_or_else(|| panic!("no rows of `{fact}`: {document:#}"))
}

fn places(rows: &[Value]) -> BTreeSet<(String, u64)> {
    rows.iter()
        .map(|row| {
            (
                text(row, "file").to_string(),
                row["line"].as_u64().expect("a line"),
            )
        })
        .collect()
}

fn unreadable_files(document: &Value) -> BTreeSet<String> {
    entries(document, "unreadable")
        .iter()
        .map(|entry| text(entry, "file").to_string())
        .collect()
}

/// The entry of `tests` of the test function of this name, found by the lines of its declaration.
fn test_entry<'a>(document: &'a Value, repo: &Repo, file: &str, function: &str) -> &'a Value {
    let declared = line_of(repo, file, &format!("fn {function}("));
    entries(document, "tests")
        .iter()
        .find(|test| {
            test["file"] == file
                && test["first_line"]
                    .as_u64()
                    .is_some_and(|first| first <= declared)
                && test["last_line"]
                    .as_u64()
                    .is_some_and(|last| last >= declared)
        })
        .unwrap_or_else(|| panic!("no test `{function}` in {file}: {document:#}"))
}

fn test_from_attribute_to_end(
    repo: &Repo,
    file: &str,
    function: &str,
    first: &str,
) -> (String, u64, u64) {
    let content = repo.read(file);
    let lines: Vec<&str> = content.lines().collect();
    let declared = line_of(repo, file, &format!("fn {function}(")) as usize - 1;
    let mut start = declared;
    while !lines[start].trim_start().starts_with(first) {
        start -= 1;
    }
    let indent = &lines[declared][..lines[declared].len() - lines[declared].trim_start().len()];
    let end = (declared..lines.len())
        .find(|at| lines[*at] == format!("{indent}}}"))
        .expect("the closing brace");
    (file.to_string(), start as u64 + 1, end as u64 + 1)
}

// Units

// behavior-graph-builder-rust: `azimuth structure units` over the Rust sample starts `azimuth-graph-rust` and lists the units that the path kinds claim, with their roles
#[test]
fn units_lists_what_the_path_kinds_claim() {
    for (name, kind, role) in [
        (SLICE_UNIT, "slice", "operation"),
        ("Policy", "policy", "private"),
        ("Main", "main", "global"),
    ] {
        let unit = unit(units(), name);
        assert_eq!(
            (text(unit, "kind"), text(unit, "role"), text(unit, "area")),
            (kind, role, "api"),
            "{unit:#}"
        );
    }
}

// behavior-graph-builder-rust: The Rust builder fills `{type}` in a unit name with the crate, the module path and the item, such as `api::payouts::Approval`
#[test]
fn a_type_name_holds_the_crate_the_module_path_and_the_item() {
    assert_eq!(
        text(unit(units(), "api::payouts::Approval"), "kind"),
        "rule"
    );
}

// behavior-graph-builder-rust: It fills `{module}` with the module path, such as `api::payouts::approve_payout::tests`
#[test]
fn a_module_name_is_the_module_path() {
    assert_eq!(text(unit(units(), SLICE_TESTS), "kind"), "test");
}

// behavior-graph-builder-rust: With `implements` it matches the types that an `impl` of one of the named traits names
#[test]
fn implements_matches_the_types_of_the_impls() {
    let repo = sample_with(|repo| {
        repo.replace(
            API_PROFILE,
            "implements = \"api::Rule\"",
            "implements = \"api::Endpoint\"",
        )
    });
    assert_eq!(
        units_of_kind(&read_json(&repo, "units"), "rule"),
        names(&[
            "api::payouts::approve_payout::ApprovePayout",
            "api::payouts::reject_payout::RejectPayout"
        ])
    );
}

/// The kind `test` of the api profile with `fn_attribute` in place of `cfg_test`.
fn by_fn_attribute(repo: &Repo) {
    repo.replace(
        API_PROFILE,
        "{ cfg_test = true }",
        "{ path = \"api/src/**/*.rs\", fn_attribute = \"test\" }",
    );
}

// behavior-graph-builder-rust: With `fn_attribute` it matches the modules that hold a function with one of the attributes
#[test]
fn fn_attribute_matches_the_modules_with_such_a_function() {
    let repo = sample_with(by_fn_attribute);
    let matched: BTreeSet<String> = units_of_kind(&read_json(&repo, "units"), "test")
        .into_iter()
        .filter(|name| name.starts_with("api::"))
        .collect();
    assert_eq!(matched, names(&[SLICE_TESTS, REJECT_TESTS]));
}

// behavior-graph-builder-rust: An attribute also matches by the macro that it resolves to
#[test]
fn an_attribute_matches_by_the_macro_it_resolves_to() {
    let repo = sample_with(|repo| {
        by_fn_attribute(repo);
        repo.append(POLICY, "\n#[cfg(test)]\nmod aliased {\n    use core::prelude::v1::test as scenario;\n\n    #[scenario]\n    fn a_scenario() {}\n}\n");
    });
    assert!(
        units_of_kind(&read_json(&repo, "units"), "test").contains("api::payouts::policy::aliased")
    );
}

// behavior-graph-builder-rust: With `cfg_test` it matches the modules that `#[cfg(test)]` gates
#[test]
fn cfg_test_matches_the_gated_modules() {
    let gated: BTreeSet<String> = units_of_kind(units(), "test")
        .into_iter()
        .filter(|name| name.starts_with("api::"))
        .collect();
    assert_eq!(gated, names(&[SLICE_TESTS, REJECT_TESTS]));
}

// behavior-graph-builder-rust: Tests in `tests.rs` in the folder of a module are a unit of their own, apart from the module's unit
#[test]
fn a_tests_file_is_a_unit_apart_from_its_module() {
    let tests_file = "api/src/payouts/approve_payout/tests.rs";
    assert_eq!(files_of(unit(units(), SLICE_TESTS)), names(&[tests_file]));
    assert!(!files_of(unit(units(), SLICE_UNIT)).contains(tests_file));
}

// behavior-graph-builder-rust: An inline test module that a test kind matches is a unit in the same file as the operation unit
#[test]
fn an_inline_test_module_shares_the_file_of_the_operation() {
    let file = "api/src/payouts/reject_payout.rs";
    assert_eq!(files_of(unit(units(), REJECT_TESTS)), names(&[file]));
    assert!(files_of(unit(units(), "Payouts/reject_payout")).contains(file));
}

// behavior-graph-builder-rust: The Rust builder names under `unclaimed` a source file of its area that no kind claims
#[test]
fn a_source_file_that_no_kind_claims_is_unclaimed() {
    let unclaimed: Vec<(&str, &str)> = entries(units(), "unclaimed")
        .iter()
        .map(|entry| (text(entry, "area"), text(entry, "file")))
        .collect();
    assert_eq!(unclaimed, vec![("api", "api/src/retry.rs")]);
}

// behavior-graph-builder-rust: With `reached_with = "T"` a unit that implements `Handler<T>` holds the unit of `T` under `reached_with`
#[test]
fn a_handler_holds_the_unit_of_its_type_argument() {
    let document = cold_document(&sample());
    let handler = unit(&document, "notify_finance");
    let reached = handler["reached_with"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert_eq!(reached, vec![json!("PayoutApproved")], "{handler:#}");
}

// References and implementations

// behavior-graph-builder-rust: `azimuth structure facts` shows a reference from the Rust slice to the policy with the member that it calls
#[test]
fn the_slice_references_the_policy_with_its_member() {
    expect_reference(facts(), SLICE_UNIT, "Policy", "check_amount");
}

// behavior-graph-builder-rust: The references from a test module of the Rust sample name the units and members that its tests call
#[test]
fn a_test_module_references_what_its_tests_call() {
    expect_reference(facts(), SLICE_TESTS, SLICE_UNIT, "handle");
    expect_reference(facts(), SLICE_TESTS, "Policy", "check_amount");
}

// behavior-graph-builder-rust: A call through `dyn Trait` or a generic bound is reported as a reference to the trait's unit with the member
#[test]
fn a_call_through_dyn_references_the_trait() {
    expect_reference(facts(), "Booking", "Ledger", "record");
}

// behavior-graph-builder-rust: A call through `dyn Trait` or a generic bound is reported as a reference to the trait's unit with the member
#[test]
fn a_call_through_a_generic_bound_references_the_trait() {
    expect_reference(facts(), "Posting", "Ledger", "record");
}

// behavior-graph-builder-rust: An `impl Trait for Type` is listed under `implementations` with the trait and the members that it implements
#[test]
fn an_impl_is_listed_with_its_trait_and_members() {
    let entry = entries(facts(), "implementations")
        .iter()
        .find(|entry| entry["unit"] == SLICE_UNIT && entry["interface_type"] == "api::Endpoint")
        .unwrap_or_else(|| panic!("no implementation of the slice: {:#}", facts()));
    assert_eq!(entry["interface"], "ApiRoot", "{entry:#}");
    assert!(
        entries(entry, "members").contains(&json!("route")),
        "{entry:#}"
    );
}

// behavior-graph-builder-rust: An `impl` that implements a trait with no member of its own is not listed
#[test]
fn an_impl_with_no_member_is_not_listed() {
    let traits: Vec<&str> = entries(facts(), "implementations")
        .iter()
        .filter(|entry| entry["unit"] == "api::payouts::Approval")
        .map(|entry| text(entry, "interface_type"))
        .collect();
    assert_eq!(traits, vec!["api::Rule"]);
}

// behavior-graph-builder-rust: Every slice that submits a `&dyn Endpoint` is listed as an implementation of `api::Endpoint`
#[test]
fn every_submitting_slice_implements_the_endpoint() {
    let units: BTreeSet<String> = entries(facts(), "implementations")
        .iter()
        .filter(|entry| entry["interface_type"] == "api::Endpoint")
        .map(|entry| text(entry, "unit").to_string())
        .collect();
    assert_eq!(units, names(&[SLICE_UNIT, "Payouts/reject_payout"]));
}

// behavior-graph-builder-rust: The references from the unit of `main.rs` of each binary target are reported from it
#[test]
fn the_references_of_each_main_are_reported() {
    expect_reference(facts(), "Main", "ApiRoot", "endpoints");
    expect_reference(facts(), "bin/export", "Booking", "book");
}

// behavior-graph-builder-rust: Items under `#[cfg(test)]` are read
#[test]
fn an_item_under_cfg_test_is_read() {
    expect_reference(facts(), "Policy", "api::payouts::Approval", "allows");
}

// behavior-graph-builder-rust: A reference from a crate under `tests/` reaches the library's item, also where a binary target declares an item of the same path
#[test]
fn a_test_crate_reaches_the_library_item() {
    let targets: Vec<&Value> = references_with_member(facts(), "limit")
        .into_iter()
        .filter(|reference| reference["from"] == "tests/approve")
        .collect();
    assert!(!targets.is_empty(), "{:#}", facts());
    assert!(
        targets.iter().all(|reference| reference["to"] == "ApiRoot"),
        "{targets:#?}"
    );
}

// Facts

// behavior-graph-builder-rust: Each declared dependency of each Cargo package whose `Cargo.toml` lies in its area is a row of `package`
#[test]
fn each_declared_dependency_is_a_package_row() {
    let found: BTreeSet<(String, String, String, String)> = rows(facts(), "package")
        .iter()
        .map(|row| {
            (
                text(row, "area").to_string(),
                text(&row["columns"], "project").to_string(),
                text(&row["columns"], "package").to_string(),
                text(row, "file").to_string(),
            )
        })
        .collect();
    let row = |area: &str, project: &str, package: &str, file: &str| {
        (
            area.to_string(),
            project.to_string(),
            package.to_string(),
            file.to_string(),
        )
    };
    let expected = BTreeSet::from([
        row("api", "api", "payouts-domain", "api/Cargo.toml"),
        row("api", "api", "payouts-tools", "api/Cargo.toml"),
        row(
            "cli",
            "payouts-cli",
            "payouts-tools",
            "payouts-cli/Cargo.toml",
        ),
    ]);
    assert_eq!(found, expected, "{:#}", facts());
}

// behavior-graph-builder-rust: A declared fact with a `call` selection gives a row for each call that the Rust code makes
#[test]
fn a_call_selection_gives_a_row_for_each_call() {
    let repo = sample_with(|repo| {
        repo.append(
            POLICY,
            "\npub fn threshold() -> bool {\n    std::env::var(\"PAYOUTS_THRESHOLD\").is_ok()\n}\n",
        )
    });
    let expected = BTreeSet::from([
        (SLICE.to_string(), line_of(&repo, SLICE, "std::env::var")),
        (POLICY.to_string(), line_of(&repo, POLICY, "std::env::var")),
    ]);
    assert_eq!(
        places(rows(&read_json(&repo, "facts"), "environment_read")),
        expected
    );
}

// behavior-graph-builder-rust: The receiver of an associated function is its type, so `TcpStream::connect(addr)` has the receiver `std::net::TcpStream`
#[test]
fn an_associated_function_has_its_type_as_receiver() {
    let expected = BTreeSet::from([(
        SLICE.to_string(),
        line_of(source(), SLICE, "TcpStream::connect"),
    )]);
    assert_eq!(places(rows(facts(), "connection")), expected);
}

// behavior-graph-builder-rust: The receiver of a free function is its module, so `std::env::var` has the receiver `std::env`
#[test]
fn a_free_function_has_its_module_as_receiver() {
    let expected = BTreeSet::from([(SLICE.to_string(), line_of(source(), SLICE, "std::env::var"))]);
    assert_eq!(places(rows(facts(), "environment_read")), expected);
}

// behavior-graph-builder-rust: A `creation` selection picks out struct expressions
#[test]
fn a_creation_selection_picks_struct_expressions() {
    let row = &rows(facts(), "receipt_made")[0];
    assert_eq!(rows(facts(), "receipt_made").len(), 1, "{:#}", facts());
    assert_eq!(
        (text(row, "unit"), text(row, "file"), row["line"].as_u64()),
        (
            SLICE_UNIT,
            SLICE,
            Some(line_of(source(), SLICE, "Some(Receipt {"))
        )
    );
}

// behavior-graph-builder-rust: A `format!` argument has the form `interpolated`
#[test]
fn a_format_argument_is_interpolated() {
    let row = &rows(facts(), "connection")[0];
    assert_eq!(row["columns"]["address"], "interpolated", "{row:#}");
}

// Files of units and files that cannot be read

fn expect_slice_file(file: &str) {
    let files = files_of(unit(units(), SLICE_UNIT));
    assert!(files.contains(file), "no {file}: {files:?}");
}

// behavior-graph-builder-rust: A file that `include_str!`, `include_bytes!` or `include!` names is among the `files` of the unit where the macro stands
#[test]
fn a_file_of_include_str_belongs_to_the_unit() {
    expect_slice_file("api/src/payouts/approve_payout/approval_email.txt");
}

// behavior-graph-builder-rust: A file that `include_str!`, `include_bytes!` or `include!` names is among the `files` of the unit where the macro stands
#[test]
fn a_file_of_include_bytes_belongs_to_the_unit() {
    expect_slice_file("api/src/payouts/approve_payout/seal.bin");
}

// behavior-graph-builder-rust: A file that `include_str!`, `include_bytes!` or `include!` names is among the `files` of the unit where the macro stands
#[test]
fn a_file_of_include_belongs_to_the_unit() {
    expect_slice_file("api/src/payouts/approve_payout/fee.in");
}

// behavior-graph-builder-rust: A file that calls a macro whose arguments rust-analyzer did not resolve is listed under `unreadable`
#[test]
fn a_file_with_an_unresolved_macro_is_unreadable() {
    let repo = sample_with(|repo| {
        repo.append(
            POLICY,
            "\npub fn audit() {\n    record_for_audit!(super::Approval);\n}\n",
        )
    });
    assert_eq!(
        unreadable_files(&read_json(&repo, "facts")),
        names(&[POLICY])
    );
}

// The builder's own document

/// The document that the builder of the area `api` prints, started as the core starts it.
fn document_of_the_builder(repo: &Repo) -> Value {
    let mut command = Command::new(binaries_dir().join("azimuth-graph-rust"));
    command
        .current_dir(repo.root())
        .arg("--root")
        .arg(repo.root())
        .args([
            "--profile",
            API_PROFILE,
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

// behavior-graph-builder-rust: `azimuth-graph-rust` reports its own version and the version of rust-analyzer in its document
#[test]
fn the_document_names_both_versions() {
    let version = Command::new("rust-analyzer")
        .arg("--version")
        .output()
        .expect("rust-analyzer starts");
    let version = String::from_utf8(version.stdout).unwrap();
    let number = version.split_whitespace().nth(1).expect("a version number");
    let builder = document_of_the_builder(&sample())["builder"].clone();
    assert_eq!(builder["name"], "azimuth-graph-rust", "{builder:#}");
    assert_eq!(builder["version"], cli_version().as_str(), "{builder:#}");
    assert!(
        text(&builder, "rust_analyzer").contains(number),
        "{builder:#}"
    );
}

// Refusals and failures

fn expect_reading_error(repo: &Repo, word: &str) {
    let output = azimuth(repo, &["structure", "units"], &[]);
    output.expect_status(2);
    assert!(
        output.stderr.contains(word) || output.stdout.contains(word),
        "no {word:?}:\n{}\n{}",
        output.stderr,
        output.stdout
    );
}

// behavior-graph-builder-rust: A `[builder]` key that neither the core nor the Rust builder reads stops the command as a reading error, with status 2
#[test]
fn an_unknown_builder_key_is_refused() {
    let repo = sample_with(|repo| {
        repo.replace(
            API_PROFILE,
            "workspace = \"Cargo.toml\"\n",
            "workspace = \"Cargo.toml\"\nworkspce = \"Cargo.toml\"\n",
        )
    });
    expect_reading_error(&repo, "workspce");
}

// behavior-graph-builder-rust: A profile of the Rust builder without `workspace` under `[builder]` is a reading error
#[test]
fn a_profile_without_a_workspace_is_refused() {
    let repo = sample_with(|repo| repo.replace(API_PROFILE, "workspace = \"Cargo.toml\"\n", ""));
    expect_reading_error(&repo, "workspace");
}

// behavior-graph-builder-rust: A `statements` selection in a Rust profile is a reading error
#[test]
fn a_statements_selection_is_refused() {
    let repo = sample_with(|repo| {
        repo.append(API_PROFILE, "\n[[fact]]\nname = \"main_statement\"\nselect = [{ statements = { in_method = \"main\" } }]\ncolumns = { method = \"callee_name\" }\n");
    });
    expect_reading_error(&repo, "statements");
}

// behavior-graph-builder-rust: When rust-analyzer ends with a failure, `azimuth structure units` ends with status 2 and names the structure profile
#[test]
fn a_failed_rust_analyzer_fails_the_command() {
    let repo =
        sample_with(|repo| repo.append("api/Cargo.toml", "missing = { path = \"../nowhere\" }\n"));
    let output = azimuth(&repo, &["structure", "units"], &[]);
    output.expect_status(2);
    assert!(output.stderr.contains(API_PROFILE), "{}", output.stderr);
}

// behavior-graph-builder-rust: Without rust-analyzer, the builder's message names the `components` line of `rust-toolchain.toml`
#[test]
fn a_missing_rust_analyzer_is_named_with_its_components_line() {
    let repo = sample();
    let path = repo.path_without("rust-analyzer");
    let output = azimuth(&repo, &["structure", "units"], &[("PATH", &path)]);
    output.expect_status(2);
    assert!(
        output
            .stderr
            .contains("components = [\"rust-analyzer\", \"rust-src\"]"),
        "{}",
        output.stderr
    );
}

// Features and other areas

// behavior-graph-builder-rust: Code under a feature that is not a default feature gives no references
#[test]
fn code_under_a_feature_that_is_off_gives_no_reference() {
    assert!(
        !references_with_member(facts(), "format_amount").is_empty(),
        "the cli code is read: {:#}",
        facts()
    );
    assert!(
        references_with_member(facts(), "checksum").is_empty(),
        "{:#}",
        facts()
    );
}

// behavior-graph-builder-rust: The Rust builder takes the mounts of its own area and of the other areas from `azimuth/repository.toml` at the root
#[test]
fn the_mounts_of_the_repository_file_decide_the_area_of_a_crate() {
    let repo = sample_with(|repo| {
        repo.replace(
            "azimuth/repository.toml",
            "mounts = [\"payouts-cli\"]",
            "mounts = [\"payouts-cli\", \"tools\"]",
        );
        repo.replace(
            "azimuth/repository.toml",
            "mounts = [\"tools\"]",
            "mounts = []",
        );
        repo.append(CLI_PROFILE, "\n[[kind]]\nname = \"tool\"\nrole = \"shared\"\nmatch = { path = \"tools/src/lib.rs\" }\nunit_name = \"Tools\"\n");
    });
    expect_reference(
        &read_json(&repo, "facts"),
        "report",
        "Tools",
        "format_amount",
    );
}

fn references_into_tools() -> Vec<&'static Value> {
    references_with_member(facts(), "format_amount")
        .into_iter()
        .filter(|reference| reference["from"] == "report")
        .collect()
}

// behavior-graph-builder-rust: A call from the crate of the area `cli` into the crate under `tools/`, which lies in the area `tools`, gives a reference with `to_file` and `to_line` in place of `to`
#[test]
fn a_call_into_another_area_names_the_file_and_the_line() {
    let references = references_into_tools();
    assert!(!references.is_empty(), "{:#}", facts());
    for reference in references {
        assert_eq!(reference["to_file"], "tools/src/lib.rs", "{reference:#}");
        assert!(reference["to_line"].is_u64(), "{reference:#}");
        assert_eq!(reference.get("to"), None, "{reference:#}");
    }
}

// behavior-graph-builder-rust: The `to_line` of such a reference is the line of the name of the item in its declaration
#[test]
fn the_line_is_that_of_the_name_in_the_declaration() {
    let line = line_of(source(), "tools/src/lib.rs", "pub fn format_amount");
    let references = references_into_tools();
    assert!(!references.is_empty(), "{:#}", facts());
    assert!(
        references
            .iter()
            .all(|reference| reference["to_line"].as_u64() == Some(line)),
        "{references:#?}"
    );
}

// behavior-graph-builder-rust: A member of the workspace that lies in another area gives no unit, no unclaimed file and no row of `package`
#[test]
fn a_member_of_another_area_is_not_reported() {
    let in_tools = |file: &str| file.starts_with("tools/");
    assert!(
        !entries(units(), "units")
            .iter()
            .flat_map(files_of)
            .any(|file| in_tools(&file)),
        "{:#}",
        units()
    );
    assert!(
        !entries(units(), "unclaimed")
            .iter()
            .any(|entry| in_tools(text(entry, "file"))),
        "{:#}",
        units()
    );
    assert!(
        !rows(facts(), "package")
            .iter()
            .any(|row| in_tools(text(row, "file"))),
        "{:#}",
        facts()
    );
}

/// A registry that holds the invented crate `payouts-bank`, outside the repository.
fn vendored_bank(repo: &Repo) {
    let vendor = repo.beside("vendor");
    let source = vendor.join("payouts-bank/src");
    std::fs::create_dir_all(&source).unwrap();
    std::fs::write(
        source.join("lib.rs"),
        "pub fn transfer_through_the_bank() {}\n",
    )
    .unwrap();
    std::fs::write(
        vendor.join("payouts-bank/Cargo.toml"),
        "[package]\nname = \"payouts-bank\"\nversion = \"1.0.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    std::fs::write(
        vendor.join("payouts-bank/.cargo-checksum.json"),
        format!("{{\"files\":{{}},\"package\":\"{}\"}}", "0".repeat(64)),
    )
    .unwrap();
    repo.write(
        ".cargo/config.toml",
        &format!("[source.crates-io]\nreplace-with = \"vendored\"\n\n[source.vendored]\ndirectory = \"{}\"\n", vendor.display()),
    );
}

// behavior-graph-builder-rust: A call into a crate from a registry gives no reference
#[test]
fn a_call_into_a_registry_crate_gives_no_reference() {
    let repo = sample_with(|repo| {
        vendored_bank(repo);
        repo.replace(
            "api/Cargo.toml",
            "[dev-dependencies]",
            "payouts-bank = \"1\"\n\n[dev-dependencies]",
        );
        repo.append(
            POLICY,
            "\npub fn pay_out() {\n    payouts_bank::transfer_through_the_bank();\n}\n",
        );
    });
    let document = read_json(&repo, "facts");
    expect_reference(&document, "Policy", "ApiRoot", "limit");
    assert!(
        references_with_member(&document, "transfer_through_the_bank").is_empty(),
        "{document:#}"
    );
}

// behavior-graph-builder-rust: An `impl` in the area `cli` of a trait of the area `tools` is listed with `interface_file` and `interface_line` in place of `interface`
#[test]
fn an_impl_of_a_trait_of_another_area_names_its_place() {
    let entry = entries(facts(), "implementations")
        .iter()
        .find(|entry| entry["area"] == "cli")
        .unwrap_or_else(|| panic!("no implementation in cli: {:#}", facts()));
    assert_eq!(entry["interface_file"], "tools/src/lib.rs", "{entry:#}");
    assert_eq!(
        entry["interface_line"].as_u64(),
        Some(line_of(source(), "tools/src/lib.rs", "pub trait Formatter")),
        "{entry:#}"
    );
    assert_eq!(entry.get("interface"), None, "{entry:#}");
}

// behavior-graph-builder-rust: A call into a crate of the repository whose item has no place in the index of rust-analyzer makes the calling file unreadable
#[test]
fn a_call_to_an_item_with_no_place_makes_the_file_unreadable() {
    let repo = sample_with(|repo| {
        repo.append("tools/src/lib.rs", "\nmacro_rules! standard_fee {\n    () => {\n        pub fn standard_fee() -> u64 {\n            2\n        }\n    };\n}\n\nstandard_fee!();\n");
        repo.append(
            "payouts-cli/src/report.rs",
            "\npub fn fee() -> u64 {\n    payouts_tools::standard_fee()\n}\n",
        );
    });
    assert_eq!(
        unreadable_files(&read_json(&repo, "facts")),
        names(&["payouts-cli/src/report.rs"])
    );
}

// What each test calls

// behavior-graph-builder-rust: `azimuth structure facts` lists under `tests` each test function of the Rust sample with its unit, its file and its first and last line
#[test]
fn each_test_function_has_an_entry() {
    let slice_tests = "api/src/payouts/approve_payout/tests.rs";
    let reject = "api/src/payouts/reject_payout.rs";
    let integration = "api/tests/approve.rs";
    let report = "payouts-cli/src/report/tests.rs";
    let expected: BTreeSet<(String, u64, u64)> = BTreeSet::from([
        test_from_attribute_to_end(
            source(),
            slice_tests,
            "an_approved_payout_gives_a_receipt",
            "/// Check:",
        ),
        test_from_attribute_to_end(
            source(),
            slice_tests,
            "an_amount_over_the_limit_is_not_allowed",
            "#[test]",
        ),
        test_from_attribute_to_end(source(), reject, "a_rejection_has_its_own_route", "#[test]"),
        test_from_attribute_to_end(source(), integration, "the_limit_is_positive", "#[test]"),
        test_from_attribute_to_end(source(), report, "a_total_is_written_in_cents", "#[test]"),
    ]);
    let found: BTreeSet<(String, u64, u64)> = entries(facts(), "tests")
        .iter()
        .map(|test| {
            (
                text(test, "file").to_string(),
                test["first_line"].as_u64().unwrap(),
                test["last_line"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(found, expected, "{:#}", facts());
    for (file, unit) in [
        (slice_tests, SLICE_TESTS),
        (reject, REJECT_TESTS),
        (integration, "tests/approve"),
    ] {
        assert!(
            entries(facts(), "tests")
                .iter()
                .filter(|test| test["file"] == file)
                .all(|test| test["unit"] == unit),
            "{file}: {:#}",
            facts()
        );
    }
}

// behavior-graph-builder-rust: A call that a Rust test makes through a function of its own unit is among the `references` of its entry of `tests`
#[test]
fn a_call_through_a_helper_is_in_the_entry() {
    let entry = test_entry(
        facts(),
        source(),
        "api/src/payouts/approve_payout/tests.rs",
        "an_approved_payout_gives_a_receipt",
    );
    assert!(
        entries(entry, "references")
            .iter()
            .any(|reference| reference["to"] == SLICE_UNIT && reference["member"] == "handle"),
        "{entry:#}"
    );
}

// behavior-graph-builder-rust: A reference of a Rust test into another area carries `to_file` and `to_line` in its entry of `tests`
#[test]
fn a_test_reference_into_another_area_names_the_place() {
    let entry = test_entry(
        facts(),
        source(),
        "payouts-cli/src/report/tests.rs",
        "a_total_is_written_in_cents",
    );
    let reference = entries(entry, "references")
        .iter()
        .find(|reference| reference["member"] == "format_amount")
        .unwrap_or_else(|| panic!("no call of format_amount: {entry:#}"));
    assert_eq!(reference["to_file"], "tools/src/lib.rs", "{entry:#}");
    assert!(reference["to_line"].is_u64(), "{entry:#}");
    assert_eq!(reference.get("to"), None, "{entry:#}");
}

fn expect_first_line(function: &str, marker: &str) {
    let file = "api/src/payouts/approve_payout/tests.rs";
    let expected = test_from_attribute_to_end(source(), file, function, marker).1;
    assert_eq!(
        test_entry(facts(), source(), file, function)["first_line"].as_u64(),
        Some(expected)
    );
}

// behavior-graph-builder-rust: The `first_line` of a Rust test's entry of `tests` is the line of the first attribute or doc comment of the test function, such as `#[test]` or `/// Check:`
#[test]
fn a_test_starts_at_its_doc_comment() {
    expect_first_line("an_approved_payout_gives_a_receipt", "/// Check:");
}

// behavior-graph-builder-rust: The `first_line` of a Rust test's entry of `tests` is the line of the first attribute or doc comment of the test function, such as `#[test]` or `/// Check:`
#[test]
fn a_test_without_a_doc_comment_starts_at_its_attribute() {
    expect_first_line("an_amount_over_the_limit_is_not_allowed", "#[test]");
}

// The cache

const API_CACHE: &str = ".azimuth/graph/api";

/// One run of the builder over one area, started as the core starts it, with what it printed on
/// both streams.
fn builder_pass(repo: &Repo, area: &str, profiles: &[&str], cache: &str) -> Output {
    let mut command = Command::new(binaries_dir().join("azimuth-graph-rust"));
    command
        .current_dir(repo.root())
        .arg("--root")
        .arg(repo.root());
    for profile in profiles {
        command.args(["--profile", profile]);
    }
    command
        .args(["--area", area, "--project-file", PROJECT_FILE])
        .args(["--cache", cache])
        .envs(toolchain_env());
    let output = run_with_limit(command);
    output.expect_status(0);
    output
}

fn api_pass(repo: &Repo) -> Output {
    builder_pass(repo, "api", &[API_PROFILE], API_CACHE)
}

/// A pass with a cache folder that no pass has written, over the tree as it is.
fn cold_document(repo: &Repo) -> Value {
    builder_pass(repo, "api", &[API_PROFILE], ".azimuth/graph/cold").json()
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

fn expect_stored_document(output: &Output) {
    assert!(
        output.stderr.lines().any(|line| line == "stored document"),
        "no stored document:\n{}",
        output.stderr
    );
}

fn expect_full_pass_after(edit: impl FnOnce(&Repo)) {
    let repo = sample();
    api_pass(&repo);
    edit(&repo);
    expect_full_pass(&api_pass(&repo));
}

// behavior-graph-builder-rust: After a pass the Rust builder has stored its document in `.azimuth/graph/<area>/`
#[test]
fn a_pass_stores_its_document_in_the_folder_of_the_area() {
    let repo = sample();
    let printed = api_pass(&repo).json();
    let stored: Value =
        azimuth_tests::serde_json::from_str(&repo.read(&format!("{API_CACHE}/document.json")))
            .expect("a document");
    assert_eq!(stored, printed);
}

// behavior-graph-builder-rust: After a pass the Rust builder has stored its document in `.azimuth/graph/<area>/`
#[test]
fn a_structure_command_leaves_a_stored_document_for_each_area() {
    let repo = sample();
    read_json(&repo, "units");
    for area in ["api", "cli"] {
        let file = format!(".azimuth/graph/{area}/document.json");
        assert!(repo.path(&file).is_file(), "no {file}");
    }
}

/// A folder to put before the `PATH`, whose `rust-analyzer` writes each of its starts into `log`
/// and runs the real one.
fn logged_rust_analyzer(repo: &Repo) -> (String, std::path::PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let path = std::env::var_os("PATH").expect("a PATH");
    let real = std::env::split_paths(&path)
        .map(|folder| folder.join("rust-analyzer"))
        .find(|program| program.is_file())
        .expect("rust-analyzer on the PATH");
    let folder = repo.beside("logged");
    std::fs::create_dir_all(&folder).expect("a folder");
    let log = repo.beside("rust-analyzer.log");
    let script = folder.join("rust-analyzer");
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\necho \"$@\" >> '{}'\nexec '{}' \"$@\"\n",
            log.display(),
            real.display()
        ),
    )
    .expect("a script");
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755))
        .expect("an executable script");
    let mut folders = vec![folder, binaries_dir()];
    folders.extend(std::env::split_paths(&path));
    let path = std::env::join_paths(folders).expect("a PATH");
    (path.into_string().expect("a PATH in UTF-8"), log)
}

// behavior-graph-builder-rust: A second run with no edit returns the stored document and starts no rust-analyzer
#[test]
fn a_second_run_starts_no_rust_analyzer() {
    let repo = sample();
    let (path, log) = logged_rust_analyzer(&repo);
    let run = || {
        azimuth(&repo, &["structure", "units"], &[("PATH", &path)]).expect_status(0);
    };
    run();
    assert!(
        log.is_file(),
        "the first run started no logged rust-analyzer"
    );
    std::fs::remove_file(&log).expect("the log is removed");
    run();
    let starts = std::fs::read_to_string(&log).unwrap_or_default();
    assert_eq!(starts, "", "the second run started rust-analyzer");
}

// behavior-graph-builder-rust: A second run with no edit returns the stored document and starts no rust-analyzer
#[test]
fn a_second_run_says_that_it_returns_the_stored_document() {
    let repo = sample();
    api_pass(&repo);
    expect_stored_document(&api_pass(&repo));
}

// behavior-graph-builder-rust: The stored document equals the document of a cold pass over the same tree
#[test]
fn the_stored_document_equals_a_cold_pass() {
    let repo = sample();
    api_pass(&repo);
    let second = api_pass(&repo);
    expect_stored_document(&second);
    assert_eq!(second.json(), cold_document(&repo));
}

// behavior-graph-builder-rust: The stored document equals the document of a cold pass over the same tree
#[test]
fn the_document_stored_after_an_edit_equals_a_cold_pass() {
    let repo = sample();
    api_pass(&repo);
    repo.append(
        POLICY,
        "\npub fn check_fee(amount: u64) -> bool {\n    check_amount(amount)\n}\n",
    );
    api_pass(&repo);
    let third = api_pass(&repo);
    expect_stored_document(&third);
    assert_eq!(third.json(), cold_document(&repo));
}

// behavior-graph-builder-rust: The stored document equals the document of a cold pass over the same tree
#[test]
fn an_added_test_crate_takes_a_full_pass() {
    expect_full_pass_after(|repo| {
        repo.write(
            "api/tests/reject.rs",
            "#[test]\nfn a_rejected_payout_is_kept() {}\n",
        )
    });
}

// behavior-graph-builder-rust: The stored document equals the document of a cold pass over the same tree
#[test]
fn a_removed_source_file_takes_a_full_pass() {
    expect_full_pass_after(|repo| repo.remove("api/tests/approve.rs"));
}

// behavior-graph-builder-rust: The stored document equals the document of a cold pass over the same tree
#[test]
fn an_edit_of_an_included_file_takes_a_full_pass() {
    expect_full_pass_after(|repo| {
        repo.append(
            "api/src/payouts/approve_payout/approval_email.txt",
            "\nThe payout was approved.\n",
        )
    });
}

// behavior-graph-builder-rust: The stored document equals the document of a cold pass over the same tree
#[test]
fn an_edit_of_the_mounts_takes_a_full_pass() {
    expect_full_pass_after(|repo| {
        repo.replace(
            "azimuth/repository.toml",
            "mounts = [\"api\", \"domain\"]",
            "mounts = [\"api\"]",
        )
    });
}

// behavior-graph-builder-rust: After an edit of a source file it takes a full pass
#[test]
fn an_edit_of_a_source_file_takes_a_full_pass() {
    expect_full_pass_after(|repo| repo.append(POLICY, "\npub fn check_fee() {}\n"));
}

// behavior-graph-builder-rust: After an edit of a `Cargo.toml`, of `Cargo.lock` or of `rust-toolchain.toml` it takes a full pass
#[test]
fn an_edit_of_a_manifest_takes_a_full_pass() {
    expect_full_pass_after(|repo| repo.append("api/Cargo.toml", "\n# edited\n"));
}

// behavior-graph-builder-rust: After an edit of a `Cargo.toml`, of `Cargo.lock` or of `rust-toolchain.toml` it takes a full pass
#[test]
fn an_edit_of_the_workspace_manifest_takes_a_full_pass() {
    expect_full_pass_after(|repo| repo.append("Cargo.toml", "\n# edited\n"));
}

// behavior-graph-builder-rust: After an edit of a `Cargo.toml`, of `Cargo.lock` or of `rust-toolchain.toml` it takes a full pass
#[test]
fn an_edit_of_the_lock_file_takes_a_full_pass() {
    expect_full_pass_after(|repo| repo.append("Cargo.lock", "\n# edited\n"));
}

// behavior-graph-builder-rust: After an edit of a `Cargo.toml`, of `Cargo.lock` or of `rust-toolchain.toml` it takes a full pass
#[test]
fn an_edit_of_the_toolchain_file_takes_a_full_pass() {
    expect_full_pass_after(|repo| repo.append("rust-toolchain.toml", "\n# edited\n"));
}

// behavior-graph-builder-rust: An edit of the structure profile takes a full pass
#[test]
fn an_edit_of_the_structure_profile_takes_a_full_pass() {
    expect_full_pass_after(|repo| {
        repo.replace(
            API_PROFILE,
            "name = \"environment_read\"",
            "name = \"settings_read\"",
        )
    });
}

// behavior-graph-builder-rust: An edit of the structure profile takes a full pass
#[test]
fn an_edit_of_a_concern_file_takes_a_full_pass() {
    let concern = "azimuth/structure/facts.toml";
    let repo = sample_with(|repo| {
        repo.write(
            concern,
            "[[fact]]\nname = \"limit_read\"\nselect = [{ call = { receiver = \"std::env\", method = \"var\" } }]\ncolumns = { method = \"callee_name\" }\n",
        )
    });
    let pass = || builder_pass(&repo, "api", &[API_PROFILE, concern], API_CACHE);
    pass();
    repo.replace(concern, "limit_read", "limit_lookup");
    expect_full_pass(&pass());
}

// behavior-graph-builder-rust: An edit of the structure profile takes a full pass
#[test]
fn a_document_of_another_builder_version_takes_a_full_pass() {
    let repo = sample();
    api_pass(&repo);
    // The version of the builder is an input of the stored document, as the profile is.
    let inputs = format!("{API_CACHE}/inputs.json");
    repo.replace(&inputs, &cli_version(), "0.0.0");
    expect_full_pass(&api_pass(&repo));
}

// behavior-graph-builder-rust: A stored document that cannot be read takes a full pass
#[test]
fn a_document_that_cannot_be_read_takes_a_full_pass() {
    expect_full_pass_after(|repo| repo.write(&format!("{API_CACHE}/document.json"), "{"));
}

// behavior-graph-builder-rust: A stored document that cannot be read takes a full pass
#[test]
fn a_missing_document_takes_a_full_pass() {
    expect_full_pass_after(|repo| repo.remove(&format!("{API_CACHE}/document.json")));
}

// behavior-graph-builder-rust: A stored document that cannot be read takes a full pass
#[test]
fn inputs_that_cannot_be_read_take_a_full_pass() {
    expect_full_pass_after(|repo| repo.write(&format!("{API_CACHE}/inputs.json"), "{"));
}

// behavior-graph-builder-rust: After an edit of a file of another area that the workspace builds, the builder takes a full pass
#[test]
fn an_edit_of_a_file_of_another_area_takes_a_full_pass() {
    expect_full_pass_after(|repo| repo.append("tools/src/lib.rs", "\npub fn unused() {}\n"));
}

// behavior-graph-builder-rust: After an edit of a file of another area that the workspace builds, the builder takes a full pass
#[test]
fn a_moved_line_of_another_area_is_named_anew() {
    let repo = sample();
    let pass = || builder_pass(&repo, "cli", &[CLI_PROFILE], ".azimuth/graph/cli");
    pass();
    let file = "tools/src/lib.rs";
    repo.replace(file, "/// Writes an amount", "\n\n/// Writes an amount");
    let second = pass();
    expect_full_pass(&second);
    let document = second.json();
    let reference = references_with_member(&document, "format_amount")
        .into_iter()
        .find(|reference| reference["to_file"] == file)
        .unwrap_or_else(|| panic!("no reference into {file}: {document:#}"));
    assert_eq!(
        reference["to_line"].as_u64(),
        Some(line_of(&repo, file, "fn format_amount(")),
        "{reference:#}"
    );
}

// The builder in the release

/// A `PATH` whose first folder holds a `rust-analyzer` of this script.
fn path_with_rust_analyzer(repo: &Repo, script: &str) -> String {
    use std::os::unix::fs::PermissionsExt;
    let folder = repo.beside("other-rust-analyzer");
    std::fs::create_dir_all(&folder).expect("a folder");
    let program = folder.join("rust-analyzer");
    std::fs::write(&program, script).expect("a script");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
        .expect("an executable script");
    let mut folders = vec![folder, binaries_dir()];
    folders.extend(std::env::split_paths(
        &std::env::var_os("PATH").expect("a PATH"),
    ));
    std::env::join_paths(folders)
        .expect("a PATH")
        .into_string()
        .expect("a PATH in UTF-8")
}

/// The refusal of a rust-analyzer that names itself `version` and can do nothing else.
fn expect_outside_the_range(version: &str) {
    let repo = sample();
    let script = format!(
        "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo 'rust-analyzer {version} (0000000 2020-01-01)'; exit 0; fi\nexit 1\n"
    );
    let path = path_with_rust_analyzer(&repo, &script);
    let output = azimuth(&repo, &["structure", "units"], &[("PATH", &path)]);
    output.expect_status(2);
    let named = format!("rust-analyzer {version}");
    let message = output
        .stderr
        .lines()
        .find(|line| line.contains("outside the range this builder was tested with, "))
        .unwrap_or_else(|| panic!("no refusal of the range:\n{}", output.stderr));
    assert!(message.contains(&named), "the version is not named: {message}");
    let range = message
        .split_once("tested with, ")
        .map(|(_, range)| range)
        .unwrap_or_default();
    let (low, high) = range
        .split_once(" to ")
        .unwrap_or_else(|| panic!("no range: {message}"));
    for bound in [low, high] {
        assert!(
            bound.starts_with(|c: char| c.is_ascii_digit()),
            "a bound of the range is no version: {message}"
        );
    }
}

// behavior-graph-builder-rust: With a rust-analyzer outside the tested range the builder refuses it, naming the version and the range
#[test]
fn a_rust_analyzer_older_than_the_tested_range_is_refused() {
    expect_outside_the_range("1.0.0");
}

// behavior-graph-builder-rust: With a rust-analyzer outside the tested range the builder refuses it, naming the version and the range
#[test]
fn a_rust_analyzer_newer_than_the_tested_range_is_refused() {
    expect_outside_the_range("999.0.0");
}

fn expect_how_to_install_rust_analyzer(output: &Output) {
    output.expect_status(2);
    assert!(
        output
            .stderr
            .contains("rustup component add rust-analyzer rust-src"),
        "{}",
        output.stderr
    );
}

// behavior-graph-builder-rust: Without rust-analyzer the message names the missing program and how to install it
#[test]
fn a_missing_rust_analyzer_is_named_with_the_rustup_command() {
    let repo = sample();
    let path = repo.path_without("rust-analyzer");
    let output = azimuth(&repo, &["structure", "units"], &[("PATH", &path)]);
    expect_how_to_install_rust_analyzer(&output);
}

// behavior-graph-builder-rust: Without rust-analyzer the message names the missing program and how to install it
#[test]
fn a_toolchain_without_the_component_is_named_with_the_rustup_command() {
    let repo = sample();
    // What the proxy of rustup does for a toolchain that lacks the component.
    let script = "#!/bin/sh\necho \"error: 'rust-analyzer' is not installed for the toolchain\" >&2\nexit 1\n";
    let path = path_with_rust_analyzer(&repo, script);
    let output = azimuth(&repo, &["structure", "units"], &[("PATH", &path)]);
    expect_how_to_install_rust_analyzer(&output);
}

// behavior-graph-builder-rust: `azimuth-graph-rust --version` prints the version and nothing else
#[test]
fn the_builder_prints_its_version_and_nothing_else() {
    build_the_builder();
    let output = Command::new(binaries_dir().join("azimuth-graph-rust"))
        .arg("--version")
        .output()
        .expect("the builder starts");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("{}\n", cli_version())
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

// Resource finders

const APP_SETTINGS: &str = "api/appsettings.json";
const DEVELOPMENT_SETTINGS: &str = "api/appsettings.Development.json";
const TOOL_SETTINGS: &str = "tools/appsettings.json";

/// The sample with a `[[resource]]` entry for the environment, one for the settings files, and
/// settings files in two areas, of which a kind claims one.
fn with_resources(repo: &Repo) {
    repo.append(
        API_PROFILE,
        r#"
[[kind]]
name = "app-settings"
role = "shared"
match = { path = "api/appsettings.json" }
unit_name = "app-settings"

[[resource]]
kind = "setting"
edge = "uses"
select = [{ call = { receiver = ["std::env"], method = ["var"] } }]
name = "argument_text:0"
separators = [":", "__"]

[[resource]]
kind = "setting"
edge = "defines"
files = "**/appsettings*.json"
keys = "json"
separators = [":", "__"]
"#,
    );
    repo.write(
        APP_SETTINGS,
        "{\n  \"AllowedHosts\": \"*\",\n  \"Payouts\": {\n    \"Limits\": 5,\n    \"Export\": {\n      \"Folder\": \"exports\"\n    }\n  }\n}\n",
    );
    repo.write(
        DEVELOPMENT_SETTINGS,
        "{\n  \"Ledger\": {\n    \"Verbose\": true\n  }\n}\n",
    );
    repo.write(
        TOOL_SETTINGS,
        "{\n  \"Tools\": {\n    \"Currency\": \"EUR\"\n  }\n}\n",
    );
}

/// What `structure facts` prints over the sample with its resource entries, read once.
fn resource_facts() -> &'static Value {
    static FACTS: OnceLock<Value> = OnceLock::new();
    FACTS.get_or_init(|| read_json(&sample_with(with_resources), "facts"))
}

fn resource_names_at<'a>(document: &'a Value, file: &str) -> BTreeSet<&'a str> {
    rows(document, "resource")
        .iter()
        .filter(|row| row["file"] == file)
        .map(|row| text(&row["columns"], "name"))
        .collect()
}

fn resource_row<'a>(document: &'a Value, file: &str, name: &str) -> &'a Value {
    let found: Vec<&Value> = rows(document, "resource")
        .iter()
        .filter(|row| row["file"] == file && row["columns"]["name"] == name)
        .collect();
    assert_eq!(found.len(), 1, "rows of `{name}` at {file}: {document:#}");
    found[0]
}

// behavior-graph-builder-rust: `std::env::var("PAYOUTS_LIMIT")` under a `[[resource]]` entry with the receiver `std::env` is a `setting` that its unit uses
#[test]
fn a_read_of_the_environment_is_a_setting_that_the_slice_uses() {
    let row = resource_row(resource_facts(), SLICE, "PAYOUTS_LIMIT");

    assert_eq!(
        (
            row["line"].as_u64(),
            text(&row["columns"], "kind"),
            text(&row["columns"], "edge"),
            text(row, "unit"),
        ),
        (
            Some(line_of(source(), SLICE, "std::env::var")),
            "setting",
            "uses",
            SLICE_UNIT,
        )
    );
}

// behavior-graph-builder-rust: A `[[resource]]` entry with `files` and `keys` over the Rust sample gives a row for each key
#[test]
fn a_files_entry_gives_a_row_for_each_key_that_holds_a_value() {
    assert_eq!(
        resource_names_at(resource_facts(), APP_SETTINGS),
        BTreeSet::from(["AllowedHosts", "Payouts:Limits", "Payouts:Export:Folder"])
    );
    assert_eq!(
        resource_names_at(resource_facts(), DEVELOPMENT_SETTINGS),
        BTreeSet::from(["Ledger:Verbose"])
    );
}

// behavior-graph-builder-rust: A `[[resource]]` entry with `files` and `keys` over the Rust sample gives a row for each key
#[test]
fn a_row_from_a_claimed_file_names_its_unit() {
    let row = resource_row(resource_facts(), APP_SETTINGS, "Payouts:Limits");

    assert_eq!(row["unit"], "app-settings", "{row:#}");
}

// behavior-graph-builder-rust: A `[[resource]]` entry with `files` and `keys` over the Rust sample gives a row for each key
#[test]
fn a_row_from_an_unclaimed_file_has_no_unit() {
    let row = resource_row(resource_facts(), DEVELOPMENT_SETTINGS, "Ledger:Verbose");

    assert_eq!(row.get("unit"), None, "{row:#}");
}

// behavior-graph-builder-rust: A `[[resource]]` entry with `files` and `keys` over the Rust sample gives a row for each key
#[test]
fn a_files_entry_reads_no_file_of_another_area() {
    let settings: BTreeSet<&str> = rows(resource_facts(), "resource")
        .iter()
        .map(|row| text(row, "file"))
        .filter(|file| file.ends_with(".json"))
        .collect();

    assert_eq!(
        settings,
        BTreeSet::from([APP_SETTINGS, DEVELOPMENT_SETTINGS])
    );
}

/// The sample where `POLICY` reads one setting by a written name and one by a name that the code
/// builds with `expression`.
fn with_a_built_name(expression: &str) -> Repo {
    sample_with(|repo| {
        with_resources(repo);
        repo.append(
            POLICY,
            &format!("\npub fn configured(currency: &str) -> bool {{\n    let fallback = std::env::var(\"PAYOUTS_FALLBACK\").is_ok();\n    fallback || std::env::var({expression}).is_ok()\n}}\n"),
        );
    })
}

fn expect_only_the_written_name(expression: &str) {
    let document = read_json(&with_a_built_name(expression), "facts");

    assert_eq!(
        resource_names_at(&document, POLICY),
        BTreeSet::from(["PAYOUTS_FALLBACK"])
    );
}

// behavior-graph-builder-rust: A setting name that the code builds at run time gives no row
#[test]
fn a_formatted_setting_name_gives_no_row() {
    expect_only_the_written_name("format!(\"PAYOUTS_LIMIT_{currency}\")");
}

// behavior-graph-builder-rust: A setting name that the code builds at run time gives no row
#[test]
fn a_setting_name_from_a_variable_gives_no_row() {
    expect_only_the_written_name("currency");
}

// behavior-graph-builder-rust: A setting name that the code builds at run time gives no row
#[test]
fn a_call_with_a_built_setting_name_is_listed_as_unread() {
    let repo = with_a_built_name("currency");
    let line = line_of(&repo, POLICY, "std::env::var(currency)");

    let document = read_json(&repo, "facts");

    let unread: Vec<Option<u64>> = entries(&document, "unread")
        .iter()
        .filter(|call| call["file"] == POLICY)
        .map(|call| call["line"].as_u64())
        .collect();
    assert_eq!(unread, [Some(line)], "{document:#}");
}

// behavior-graph-builder-rust: The stored document equals the document of a cold pass over the same tree
#[test]
fn an_edit_of_a_settings_file_takes_a_full_pass() {
    let repo = sample_with(with_resources);
    api_pass(&repo);

    repo.replace(APP_SETTINGS, "\"Limits\": 5", "\"Ceiling\": 5");

    expect_full_pass(&api_pass(&repo));
}

// behavior-graph-builder-rust: The stored document equals the document of a cold pass over the same tree
#[test]
fn an_added_settings_file_takes_a_full_pass() {
    let repo = sample_with(with_resources);
    api_pass(&repo);

    repo.write(
        "api/appsettings.Production.json",
        "{\n  \"Payouts\": {\n    \"Limits\": 9\n  }\n}\n",
    );

    expect_full_pass(&api_pass(&repo));
}
