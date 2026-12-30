//! The real adapter for `cargo test`, `azimuth-cargo`, and the small Cargo packages its tests run
//! it against. The adapter is built once per test binary into the folder that holds the CLI, where
//! the core finds it beside itself. A package is written in a temporary folder with no dependency,
//! so building it needs only Rust and no network, and each package has a target folder of its own.
//! Until `adapters/cargo/` holds the adapter, every test that starts it fails at the build.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

use azimuth_tests::*;
use serde_json::Value;
use tempfile::TempDir;

pub const ADAPTER: &str = "azimuth-cargo";

/// A `mod` of a test target that writes a file into the package's own folder. The path is fixed
/// at compile time, so a test finds it whatever the folder its process runs from.
pub const RECORD: &str = r#"
#[allow(dead_code)]
fn record(name: &str, text: &str) {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("records");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(name), text).unwrap();
}
"#;

/// Writes one read file into the folder `AZIMUTH_READS` names, as the code of a team's tests would.
pub const READS: &str = r##"
#[allow(dead_code)]
fn reads_folder() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var("AZIMUTH_READS").expect("AZIMUTH_READS is not set"))
}

#[allow(dead_code)]
fn write_read(file: &str, name: &str, phase: &str, note: &str) {
    let read = format!(
        r#"{{"name":"{name}","phase":"{phase}","report":{{"format":1,"component":"{name}","applying":"possible","note":"{note}"}}}}"#
    );
    std::fs::write(reads_folder().join(file), read).unwrap();
}
"##;

/// The adapter's binary beside the CLI, built once for this test binary with the same profile.
pub fn adapter_binary() -> PathBuf {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT
        .get_or_init(|| {
            let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
            assert!(
                workspace.join("adapters/cargo/Cargo.toml").is_file(),
                "the adapter's code is not in {} yet",
                workspace.join("adapters/cargo").display()
            );
            let dir = binaries_dir();
            let profile_folder = dir
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap()
                .to_string();
            let profile = if profile_folder == "debug" {
                "dev".to_string()
            } else {
                profile_folder
            };
            let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
            let mut command = Command::new(cargo);
            command
                .current_dir(&workspace)
                .args([
                    "build",
                    "--quiet",
                    "--profile",
                    &profile,
                    "--package",
                    ADAPTER,
                    "--bin",
                    ADAPTER,
                ])
                .env("CARGO_TARGET_DIR", dir.parent().unwrap());
            let output = run_with_time_limit(command, Duration::from_secs(900), None);
            assert_eq!(
                output.status,
                0,
                "cargo could not build {ADAPTER}:\n{}",
                output.text()
            );
            let binary = dir.join(ADAPTER);
            assert!(
                binary.is_file(),
                "{ADAPTER} is not in {} after the build",
                dir.display()
            );
            binary
        })
        .clone()
}

/// The variables of the machine's Rust installation, which a command started with a cleared
/// environment and another home folder needs to find its toolchain.
pub fn rust_environment() -> Vec<(String, String)> {
    let home = std::env::var("HOME").unwrap_or_default();
    let mut variables = vec![
        (
            "RUSTUP_HOME".to_string(),
            std::env::var("RUSTUP_HOME").unwrap_or_else(|_| format!("{home}/.rustup")),
        ),
        (
            "CARGO_HOME".to_string(),
            std::env::var("CARGO_HOME").unwrap_or_else(|_| format!("{home}/.cargo")),
        ),
    ];
    if let Ok(toolchain) = std::env::var("RUSTUP_TOOLCHAIN") {
        variables.push(("RUSTUP_TOOLCHAIN".to_string(), toolchain));
    }
    variables
}

/// The command `cargo` for a package, with what a build needs and nothing the running `cargo test`
/// left in the environment for its own tests.
fn clean_command(program: &Path, dir: &Path, target: &Path) -> Command {
    let mut command = Command::new(program);
    command.current_dir(dir);
    for (name, _) in std::env::vars() {
        if (name.starts_with("CARGO_") && name != "CARGO_HOME")
            || name.starts_with("AZIMUTH_")
            || name == "RUST_TEST_THREADS"
        {
            command.env_remove(name);
        }
    }
    command
        .env("CARGO_TARGET_DIR", target)
        .env("CARGO_TERM_COLOR", "never");
    command
}

/// A Cargo package, or several, in a temporary folder that stands for a repository.
pub struct Package {
    temp: TempDir,
    pub name: String,
}

impl Package {
    /// A package `name` at the root of the repository, with a library that has no test.
    pub fn new(name: &str) -> Package {
        let package = Package::empty(name);
        package.write("Cargo.toml", &manifest(name, ""));
        package.write("src/lib.rs", "pub fn answer() -> u32 {\n    42\n}\n");
        package
    }

    /// A package of the conformance kit: a folder of `tests/fixtures/cargo-kit/`, copied to the root.
    pub fn from_kit(name: &str) -> Package {
        let package = Package::empty(name);
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/cargo-kit")
            .join(name);
        assert!(source.is_dir(), "no fixture {}", source.display());
        copy_tree(&source, &package.root());
        package
    }

    /// A repository with nothing in it yet.
    pub fn empty(name: &str) -> Package {
        Package {
            temp: tempfile::Builder::new()
                .prefix("azimuth-cargo-")
                .tempdir()
                .unwrap(),
            name: name.to_string(),
        }
    }

    /// A workspace whose members are `(folder, package)` pairs, each with a library.
    pub fn workspace(members: &[(&str, &str)]) -> Package {
        let package = Package::empty("workspace");
        let list: Vec<String> = members
            .iter()
            .map(|(folder, _)| format!("\"{folder}\""))
            .collect();
        package.write(
            "Cargo.toml",
            &format!(
                "[workspace]\nresolver = \"2\"\nmembers = [{}]\n",
                list.join(", ")
            ),
        );
        for (folder, name) in members {
            package.write(&format!("{folder}/Cargo.toml"), &manifest(name, ""));
            package.write(
                &format!("{folder}/src/lib.rs"),
                "pub fn answer() -> u32 {\n    42\n}\n",
            );
        }
        package
    }

    pub fn root(&self) -> PathBuf {
        self.temp.path().join("repository")
    }

    pub fn path(&self, relative: &str) -> PathBuf {
        self.root().join(relative)
    }

    pub fn target(&self) -> PathBuf {
        self.temp.path().join("target")
    }

    pub fn write(&self, relative: &str, text: &str) {
        let path = self.path(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    pub fn read(&self, relative: &str) -> String {
        std::fs::read_to_string(self.path(relative))
            .unwrap_or_else(|error| panic!("{relative}: {error}"))
    }

    pub fn exists(&self, relative: &str) -> bool {
        self.path(relative).exists()
    }

    /// What a test wrote with `RECORD`, or `None` when it wrote nothing under that name.
    pub fn recorded(&self, file: &str) -> Option<String> {
        std::fs::read_to_string(self.path(&format!("records/{file}"))).ok()
    }

    /// A run request for the suite in `folder`, with no condition and no component.
    pub fn request_in(&self, folder: &str, checks: &[&str]) -> Value {
        let all = self.marked_ids();
        let checks: Vec<&str> = if checks.is_empty() {
            all.iter().map(String::as_str).collect()
        } else {
            checks.to_vec()
        };
        json!({
            "format": "adapter-request-1",
            "verb": "run",
            "suite": folder,
            "marker_key": "Check",
            "checks": checks,
            "condition": {},
            "components": [],
        })
    }

    /// A run request for the package at the root. With no id given, it asks for every Check that
    /// a doc comment in the package names.
    pub fn request(&self, checks: &[&str]) -> Value {
        self.request_in(".", checks)
    }

    fn marked_ids(&self) -> Vec<String> {
        let mut ids = std::collections::BTreeSet::new();
        for file in files_under(&self.root()) {
            if file.extension().is_none_or(|extension| extension != "rs") {
                continue;
            }
            for line in std::fs::read_to_string(file).unwrap().lines() {
                if let Some(rest) = line.trim_start().strip_prefix("/// ") {
                    if let Some((key, id)) = rest.split_once(": ") {
                        if matches!(key, "Check" | "Proof") && !id.contains(' ') {
                            ids.insert(id.to_string());
                        }
                    }
                }
            }
        }
        ids.into_iter().collect()
    }

    /// The adapter's command as the core starts it: in the suite's folder.
    pub fn command_in(&self, folder: &str) -> Command {
        let mut command = clean_command(&adapter_binary(), &self.path(folder), &self.target());
        command.envs(rust_environment());
        command
    }

    /// Starts the adapter with one request on standard input and the given extra environment.
    pub fn start_with(&self, request: &Value, env: &[(&str, &str)]) -> Output {
        let folder = request["suite"].as_str().unwrap_or(".");
        let mut command = self.command_in(folder);
        command.envs(env.iter().copied());
        run_with_time_limit(
            command,
            Duration::from_secs(300),
            Some(&request.to_string()),
        )
    }

    pub fn start(&self, request: &Value) -> Output {
        self.start_with(request, &[])
    }

    /// A launch that must give a report: status 0 and `adapter-report-1`.
    pub fn report(&self, request: &Value) -> Report {
        self.report_with(request, &[])
    }

    pub fn report_with(&self, request: &Value, env: &[(&str, &str)]) -> Report {
        let output = self.start_with(request, env);
        output.expect_status(0);
        let document = output.json();
        assert_eq!(
            document["format"], "adapter-report-1",
            "{document:#}\n{}",
            output.stderr
        );
        Report {
            document,
            stderr: output.stderr,
        }
    }

    /// The launch of every Check of the package at the root.
    pub fn report_for(&self, checks: &[&str]) -> Report {
        self.report(&self.request(checks))
    }

    /// `cargo` itself in a folder of the package, for a test that needs a fact about Cargo.
    pub fn cargo(&self, folder: &str, args: &[&str]) -> Output {
        self.cargo_in(&self.path(folder), args)
    }

    pub fn cargo_in(&self, folder: &Path, args: &[&str]) -> Output {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        let mut command = clean_command(Path::new(&cargo), folder, &self.target());
        command.envs(rust_environment()).args(args);
        run_with_time_limit(command, Duration::from_secs(300), None)
    }
}

pub fn manifest(name: &str, extra: &str) -> String {
    format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\npublish = false\n\n{extra}")
}

/// The adapter's report, with what the adapter said on standard error. When a test fails while it
/// holds one, both are printed, so a failed assertion on the report shows why it was written.
pub struct Report {
    pub document: Value,
    pub stderr: String,
}

impl std::ops::Deref for Report {
    type Target = Value;
    fn deref(&self) -> &Value {
        &self.document
    }
}

impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.document, f)
    }
}

impl Drop for Report {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!(
                "the adapter's standard error:\n{}\nits report:\n{:#}",
                self.stderr, self.document
            );
        }
    }
}

impl Report {
    pub fn tests(&self) -> Vec<Value> {
        self.document["tests"]
            .as_array()
            .cloned()
            .unwrap_or_default()
    }

    /// The one entry whose name contains `name`.
    pub fn test(&self, name: &str) -> Value {
        let found: Vec<Value> = self
            .tests()
            .into_iter()
            .filter(|test| test["name"].as_str().unwrap_or_default().contains(name))
            .collect();
        assert_eq!(
            found.len(),
            1,
            "{name} is listed {} times: {:#}",
            found.len(),
            self.document
        );
        found[0].clone()
    }

    /// The one entry whose name is the function's name, with or without the modules before it.
    pub fn exact(&self, name: &str) -> Value {
        let found: Vec<Value> = self
            .tests()
            .into_iter()
            .filter(|test| {
                test["name"]
                    .as_str()
                    .is_some_and(|text| text == name || text.ends_with(&format!("::{name}")))
            })
            .collect();
        assert_eq!(
            found.len(),
            1,
            "{name} is listed {} times: {:#}",
            found.len(),
            self.document
        );
        found[0].clone()
    }

    pub fn outcome_exact(&self, name: &str) -> String {
        self.exact(name)["outcome"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    }

    pub fn outcome(&self, name: &str) -> String {
        self.test(name)["outcome"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    }

    pub fn has_test(&self, name: &str) -> bool {
        self.tests()
            .iter()
            .any(|test| test["name"].as_str().unwrap_or_default().contains(name))
    }

    /// The names of the tests that carry the Check, in the report's order.
    pub fn tests_of_check(&self, check: &str) -> Vec<String> {
        self.tests()
            .into_iter()
            .filter(|test| {
                test["checks"]
                    .as_array()
                    .is_some_and(|checks| checks.iter().any(|id| id == check))
            })
            .map(|test| test["name"].as_str().unwrap_or_default().to_string())
            .collect()
    }

    /// Every read of the component `name`, over all the entries that carry that name.
    pub fn reads_of(&self, name: &str) -> Vec<Value> {
        self.document["components"]
            .as_array()
            .unwrap_or_else(|| panic!("the report has no `components`: {:#}", self.document))
            .iter()
            .filter(|entry| entry["name"] == name)
            .flat_map(|entry| entry["reads"].as_array().cloned().unwrap_or_default())
            .collect()
    }

    pub fn all_reads(&self) -> Vec<Value> {
        self.document["components"]
            .as_array()
            .map(|entries| {
                entries
                    .iter()
                    .flat_map(|entry| entry["reads"].as_array().cloned().unwrap_or_default())
                    .collect()
            })
            .unwrap_or_default()
    }
}

/// The ids of the Checks a test file marks, each on its own test, written as a test target
/// `tests/<target>.rs` of the package at the root. A `body` that is not a function gets no test.
pub fn marked_test(check: &str, name: &str, body: &str) -> String {
    format!("/// Check: {check}\n#[test]\nfn {name}() {{\n    {body}\n}}\n")
}

/// The sample's real Cargo package, `tests/sample/cargo`, as a suite of the sample repository.
pub mod cargo_sample {
    use azimuth_tests::*;

    pub const SUITE: &str = "cargo";
    pub const TESTS: &str = "cargo/tests/payouts.rs";
    pub const PASSES: &str = "payout-waits-for-review";
    pub const FAILS: &str = "payout-at-the-limit-waits-for-review";
    pub const IGNORED: &str = "payout-of-a-test-account-skips-review";
    pub const MODULE: &str = "payout-amounts-round-down";
    pub const READS: &str = "payout-reads-its-component";
    pub const CHECKS: [&str; 5] = [PASSES, FAILS, IGNORED, MODULE, READS];

    const SPECIFICATION: &str = "# Payouts

A payout is money sent to a person.

### Requirement: payout-review-limit
A payout above the review limit waits for a person.
Reason: a large payout sent by mistake is hard to get back.

#### Scenario: payout-waits-for-review
A payout above the limit is held for review.

#### Scenario: payout-at-the-limit-waits-for-review
A payout of exactly the limit is held for review as well.

#### Scenario: payout-of-a-test-account-skips-review
A payout of a test account is released with no review.

### Requirement: payout-amounts-are-whole-cents
An amount is rounded down to whole cents.
Reason: the bank moves no part of a cent.

#### Scenario: payout-amounts-round-down
A part of a cent is dropped.

### Requirement: payout-is-sent-through-components
A payout reaches the bank through a component.
Reason: the bank is reached in one place.

#### Scenario: payout-reads-its-component
The component reports how it was started.
";

    const VERIFICATION: &str = "### Requirement: payout-review-limit
#### Scenario: payout-waits-for-review
- Check: payout-waits-for-review
  Suite: payout-limits
  A payout above the limit waits.

#### Scenario: payout-at-the-limit-waits-for-review
- Check: payout-at-the-limit-waits-for-review
  Suite: payout-limits
  A payout at the limit waits.

#### Scenario: payout-of-a-test-account-skips-review
- Check: payout-of-a-test-account-skips-review
  Suite: payout-limits
  A payout of a test account is released.

### Requirement: payout-amounts-are-whole-cents
#### Scenario: payout-amounts-round-down
- Check: payout-amounts-round-down
  Suite: payout-limits
  Amounts drop a part of a cent.

### Requirement: payout-is-sent-through-components
#### Scenario: payout-reads-its-component
- Check: payout-reads-its-component
  Suite: payout-limits
  The component writes its reads.
";

    /// Declares the package as a suite run by the real adapter, writes the model for its Checks,
    /// and gives the repository the Rust installation and a target folder of its own.
    pub fn add_suite(repo: &mut Repo) {
        add_suite_with_adapter(repo, "azimuth-cargo");
    }

    pub fn add_suite_with_adapter(repo: &mut Repo, adapter: &str) {
        repo.write("azimuth/capabilities/payouts/intent.md", SPECIFICATION);
        repo.write("azimuth/capabilities/payouts/verification.md", VERIFICATION);
        repo.append(
            PROJECT_FILE,
            &format!(
                "\n[[suite]]\nname = \"payout-limits\"\narea = \"all\"\npath = \"{SUITE}\"\nadapter = \"{adapter}\"\nmarker = \"/// Check: <id>\"\nneeds = []\n"
            ),
        );
        use_rust(repo);
        repo.commit_all("a suite run by cargo test");
    }

    /// The Rust installation of the machine and a target folder for builds, for every later start.
    pub fn use_rust(repo: &mut Repo) {
        for (name, value) in super::rust_environment() {
            repo.set_env(&name, &value);
        }
        let target = repo.beside("cargo-target");
        repo.set_env("CARGO_TARGET_DIR", target.to_str().unwrap());
    }
}
