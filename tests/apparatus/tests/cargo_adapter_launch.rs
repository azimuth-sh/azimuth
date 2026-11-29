//! The adapter for `cargo test` behind the CLI: where the CLI finds it, which version it accepts,
//! the project file's line, the table of runners behind `azimuth init`, the time limit and the
//! stop, and the sample's real Cargo package run end to end. The rows are those of
//! `docs/increments/cargo-test-adapter.md`.
//!
//! A test that needs a CLI in a folder of its own version copies the CLI into
//! `<home>/.azimuth/versions/<version>/`, as the install script does, and puts a stand-in
//! `azimuth-cargo` beside it: a script that answers `--version`, keeps the request it is sent and
//! hands the launch to the real adapter. The `PATH` of such a launch holds no folder of the
//! test's own build, so only the version folder can lead to an adapter.

use std::collections::BTreeSet;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use azimuth_tests::*;
use serde_json::Value;

#[allow(dead_code)]
#[path = "support/cargo_adapter.rs"]
mod cargo_adapter;
use cargo_adapter::cargo_sample;
use cargo_adapter::*;

const INSTALL_LINE: &str = "curl -fsSL https://azimuth.sh/install | sh";

fn suite_of<'a>(document: &'a Value, name: &str) -> &'a Value {
    document["suites"]
        .as_array()
        .unwrap()
        .iter()
        .find(|suite| suite["name"] == name)
        .unwrap_or_else(|| panic!("{document:#}"))
}

fn sample_with_suite() -> Repo {
    let mut repo = Repo::sample();
    cargo_sample::add_suite(&mut repo);
    repo
}

/// A copy of the CLI in the folder of its own version, with a stand-in adapter beside it when one
/// is given. Returns the folder.
fn install_cli(repo: &Repo, stand_in: Option<&str>) -> PathBuf {
    let folder = repo.beside("machine/.azimuth/versions").join(cli_version());
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::copy(binaries_dir().join("azimuth"), folder.join("azimuth")).unwrap();
    if let Some(script) = stand_in {
        let path = folder.join(ADAPTER);
        std::fs::write(&path, script).unwrap();
        set_mode(&path, 0o755);
    }
    folder
}

/// A script that prints `version` for `--version`; for a launch it writes the request it was sent
/// into `request` and hands the launch to the real adapter. Each start with no arguments is a line
/// in `starts`.
fn stand_in(version: &str, request: &Path, starts: &Path) -> String {
    format!(
        "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo {version}; exit 0; fi\necho started >> '{}'\ncat > '{}'\nexec '{}' < '{}'\n",
        starts.display(),
        request.display(),
        adapter_binary().display(),
        request.display()
    )
}

/// The `PATH` of a machine with Rust and with no .NET and no npm, and with no folder of this test
/// build, so that the adapter beside the CLI under test cannot be found through it. The text
/// adapter of the sample's other suite is linked into a folder of its own that comes first.
fn machine_path(repo: &Repo) -> String {
    let build = binaries_dir();
    let tools = repo.beside("machine-tools");
    std::fs::create_dir_all(&tools).unwrap();
    let _ = std::os::unix::fs::symlink(
        build.join("text-suite-adapter"),
        tools.join("text-suite-adapter"),
    );
    let hidden = repo.path_without_programs(&["dotnet", "npx"]);
    let mut dirs = vec![tools, PathBuf::from(&rust_environment()[1].1).join("bin")];
    dirs.extend(std::env::split_paths(&hidden).filter(|dir| {
        dir != &build && dir != &build.join("deps") && dir != &build.parent().unwrap().join("debug")
    }));
    std::env::join_paths(dirs)
        .unwrap()
        .to_string_lossy()
        .to_string()
}

fn run_installed(repo: &Repo, cli: &Path) -> Output {
    let path = machine_path(repo);
    repo.azimuth_from(cli, &["run", "--json"], &[("PATH", &path)])
}

// behavior-cargo: The adapter is a binary of the CLI's own release
#[test]
fn the_adapter_is_a_binary() {
    let bytes = std::fs::read(adapter_binary()).unwrap();
    let native = bytes.starts_with(&[0x7f, b'E', b'L', b'F'])
        || bytes.starts_with(&[0xcf, 0xfa, 0xed, 0xfe])
        || bytes.starts_with(&[0xca, 0xfe, 0xba, 0xbe]);
    assert!(
        native,
        "the adapter is no executable binary: it starts with {:?}",
        &bytes[..4.min(bytes.len())]
    );
}

// behavior-cargo: The CLI starts the adapter from the folder of the CLI's own version
#[test]
fn the_cli_starts_the_adapter_from_the_folder_of_its_own_version() {
    let repo = sample_with_suite();
    let (request, starts) = (repo.beside("request.json"), repo.beside("starts.log"));
    let folder = install_cli(&repo, Some(&stand_in(&cli_version(), &request, &starts)));
    let document = run_installed(&repo, &folder.join("azimuth")).json();
    assert_eq!(
        suite_of(&document, "payout-limits")["launch"],
        "ok",
        "{document:#}"
    );
    assert!(
        request.is_file(),
        "the stand-in beside the CLI was not started"
    );

    // Started through the link the install script makes, the CLI still looks in its version's folder.
    let linked = repo.beside("machine/.azimuth/bin");
    std::fs::create_dir_all(&linked).unwrap();
    std::os::unix::fs::symlink(folder.join("azimuth"), linked.join("azimuth")).unwrap();
    std::fs::remove_file(&request).unwrap();
    let document = run_installed(&repo, &linked.join("azimuth")).json();
    assert_eq!(
        suite_of(&document, "payout-limits")["launch"],
        "ok",
        "{document:#}"
    );
    assert!(
        request.is_file(),
        "the CLI did not look in its version's folder through the link"
    );
}

// behavior-cargo: The CLI refuses an adapter whose `--version` differs from its own
#[test]
fn the_cli_refuses_an_adapter_whose_version_differs() {
    let repo = sample_with_suite();
    let (request, starts) = (repo.beside("request.json"), repo.beside("starts.log"));
    let folder = install_cli(&repo, Some(&stand_in(OTHER_CLI, &request, &starts)));
    let output = run_installed(&repo, &folder.join("azimuth"));
    assert_ne!(output.status, 0, "{}", output.text());
    assert!(
        !request.exists(),
        "the adapter of another version was sent a launch"
    );
    let document = output.json();
    assert_ne!(
        suite_of(&document, "payout-limits")["launch"],
        "ok",
        "{document:#}"
    );
    for check in cargo_sample::CHECKS {
        assert_eq!(state_of(&document, check), "owed", "{document:#}");
    }
}

// behavior-cargo: When it refuses, the CLI prints the install line
#[test]
fn when_it_refuses_the_cli_prints_the_install_line() {
    let repo = sample_with_suite();
    let (request, starts) = (repo.beside("request.json"), repo.beside("starts.log"));
    let folder = install_cli(&repo, Some(&stand_in(OTHER_CLI, &request, &starts)));
    let output = run_installed(&repo, &folder.join("azimuth"));
    let lines: Vec<&str> = output
        .stderr
        .lines()
        .filter(|line| line.contains("azimuth.sh/install"))
        .collect();
    assert!(
        !lines.is_empty(),
        "the refusal prints no install line:\n{}",
        output.stderr
    );
    for line in lines {
        let at = line
            .find(INSTALL_LINE)
            .unwrap_or_else(|| panic!("the printed command is not the install line: {line:?}"));
        assert_eq!(line[at + INSTALL_LINE.len()..].trim(), "", "{line:?}");
    }
}

// behavior-cargo: The project file's line for this adapter is `azimuth-cargo`
#[test]
fn init_writes_azimuth_cargo_as_the_adapter() {
    let repo = Repo::sample_before_init_with_cargo("main");
    let output = init_without_other_stacks(&repo);
    output.expect_status(0);
    let project = parse_toml(&repo.read(PROJECT_FILE));
    let suites = project["suite"]
        .as_array()
        .unwrap_or_else(|| panic!("init listed no suite:\n{}", output.text()));
    let cargo: Vec<&toml::Value> = suites
        .iter()
        .filter(|suite| suite["path"].as_str() == Some("cargo"))
        .collect();
    assert_eq!(cargo.len(), 1, "{project:?}");
    assert_eq!(
        cargo[0]["adapter"].as_str(),
        Some("azimuth-cargo"),
        "{project:?}"
    );
}

/// Init on a machine with no .NET and no npm, so that only the Rust stack can be found.
fn init_without_other_stacks(repo: &Repo) -> Output {
    for folder in ["dotnet", "playwright", "reading-room"] {
        if repo.path(folder).exists() {
            repo.remove(folder);
        }
    }
    let path = repo.path_without_programs(&["dotnet", "npx"]);
    repo.azimuth_with_env(&["init"], &[("PATH", &path)])
}

// behavior-cargo: The marker form in the table is `/// Check: <id>`
#[test]
fn init_writes_the_doc_comment_marker_form() {
    let repo = Repo::sample_before_init_with_cargo("main");
    init_without_other_stacks(&repo).expect_status(0);
    let project = parse_toml(&repo.read(PROJECT_FILE));
    let suite = project["suite"]
        .as_array()
        .unwrap()
        .iter()
        .find(|suite| suite["path"].as_str() == Some("cargo"))
        .unwrap();
    assert_eq!(
        suite["marker"].as_str(),
        Some("/// Check: <id>"),
        "{project:?}"
    );
}

/// A repository with one Rust package at `tools/payout-tool`, with the files given, before init,
/// started with the CLI in a folder of its own version that has no adapter beside it.
fn init_with_the_adapter_absent(files: &[(&str, &str)]) -> Output {
    let repo = Repo::sample_before_init("main");
    init_without_adapter(&repo, files)
}

fn init_without_adapter(repo: &Repo, files: &[(&str, &str)]) -> Output {
    for folder in ["dotnet", "playwright", "reading-room"] {
        if repo.path(folder).exists() {
            repo.remove(folder);
        }
    }
    for (name, text) in files {
        repo.write(&format!("tools/payout-tool/{name}"), text);
    }
    repo.commit_all("a Rust package");
    let cli = install_cli(repo, None);
    let path = machine_path(repo);
    repo.azimuth_from(&cli.join("azimuth"), &["init"], &[("PATH", &path)])
}

const PACKAGE: &str =
    "[package]\nname = \"payout-tool\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

// behavior-cargo: Init recognizes the stack by a `Cargo.toml` with a `[package]` that has a `tests/` folder or a `#[cfg(test)]` module
#[test]
fn init_recognizes_the_stack_by_cargo_toml_with_a_package_that_has_tests() {
    let with_folder = init_with_the_adapter_absent(&[
        ("Cargo.toml", PACKAGE),
        ("src/lib.rs", ""),
        ("tests/payouts.rs", ""),
    ]);
    with_folder.expect_status(0);
    assert!(
        with_folder.text().contains("azimuth-cargo"),
        "a package with a tests/ folder is not named:\n{}",
        with_folder.text()
    );

    let with_module = init_with_the_adapter_absent(&[
        ("Cargo.toml", PACKAGE),
        (
            "src/lib.rs",
            "#[cfg(test)]\nmod tests {\n    #[test]\n    fn holds() {}\n}\n",
        ),
    ]);
    assert!(
        with_module.text().contains("azimuth-cargo"),
        "a package with a test module is not named:\n{}",
        with_module.text()
    );

    let without_tests = init_with_the_adapter_absent(&[
        ("Cargo.toml", PACKAGE),
        ("src/lib.rs", "pub fn answer() -> u32 { 42 }\n"),
    ]);
    assert!(
        !without_tests.text().contains("azimuth-cargo"),
        "a package with no test is named:\n{}",
        without_tests.text()
    );

    let workspace = init_with_the_adapter_absent(&[
        ("Cargo.toml", "[workspace]\nmembers = []\n"),
        ("tests/payouts.rs", ""),
    ]);
    assert!(
        !workspace.text().contains("azimuth-cargo"),
        "a manifest with no [package] is named:\n{}",
        workspace.text()
    );
}

// behavior-cargo: The command and install line in the table are `azimuth-cargo` and the CLI's own install line
#[test]
fn the_table_gives_azimuth_cargo_and_the_clis_own_install_line() {
    let output = init_with_the_adapter_absent(&[
        ("Cargo.toml", PACKAGE),
        ("src/lib.rs", ""),
        ("tests/payouts.rs", ""),
    ]);
    let text = output.text();
    assert!(text.contains("azimuth-cargo"), "{text}");
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| line.contains("azimuth.sh/install"))
        .collect();
    assert!(
        !lines.is_empty(),
        "init prints no install line for the Rust stack:\n{text}"
    );
    for line in lines {
        let at = line
            .find(INSTALL_LINE)
            .unwrap_or_else(|| panic!("the printed command is not the install line: {line:?}"));
        assert_eq!(line[at + INSTALL_LINE.len()..].trim(), "", "{line:?}");
    }
}

// behavior-cargo: `azimuth-cargo --version` prints the version and nothing else
#[test]
fn azimuth_cargo_version_prints_the_version_and_nothing_else() {
    let output = run_with_time_limit(
        {
            let mut command = Command::new(adapter_binary());
            command.arg("--version");
            command
        },
        Duration::from_secs(30),
        None,
    );
    output.expect_status(0);
    assert_eq!(output.stdout, format!("{}\n", cli_version()));
    assert_eq!(output.stderr, "");
}

// behavior-cargo: The core finds the command first in its own version's folder
#[test]
fn the_core_finds_the_command_first_in_its_own_versions_folder() {
    let repo = sample_with_suite();
    let (request, starts) = (repo.beside("request.json"), repo.beside("starts.log"));
    let folder = install_cli(&repo, Some(&stand_in(&cli_version(), &request, &starts)));
    let decoys = repo.beside("decoys");
    std::fs::create_dir_all(&decoys).unwrap();
    let decoy = decoys.join(ADAPTER);
    std::fs::write(
        &decoy,
        format!(
            "#!/bin/sh\necho decoy >> '{}'\necho {}\n",
            repo.beside("decoy.log").display(),
            cli_version()
        ),
    )
    .unwrap();
    set_mode(&decoy, 0o755);
    let path = format!("{}:{}", decoys.display(), machine_path(&repo));
    let document = repo
        .azimuth_from(
            &folder.join("azimuth"),
            &["run", "--json"],
            &[("PATH", &path)],
        )
        .json();
    assert_eq!(
        suite_of(&document, "payout-limits")["launch"],
        "ok",
        "{document:#}"
    );
    assert!(
        request.is_file(),
        "the adapter of the version's folder was not the one started"
    );
    assert!(
        !repo.beside("decoy.log").exists(),
        "the adapter on the PATH was started"
    );
}

// behavior-cargo: A copy of another version on the `PATH` is never taken
#[test]
fn a_copy_of_another_version_on_the_path_is_never_taken() {
    let repo = sample_with_suite();
    let (request, starts) = (repo.beside("request.json"), repo.beside("starts.log"));
    let folder = install_cli(&repo, Some(&stand_in(&cli_version(), &request, &starts)));
    let decoys = repo.beside("decoys");
    std::fs::create_dir_all(&decoys).unwrap();
    let decoy = decoys.join(ADAPTER);
    std::fs::write(&decoy, format!("#!/bin/sh\necho started >> '{}'\nif [ \"$1\" = \"--version\" ]; then echo {OTHER_CLI}; fi\n", repo.beside("decoy.log").display())).unwrap();
    set_mode(&decoy, 0o755);
    let path = format!("{}:{}", decoys.display(), machine_path(&repo));
    let document = repo
        .azimuth_from(
            &folder.join("azimuth"),
            &["run", "--json"],
            &[("PATH", &path)],
        )
        .json();
    assert_eq!(
        suite_of(&document, "payout-limits")["launch"],
        "ok",
        "{document:#}"
    );
    assert!(
        !repo.beside("decoy.log").exists(),
        "a copy on the PATH was started, even for its version"
    );
}

// behavior-cargo: The sample holds one small real Cargo package, run with the real adapter
#[test]
fn the_sample_holds_one_small_real_cargo_package_run_with_the_real_adapter() {
    let repo = sample_with_suite();
    let document = repo.run_json(&[], 1);
    for check in [
        cargo_sample::PASSES,
        cargo_sample::MODULE,
        cargo_sample::READS,
    ] {
        assert_eq!(
            state_of(&document, check),
            "passed",
            "{check}: {document:#}"
        );
    }
    assert_eq!(
        state_of(&document, cargo_sample::FAILS),
        "failed",
        "{document:#}"
    );
    assert_eq!(
        state_of(&document, cargo_sample::IGNORED),
        "owed",
        "{document:#}"
    );
    assert_eq!(
        suite_of(&document, "payout-limits")["launch"],
        "ok",
        "{document:#}"
    );
}

// behavior-cargo: That package needs only Rust
#[test]
fn that_package_needs_only_rust() {
    let manifest = std::fs::read_to_string(sample_source().join("cargo/Cargo.toml")).unwrap();
    let table = parse_toml(&manifest);
    assert!(table.contains_key("package"), "{manifest}");
    for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
        assert!(
            table.get(section).is_none_or(|value| value
                .as_table()
                .is_some_and(|dependencies| dependencies.is_empty())),
            "the sample's package has {section}"
        );
    }
    assert!(!sample_source().join("cargo/build.rs").exists());
    // Cargo itself, with no network at all, builds it and lists nothing else but the package.
    let lock = std::fs::read_to_string(sample_source().join("cargo/Cargo.lock")).unwrap();
    assert_eq!(lock.matches("[[package]]").count(), 1, "{lock}");
    let repo = sample_with_suite();
    let package = Package::empty("sample");
    let output = package.cargo_in(&repo.path("cargo"), &["test", "--offline", "--no-run"]);
    output.expect_status(0);
}

const SLEEPS: &str = r#"
#[allow(dead_code)]
fn record(name: &str, text: &str) {
    use std::io::Write;
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("records");
    std::fs::create_dir_all(&folder).unwrap();
    let mut out = std::fs::OpenOptions::new().create(true).append(true).open(folder.join(name)).unwrap();
    out.write_all(format!("{text}\n").as_bytes()).unwrap();
}

/// Check: payout-waits-for-review
#[test]
fn takes_a_while_first() {
    record("pids", &std::process::id().to_string());
    std::thread::sleep(std::time::Duration::from_secs(SECONDS));
}

/// Check: payout-at-the-limit-waits-for-review
#[test]
fn takes_a_while_second() {
    record("pids", &std::process::id().to_string());
    std::thread::sleep(std::time::Duration::from_secs(SECONDS));
}

/// Check: payout-of-a-test-account-skips-review
#[test]
fn takes_a_while_third() {
    record("pids", &std::process::id().to_string());
    std::thread::sleep(std::time::Duration::from_secs(SECONDS));
}
"#;

fn limited(repo: &Repo, minutes: u32) {
    repo.append(PROJECT_FILE, &format!("time_limit_minutes = {minutes}\n"));
}

fn assert_nothing_was_stored(repo: &Repo, document: &Value, checks: &[&str]) {
    assert_eq!(
        suite_of(document, "payout-limits")["launch"],
        "timed out",
        "{document:#}"
    );
    for check in checks {
        assert_eq!(state_of(document, check), "owed", "{document:#}");
        assert_eq!(reason_of(document, check), "no result", "{document:#}");
        assert!(
            repo.results_of(check).is_empty(),
            "a timed-out launch wrote a result for {check}"
        );
    }
}

// behavior-cargo: The adapter starts one process per test inside one launch
#[test]
fn the_adapter_starts_one_process_per_test_inside_one_launch() {
    let mut repo = Repo::sample();
    cargo_sample::add_suite(&mut repo);
    repo.write("cargo/tests/payouts.rs", &SLEEPS.replace("SECONDS", "0"));
    let (request, starts) = (repo.beside("request.json"), repo.beside("starts.log"));
    let folder = install_cli(&repo, Some(&stand_in(&cli_version(), &request, &starts)));
    let document = run_installed(&repo, &folder.join("azimuth")).json();
    assert_eq!(
        suite_of(&document, "payout-limits")["launch"],
        "ok",
        "{document:#}"
    );
    let launches = std::fs::read_to_string(&starts).unwrap();
    assert_eq!(
        launches.lines().count(),
        1,
        "the adapter was started more than once:\n{launches}"
    );
    let pids: BTreeSet<String> = std::fs::read_to_string(repo.path("cargo/records/pids"))
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect();
    assert_eq!(
        pids.len(),
        3,
        "three tests did not run as three processes: {pids:?}"
    );
}

// behavior-cargo: The limit counts from the start of the adapter to its exit, so the build counts
#[test]
fn the_limit_counts_from_the_start_of_the_adapter_so_the_build_counts() {
    let mut repo = Repo::sample();
    cargo_sample::add_suite(&mut repo);
    limited(&repo, 1);
    repo.write(
        "cargo/build.rs",
        "fn main() {\n    std::thread::sleep(std::time::Duration::from_secs(75));\n}\n",
    );
    let document = repo.run_json(&[], 1);
    assert_nothing_was_stored(&repo, &document, &cargo_sample::CHECKS);
}

// behavior-cargo: The one limit covers every test process of the launch
// behavior-cargo: A launch that timed out gives no result for any Check, also for tests that had finished
#[test]
fn the_one_limit_covers_every_test_process_and_a_timed_out_launch_gives_no_result() {
    // No test takes the minute; together they take longer. The first has passed when the limit comes.
    let mut repo = Repo::sample();
    cargo_sample::add_suite(&mut repo);
    limited(&repo, 1);
    // One process at a time is what this test asks for: no test takes the minute, and together they do.
    repo.set_env("RUST_TEST_THREADS", "1");
    repo.write("cargo/tests/payouts.rs", &SLEEPS.replace("SECONDS", "22"));
    let document = repo.run_json(&[], 1);
    assert_nothing_was_stored(
        &repo,
        &document,
        &[
            cargo_sample::PASSES,
            cargo_sample::FAILS,
            cargo_sample::IGNORED,
        ],
    );
    let finished = std::fs::read_to_string(repo.path("cargo/records/pids")).unwrap_or_default();
    assert!(
        finished.lines().count() >= 2,
        "no test had finished when the limit came:\n{finished}"
    );
}

// behavior-cargo: The adapter is not told the limit
#[test]
fn the_adapter_is_not_told_the_limit() {
    let mut repo = Repo::sample();
    cargo_sample::add_suite(&mut repo);
    limited(&repo, 17);
    repo.write(
        "cargo/tests/payouts.rs",
        &format!(
            "{}\n{}",
            SLEEPS.replace("SECONDS", "0"),
            "/// Check: payout-amounts-round-down\n#[test]\nfn lists_its_variables() {\n    let names: Vec<String> = std::env::vars().map(|(name, value)| format!(\"{name}={value}\")).collect();\n    record(\"environment\", &names.join(\"\\n\"));\n}\n"
        ),
    );
    let (request, starts) = (repo.beside("request.json"), repo.beside("starts.log"));
    let folder = install_cli(&repo, Some(&stand_in(&cli_version(), &request, &starts)));
    let document = run_installed(&repo, &folder.join("azimuth")).json();
    assert_eq!(
        suite_of(&document, "payout-limits")["launch"],
        "ok",
        "{document:#}"
    );
    // The request's own fields, not the ids of the Checks it names: a Check's id may hold any word.
    let sent: Value = serde_json::from_str(&std::fs::read_to_string(&request).unwrap()).unwrap();
    for (key, value) in sent.as_object().unwrap() {
        let key = key.to_lowercase();
        assert!(
            !key.contains("limit")
                && !key.contains("minutes")
                && !key.contains("timeout")
                && !key.contains("deadline"),
            "the request tells the limit in `{key}`: {sent:#}"
        );
        if key != "checks" {
            let text = value.to_string();
            assert!(
                !["17", "1020", "1020000"]
                    .iter()
                    .any(|number| text.trim_matches('"') == *number),
                "the request tells the limit in the value of `{key}`: {sent:#}"
            );
        }
    }
    let environment = std::fs::read_to_string(repo.path("cargo/records/environment"))
        .unwrap()
        .to_lowercase();
    for line in environment.lines() {
        let (name, value) = line.split_once('=').unwrap_or((line, ""));
        assert!(
            !name.contains("limit") && !name.contains("timeout") && !name.contains("deadline"),
            "a test process is told the limit: {line}"
        );
        assert!(
            !["17", "1020", "1020000"].contains(&value),
            "a test process is told the limit: {line}"
        );
    }
}

extern "C" {
    fn kill(pid: i32, signal: i32) -> i32;
}

const HANGS: &str = r#"
/// Check: payout-waits-for-review
#[test]
fn hangs_until_the_launch_is_stopped() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("records");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("pid.tmp"), std::process::id().to_string()).unwrap();
    std::fs::rename(folder.join("pid.tmp"), folder.join("pid")).unwrap();
    std::thread::sleep(std::time::Duration::from_secs(300));
}
"#;

fn alive(pid: i32) -> bool {
    unsafe { kill(pid, 0) == 0 }
}

/// The adapter on a package whose one test hangs, in a process group of its own, with the test
/// running. Returns the child and the pid of the test's process.
fn hanging_launch(package: &Package) -> (std::process::Child, i32) {
    package.write("tests/payouts.rs", HANGS);
    let mut command = package.command_in(".");
    let mut child = command
        .process_group(0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    use std::io::Write;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(package.request(&[]).to_string().as_bytes())
        .unwrap();
    let began = Instant::now();
    loop {
        if let Some(pid) = package.recorded("pid") {
            return (child, pid.trim().parse().unwrap());
        }
        assert!(
            child.try_wait().unwrap().is_none(),
            "the adapter ended before the test hung"
        );
        assert!(
            began.elapsed() < Duration::from_secs(240),
            "the test never started"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn stop(child: &mut std::process::Child) -> String {
    assert_eq!(unsafe { kill(-(child.id() as i32), 2) }, 0);
    let began = Instant::now();
    while child.try_wait().unwrap().is_none() {
        assert!(
            began.elapsed() < Duration::from_secs(10),
            "the adapter did not exit after the stop"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    use std::io::Read;
    let mut stdout = String::new();
    child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut stdout)
        .unwrap();
    stdout
}

// behavior-cargo: An adapter that is asked to stop writes no report and exits
#[test]
fn an_adapter_that_is_asked_to_stop_writes_no_report_and_exits() {
    let package = Package::new("payouts");
    let (mut child, test) = hanging_launch(&package);
    let stdout = stop(&mut child);
    assert_eq!(stdout, "", "the stopped adapter wrote a report");
    unsafe { kill(test, 9) };
}

// behavior-cargo: A test process that is running when the stop comes is gone after the stop, with no help from the adapter
#[test]
fn a_test_process_that_is_running_when_the_stop_comes_is_gone_after_the_stop() {
    let package = Package::new("payouts");
    let (mut child, test) = hanging_launch(&package);
    assert!(alive(test));
    stop(&mut child);
    let began = Instant::now();
    while alive(test) {
        assert!(
            began.elapsed() < Duration::from_secs(10),
            "the test process {test} is still running after the stop"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}
