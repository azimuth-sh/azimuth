//! The adapter for `cargo test`, `azimuth-cargo`, behind the adapter contract: the marker, the
//! path of each test, the suite, `discover`, the build, the listing, one process per marked test,
//! the pass rule, `AZIMUTH_CONTEXT`, `AZIMUTH_READS` and the reads. The rows are those of
//! `docs/increments/cargo-test-adapter.md`.
//!
//! The tests start the real adapter, as the core does, against small Cargo packages that they
//! write into a temporary folder. A package has no dependency, so nothing is downloaded. Tests of
//! the adapter's own behavior look at what the test processes saw: each fixture test writes into
//! a `records/` folder of its package what its process was given (its arguments, its folder, its
//! variables). That code stands for a team's tests; no row is about it. Tests that need a fact
//! the report does not give put a recording `cargo` first on the `PATH`.
//!
//! The design gives the fields of the report (`format`, `adapter`, `build`, `tests` with `name`,
//! `checks`, `outcome` and `duration_ms`, and `components`). It does not give the form of a test's
//! `name`, so a test looks for a function's name inside it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use azimuth_tests::*;
use serde_json::Value;

#[allow(dead_code)]
#[path = "support/cargo_adapter.rs"]
mod cargo_adapter;
use cargo_adapter::cargo_sample;
use cargo_adapter::*;

fn strs(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

/// The package `payouts` with one test target `tests/payouts.rs` that holds `body` after the
/// helper that records.
fn with_target(body: &str) -> Package {
    let package = Package::new("payouts");
    package.write("tests/payouts.rs", &format!("{RECORD}\n{body}"));
    package
}

/// A `cargo` that writes its arguments into a log, one call to a line, and then runs the real one.
/// Returns the folder to put first on the `PATH` and the log.
fn recording_cargo(package: &Package) -> (PathBuf, PathBuf) {
    let bin = package.path("../recording-cargo");
    std::fs::create_dir_all(&bin).unwrap();
    let log = bin.join("calls.log");
    let real = which("cargo");
    let script = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec '{}' \"$@\"\n",
        log.display(),
        real.display()
    );
    let path = bin.join("cargo");
    std::fs::write(&path, script).unwrap();
    set_mode(&path, 0o755);
    (bin, log)
}

fn which(program: &str) -> PathBuf {
    let output = std::process::Command::new("sh")
        .args(["-c", &format!("command -v {program}")])
        .output()
        .unwrap();
    PathBuf::from(String::from_utf8(output.stdout).unwrap().trim())
}

fn path_with(first: &Path) -> String {
    let path = std::env::var("PATH").unwrap_or_default();
    format!("{}:{path}", first.display())
}

/// A launch with the recording `cargo` first on the `PATH`. Returns the report and every call.
fn launch_recording(package: &Package, request: &Value) -> (Report, Vec<String>) {
    let (bin, log) = recording_cargo(package);
    let report = package.report_with(request, &[("PATH", &path_with(&bin))]);
    let calls = std::fs::read_to_string(&log)
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect();
    (report, calls)
}

fn words(call: &str) -> Vec<&str> {
    call.split_whitespace().collect()
}

// behavior-cargo: A test function carries its marker as the doc comment `/// Check: <id>`
#[test]
fn a_test_function_carries_its_marker_as_a_doc_comment() {
    let package = with_target(&marked_test(
        "payout-waits-for-review",
        "holds_a_payout_above_the_limit",
        "",
    ));
    let report = package.report_for(&[]);
    assert_eq!(
        report.tests_of_check("payout-waits-for-review").len(),
        1,
        "{report:#}"
    );
    assert!(
        report.test("holds_a_payout_above_the_limit")["checks"]
            == json!(["payout-waits-for-review"])
    );
}

// behavior-cargo: The key in the doc comment is the suite's `marker_key`
#[test]
fn the_key_in_the_doc_comment_is_the_suites_marker_key() {
    let package = with_target(&format!(
        "{}{}",
        "/// Proof: payout-waits-for-review\n#[test]\nfn holds_a_payout_above_the_limit() {}\n",
        "/// Check: payout-is-sent\n#[test]\nfn sends_a_payout() {}\n"
    ));
    let mut request = package.request(&[]);
    request["marker_key"] = json!("Proof");
    let report = package.report(&request);
    assert_eq!(
        report.tests_of_check("payout-waits-for-review").len(),
        1,
        "{report:#}"
    );
    assert!(
        report.tests_of_check("payout-is-sent").is_empty(),
        "{report:#}"
    );
    assert!(
        !report.has_test("sends_a_payout"),
        "a marker of another key enrolled a test: {report:#}"
    );
}

// behavior-cargo: A marker on a test function enrolls that test
#[test]
fn a_marker_on_a_test_function_enrolls_that_test() {
    let package = with_target(&format!(
        "{}#[test]\nfn is_not_marked() {{}}\n",
        marked_test(
            "payout-waits-for-review",
            "holds_a_payout_above_the_limit",
            ""
        )
    ));
    let report = package.report_for(&[]);
    assert_eq!(report.tests().len(), 1, "{report:#}");
    assert!(report.has_test("holds_a_payout_above_the_limit"));
    assert!(!report.has_test("is_not_marked"), "{report:#}");
}

const MODULES: &str = r#"
/// Check: payout-amounts-round-down
mod rounding {
    #[test]
    fn keeps_whole_cents() {}

    #[test]
    fn drops_a_part_of_a_cent() {}

    mod fractions {
        #[test]
        fn drops_a_half() {}
    }
}

#[test]
fn is_outside_the_module() {}
"#;

// behavior-cargo: A marker on a module enrolls every test inside the module
#[test]
fn a_marker_on_a_module_enrolls_every_test_inside_the_module() {
    let report = with_target(MODULES).report_for(&[]);
    let enrolled = report.tests_of_check("payout-amounts-round-down");
    for name in ["keeps_whole_cents", "drops_a_part_of_a_cent"] {
        assert!(
            enrolled.iter().any(|entry| entry.contains(name)),
            "{name} is not enrolled: {report:#}"
        );
    }
    assert!(!report.has_test("is_outside_the_module"), "{report:#}");
}

// behavior-cargo: A marker on a module enrolls every test inside its nested modules
#[test]
fn a_marker_on_a_module_enrolls_every_test_inside_its_nested_modules() {
    let report = with_target(MODULES).report_for(&[]);
    let enrolled = report.tests_of_check("payout-amounts-round-down");
    assert!(
        enrolled.iter().any(|entry| entry.contains("drops_a_half")),
        "{report:#}"
    );
    assert_eq!(enrolled.len(), 3, "{report:#}");
}

// behavior-cargo: Lint finds the marker line, and the adapter runs the test the marker stands on
#[test]
fn lint_finds_the_marker_line_and_the_adapter_runs_the_test_the_marker_stands_on() {
    let mut repo = Repo::sample();
    cargo_sample::add_suite(&mut repo);
    assert!(repo.lint_findings(0).is_empty());
    // An id that no Scenario names is a finding at the line of the marker.
    repo.replace(
        cargo_sample::TESTS,
        "/// Check: payout-waits-for-review\n",
        "/// Check: payout-waits-for-review\n/// Check: payout-has-no-scenario\n",
    );
    let line = repo.line_of(cargo_sample::TESTS, "payout-has-no-scenario");
    let findings = repo.lint_findings(1);
    assert!(
        !findings_at(&findings, cargo_sample::TESTS, Some(line)).is_empty(),
        "{findings:#?}"
    );

    // The adapter runs the test that the marker stands on: only that test's process starts.
    let package = with_target(&format!(
        "{}{}",
        marked_test(
            "payout-waits-for-review",
            "holds_a_payout_above_the_limit",
            "record(\"first\", \"ran\");"
        ),
        marked_test(
            "payout-is-sent",
            "sends_a_payout",
            "record(\"second\", \"ran\");"
        )
    ));
    package.report_for(&["payout-waits-for-review"]);
    assert_eq!(package.recorded("first").as_deref(), Some("ran"));
    assert_eq!(package.recorded("second"), None);
}

// behavior-cargo: A plain comment line `// Check: <id>` is no marker and enrolls no test
#[test]
fn a_plain_comment_line_is_no_marker() {
    let package = with_target(
        "// Check: payout-waits-for-review\n#[test]\nfn holds_a_payout_above_the_limit() {}\n",
    );
    let report = package.report_for(&[]);
    assert!(
        report.tests_of_check("payout-waits-for-review").is_empty(),
        "{report:#}"
    );
    assert!(
        !report.has_test("holds_a_payout_above_the_limit"),
        "{report:#}"
    );
}

// behavior-cargo: The adapter parses the files and knows the item each marker stands on
#[test]
fn the_adapter_knows_the_item_each_marker_stands_on() {
    // Rust keeps a doc comment on the item it documents, however far the attributes, other
    // comments and blank lines push it from the function's own line.
    let package = with_target(
        r#"
/// Check: payout-waits-for-review
/// More words of the same documentation.

// A comment that is no documentation.
#[test]
#[allow(clippy::eq_op)]
fn holds_a_payout_above_the_limit() {}

#[test]
/// Check: payout-is-sent
fn sends_a_payout() {}

#[test]
fn stands_between_them() {}
"#,
    );
    let report = package.report_for(&[]);
    assert_eq!(
        report.tests_of_check("payout-waits-for-review").len(),
        1,
        "{report:#}"
    );
    assert!(
        report.tests_of_check("payout-waits-for-review")[0]
            .contains("holds_a_payout_above_the_limit"),
        "{report:#}"
    );
    assert!(
        report.tests_of_check("payout-is-sent")[0].contains("sends_a_payout"),
        "{report:#}"
    );
    assert!(!report.has_test("stands_between_them"), "{report:#}");
}

/// What a test process of the real runner is given: `<binary> --exact <path>`.
fn recorded_arguments(package: &Package, file: &str) -> Vec<String> {
    package
        .recorded(file)
        .unwrap_or_else(|| panic!("the test {file} did not run"))
        .lines()
        .map(str::to_string)
        .collect()
}

const ARGUMENTS: &str = "crate::record(NAME, &std::env::args().collect::<Vec<_>>().join(\"\\n\"));";

fn recording_arguments(check: &str, function: &str) -> String {
    marked_test(
        check,
        function,
        &ARGUMENTS.replace("NAME", &format!("\"{function}\"")),
    )
}

// behavior-cargo: It works out each test's path from the test target and the `mod` declarations
#[test]
fn it_works_out_each_tests_path_from_the_test_target_and_the_mod_declarations() {
    // The target `payouts` lives in a folder, so a module it declares may sit in a file of its own.
    let package = Package::new("payouts");
    package.write(
        "tests/payouts/main.rs",
        &format!(
            "{RECORD}\nmod outer {{\n    mod inner {{\n        {}\n    }}\n}}\nmod limits;\n",
            recording_arguments("payout-is-sent", "sends_a_payout").replace('\n', "\n        ")
        ),
    );
    package.write(
        "tests/payouts/limits.rs",
        "/// Check: payout-waits-for-review\nmod review {\n    #[test]\n    fn holds() { crate::record(\"limits\", &std::env::args().collect::<Vec<_>>().join(\"\\n\")); }\n}\n",
    );
    let report = package.report_for(&[]);
    assert!(report.test("sends_a_payout").is_object());
    assert_eq!(
        recorded_arguments(&package, "sends_a_payout")[1..],
        ["--exact", "outer::inner::sends_a_payout"]
    );
    // A module declared in its own file is a module of the target as well.
    assert!(report.has_test("holds"), "{report:#}");
    assert_eq!(
        recorded_arguments(&package, "limits")[1..],
        ["--exact", "limits::review::holds"]
    );
}

// behavior-cargo: A test function in the file `tests/payouts.rs` has the path of its name in the test target `payouts`
#[test]
fn a_test_in_tests_payouts_has_the_path_of_its_name_in_the_target_payouts() {
    let package = with_target(&recording_arguments(
        "payout-waits-for-review",
        "holds_a_payout_above_the_limit",
    ));
    package.report_for(&[]);
    let arguments = recorded_arguments(&package, "holds_a_payout_above_the_limit");
    assert_eq!(
        arguments[1..],
        ["--exact", "holds_a_payout_above_the_limit"]
    );
    let binary = Path::new(&arguments[0])
        .file_name()
        .unwrap()
        .to_string_lossy()
        .to_string();
    assert!(
        binary.starts_with("payouts-"),
        "the binary of the test target `payouts` is {binary}"
    );
}

// behavior-cargo: The path of a test is the test target and the `mod` declarations it sits under, and the adapter runs that path
#[test]
fn the_adapter_runs_the_path_of_a_test_under_its_mod_declarations() {
    // A test of the library target sits under the modules of `src/`, in the binary of the library.
    let package = Package::new("payouts");
    package.write(
        "src/lib.rs",
        &format!(
            "{RECORD}\nmod util;\n/// Check: payout-waits-for-review\n#[cfg(test)]\nmod tests {{\n    {}\n}}\n",
            "#[test]\n    fn holds() { super::record(\"holds\", &std::env::args().collect::<Vec<_>>().join(\"\\n\")); }"
        ),
    );
    package.write(
        "src/util.rs",
        "/// Check: payout-is-sent\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn sends() { crate::record(\"sends\", &std::env::args().collect::<Vec<_>>().join(\"\\n\")); }\n}\n",
    );
    let report = package.report_for(&[]);
    assert!(
        report.has_test("holds") && report.has_test("sends"),
        "{report:#}"
    );
    assert_eq!(
        recorded_arguments(&package, "holds")[1..],
        ["--exact", "tests::holds"]
    );
    assert_eq!(
        recorded_arguments(&package, "sends")[1..],
        ["--exact", "util::tests::sends"]
    );
    let binary = Path::new(&recorded_arguments(&package, "holds")[0])
        .file_name()
        .unwrap()
        .to_string_lossy()
        .to_string();
    assert!(
        binary.starts_with("payouts-"),
        "the library's test binary is {binary}"
    );
}

// behavior-cargo: A suite is one package
#[test]
fn a_suite_is_one_package() {
    // A package of its own sits in a folder below this one. It is no part of this suite.
    let package = with_target(&marked_test(
        "payout-waits-for-review",
        "holds_a_payout_above_the_limit",
        "",
    ));
    package.write("inner/Cargo.toml", &manifest("inner", ""));
    package.write("inner/src/lib.rs", "");
    package.write(
        "inner/tests/inner.rs",
        &marked_test("inner-is-sent", "sends_from_inner", ""),
    );
    let report = package.report_for(&[]);
    assert!(
        report.has_test("holds_a_payout_above_the_limit"),
        "{report:#}"
    );
    assert!(!report.has_test("sends_from_inner"), "{report:#}");
}

// behavior-cargo: It covers the package's library target
#[test]
fn it_covers_the_librarys_tests() {
    let package = Package::new("payouts");
    package.write("src/lib.rs", "/// Check: payout-waits-for-review\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn holds_in_the_library() {}\n}\n");
    let report = package.report_for(&[]);
    assert_eq!(
        report.outcome("holds_in_the_library"),
        "passed",
        "{report:#}"
    );
}

// behavior-cargo: It covers the package's binary targets
#[test]
fn it_covers_the_binarys_tests() {
    let package = Package::empty("payouts");
    package.write("Cargo.toml", &manifest("payouts", ""));
    package.write(
        "src/main.rs",
        "fn main() {}\n\n/// Check: payout-waits-for-review\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn holds_in_the_binary() {}\n}\n",
    );
    let report = package.report_for(&[]);
    assert_eq!(
        report.outcome("holds_in_the_binary"),
        "passed",
        "{report:#}"
    );
}

// behavior-cargo: It covers the package's `tests/` targets
#[test]
fn it_covers_every_target_in_tests() {
    let package = Package::new("payouts");
    package.write(
        "tests/review.rs",
        &marked_test("payout-waits-for-review", "holds_in_review", ""),
    );
    package.write(
        "tests/sending.rs",
        &marked_test("payout-is-sent", "sends_in_sending", ""),
    );
    let report = package.report_for(&[]);
    assert_eq!(report.outcome("holds_in_review"), "passed", "{report:#}");
    assert_eq!(report.outcome("sends_in_sending"), "passed", "{report:#}");
}

// behavior-cargo: It covers no doc test
#[test]
fn it_covers_no_doc_test() {
    let package = Package::new("payouts");
    package.write(
        "src/lib.rs",
        "/// Check: payout-is-sent\n///\n/// ```\n/// std::fs::create_dir_all(std::path::Path::new(&std::env::var(\"CARGO_MANIFEST_DIR\").unwrap()).join(\"records\")).unwrap();\n/// std::fs::write(std::path::Path::new(&std::env::var(\"CARGO_MANIFEST_DIR\").unwrap()).join(\"records/doc-test\"), \"ran\").unwrap();\n/// ```\npub fn sends() {}\n",
    );
    package.write(
        "tests/payouts.rs",
        &marked_test(
            "payout-waits-for-review",
            "holds_a_payout_above_the_limit",
            "",
        ),
    );
    let report = package.report_for(&[]);
    assert_eq!(report.tests().len(), 1, "a doc test is listed: {report:#}");
    assert_eq!(package.recorded("doc-test"), None, "a doc test ran");
}

// behavior-cargo: In a workspace each member package with tests is a suite of its own
#[test]
fn in_a_workspace_each_member_with_tests_is_a_suite_of_its_own() {
    let package = Package::workspace(&[("crates/review", "review"), ("crates/sending", "sending")]);
    package.write(
        "crates/review/tests/review.rs",
        &marked_test("payout-waits-for-review", "holds_in_review", ""),
    );
    package.write(
        "crates/sending/tests/sending.rs",
        &marked_test("payout-is-sent", "sends_in_sending", ""),
    );
    let review = package.report(&package.request_in("crates/review", &[]));
    assert!(
        review.has_test("holds_in_review") && !review.has_test("sends_in_sending"),
        "{review:#}"
    );
    let sending = package.report(&package.request_in("crates/sending", &[]));
    assert!(
        sending.has_test("sends_in_sending") && !sending.has_test("holds_in_review"),
        "{sending:#}"
    );
}

// behavior-cargo: The adapter builds a member's suite with `-p <package>`
#[test]
fn the_adapter_builds_a_members_suite_with_p_package() {
    let package = Package::workspace(&[("crates/review", "review"), ("crates/sending", "sending")]);
    package.write(
        "crates/review/tests/review.rs",
        &marked_test("payout-waits-for-review", "holds_in_review", ""),
    );
    let (report, calls) = launch_recording(&package, &package.request_in("crates/review", &[]));
    assert!(report.has_test("holds_in_review"), "{report:#}");
    let builds: Vec<&String> = calls
        .iter()
        .filter(|call| call.contains("--no-run"))
        .collect();
    assert_eq!(builds.len(), 1, "{calls:#?}");
    let arguments = words(builds[0]);
    let at = arguments
        .iter()
        .position(|word| *word == "-p")
        .unwrap_or_else(|| panic!("the build has no -p: {calls:#?}"));
    assert_eq!(arguments[at + 1], "review", "{calls:#?}");
}

// behavior-cargo: `discover` lists the member packages that have tests
#[test]
fn discover_lists_the_member_packages_that_have_tests() {
    let package = Package::workspace(&[
        ("crates/review", "review"),
        ("crates/sending", "sending"),
        ("crates/plain", "plain"),
    ]);
    package.write(
        "crates/review/tests/review.rs",
        &marked_test("payout-waits-for-review", "holds_in_review", ""),
    );
    package.write(
        "crates/sending/src/lib.rs",
        "#[cfg(test)]\nmod tests {\n    #[test]\n    fn sends() {}\n}\n",
    );
    let request = json!({ "format": "adapter-request-1", "verb": "discover", "folder": "." });
    let report = package.report(&request);
    assert_eq!(report["format"], "adapter-report-1", "{report:#}");
    assert_eq!(report["adapter"]["name"], ADAPTER, "{report:#}");
    let paths: BTreeSet<String> = report["projects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|project| project["path"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        paths,
        set_of(&["crates/review", "crates/sending"]),
        "{report:#}"
    );
}

// behavior-cargo: Each test process runs from its package's folder
#[test]
fn each_test_process_runs_from_its_packages_folder() {
    let package = Package::workspace(&[("crates/review", "review")]);
    package.write(
        "crates/review/tests/review.rs",
        &format!(
            "{RECORD}\n{}",
            marked_test(
                "payout-waits-for-review",
                "holds_in_review",
                "record(\"folder\", &std::env::current_dir().unwrap().display().to_string());"
            )
        ),
    );
    package.report(&package.request_in("crates/review", &[]));
    let written = std::fs::read_to_string(package.path("crates/review/records/folder")).unwrap();
    assert_eq!(
        std::fs::canonicalize(written).unwrap(),
        std::fs::canonicalize(package.path("crates/review")).unwrap()
    );
}

// behavior-cargo: The adapter builds once for the whole launch
#[test]
fn the_adapter_builds_once_for_the_whole_launch() {
    let package = with_target(&format!(
        "{}{}{}",
        marked_test("payout-waits-for-review", "holds_one", ""),
        marked_test("payout-is-sent", "holds_two", ""),
        marked_test("payout-is-paid", "holds_three", "")
    ));
    let (report, calls) = launch_recording(&package, &package.request(&[]));
    assert_eq!(report.tests().len(), 3, "{report:#}");
    assert_eq!(
        calls
            .iter()
            .filter(|call| call.contains("--no-run"))
            .count(),
        1,
        "{calls:#?}"
    );
    assert!(
        calls
            .iter()
            .all(|call| call.contains("--no-run") || !words(call).contains(&"test")),
        "cargo ran a test more than the one build: {calls:#?}"
    );
}

// behavior-cargo: It builds with `cargo test --no-run --message-format=json`
#[test]
fn it_builds_with_cargo_test_no_run_message_format_json() {
    let package = with_target(&marked_test("payout-waits-for-review", "holds_one", ""));
    let (_, calls) = launch_recording(&package, &package.request(&[]));
    let build = calls
        .iter()
        .find(|call| call.contains("--no-run"))
        .unwrap_or_else(|| panic!("{calls:#?}"));
    let arguments = words(build);
    assert_eq!(arguments[0], "test", "{calls:#?}");
    assert!(
        arguments.contains(&"--no-run") && arguments.contains(&"--message-format=json"),
        "{calls:#?}"
    );
}

// behavior-cargo: It takes each test binary and its target from the messages of that build
#[test]
fn it_takes_each_test_binary_from_the_messages_of_the_build() {
    let package = Package::new("payouts");
    package.write("src/lib.rs", &format!("{RECORD}\n#[cfg(test)]\nmod tests {{\n    /// Check: payout-is-sent\n    #[test]\n    fn sends_in_the_library() {{ super::record(\"library\", &std::env::args().next().unwrap()); }}\n}}\n"));
    package.write(
        "tests/payouts.rs",
        &format!(
            "{RECORD}\n{}",
            recording_arguments("payout-waits-for-review", "holds_in_the_target")
        ),
    );
    package.report_for(&[]);
    // The binaries cargo names for the package's tests, from its own messages in the same folder.
    let messages = package.cargo(".", &["test", "--no-run", "--message-format=json"]);
    messages.expect_status(0);
    let named: BTreeSet<String> = messages
        .stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|message| {
            message["reason"] == "compiler-artifact" && message["profile"]["test"] == true
        })
        .filter_map(|message| message["executable"].as_str().map(str::to_string))
        .collect();
    let resolve = |path: String| std::fs::canonicalize(path).unwrap().display().to_string();
    let named: BTreeSet<String> = named.into_iter().map(resolve).collect();
    for file in ["library", "holds_in_the_target"] {
        let argv0 = if file == "library" {
            package.recorded(file).unwrap()
        } else {
            recorded_arguments(&package, file)[0].clone()
        };
        assert!(
            named.contains(&resolve(argv0.clone())),
            "{argv0} is no binary of the build's messages: {named:?}"
        );
    }
}

// behavior-cargo: A build that fails is a report with `"build": "failed"` and no tests
#[test]
fn a_build_that_fails_is_a_report_with_build_failed_and_no_tests() {
    let package = with_target("/// Check: payout-waits-for-review\n#[test]\nfn holds() { undefined_name_for_the_build_error(); }\n");
    let report = package.report_for(&[]);
    assert_eq!(report["build"], "failed", "{report:#}");
    assert!(report.tests().is_empty(), "{report:#}");
    assert_eq!(report["format"], "adapter-report-1");
}

// behavior-cargo: Every Check of a suite whose build failed is owed
#[test]
fn every_check_of_a_suite_whose_build_failed_is_owed() {
    let mut repo = Repo::sample();
    cargo_sample::add_suite(&mut repo);
    repo.append(
        "cargo/tests/payouts.rs",
        "\nfn does_not_compile() { undefined_name_for_the_build_error(); }\n",
    );
    let document = repo.run_json(&[], 1);
    assert_eq!(
        document["suites"]
            .as_array()
            .unwrap()
            .iter()
            .find(|suite| suite["name"] == "payout-limits")
            .unwrap()["launch"],
        "build failed",
        "{document:#}"
    );
    for check in cargo_sample::CHECKS {
        assert_eq!(state_of(&document, check), "owed", "{check}: {document:#}");
    }
}

// behavior-cargo: A marked test with `#[ignore]` is not run
#[test]
fn a_marked_ignored_test_is_not_run() {
    let package = with_target(&format!(
        "/// Check: payout-of-a-test-account-skips-review\n#[test]\n#[ignore = \"test accounts are not built yet\"]\nfn releases_a_payout_of_a_test_account() {{ record(\"ignored\", \"ran\"); }}\n{}",
        marked_test("payout-waits-for-review", "holds", "")
    ));
    package.report_for(&[
        "payout-of-a-test-account-skips-review",
        "payout-waits-for-review",
    ]);
    assert_eq!(package.recorded("ignored"), None, "an ignored test ran");
}

const IGNORED_TEST: &str = "/// Check: payout-of-a-test-account-skips-review\n#[test]\n#[ignore]\nfn releases_a_payout_of_a_test_account() {}\n";

// behavior-cargo: It is reported as `skipped`, the runner's own verdict
#[test]
fn an_ignored_test_is_reported_skipped() {
    let report = with_target(IGNORED_TEST).report_for(&["payout-of-a-test-account-skips-review"]);
    assert_eq!(
        report.outcome("releases_a_payout_of_a_test_account"),
        "skipped",
        "{report:#}"
    );
}

// behavior-cargo: The Check of an ignored test stays owed
#[test]
fn the_check_of_an_ignored_test_stays_owed() {
    let mut repo = Repo::sample();
    cargo_sample::add_suite(&mut repo);
    let document = repo.run_json(&[], 1);
    assert_eq!(
        state_of(&document, cargo_sample::IGNORED),
        "owed",
        "{document:#}"
    );
    assert_eq!(
        state_of(&document, cargo_sample::PASSES),
        "passed",
        "{document:#}"
    );
}

// behavior-cargo: The adapter has no refusal of its own
#[test]
fn the_adapter_has_no_refusal_of_its_own() {
    // A request with a condition and components, a build that fails and a package with no test:
    // each is a report, never a status other than 0.
    let package = with_target(&marked_test("payout-waits-for-review", "holds", ""));
    let mut request = package.request(&[]);
    request["condition"] = json!({ "payouts.instant": "true" });
    request["components"] = json!([{ "name": "api", "report": "/internal/azimuth" }]);
    package.report(&request);
    package.write("tests/payouts.rs", "this is not rust\n");
    assert_eq!(package.report_for(&[])["build"], "failed");
    let empty = Package::new("empty");
    let report = empty.report_for(&[]);
    assert!(report.tests().is_empty(), "{report:#}");
}

// behavior-cargo: A build that fails is a report with the build's error
#[test]
fn a_build_that_fails_is_a_report_with_the_builds_error() {
    let package = with_target("/// Check: payout-waits-for-review\n#[test]\nfn holds() { undefined_name_for_the_build_error(); }\n");
    let output = package.start(&package.request(&[]));
    output.expect_status(0);
    assert_eq!(output.json()["build"], "failed");
    assert!(
        output.text().contains("undefined_name_for_the_build_error"),
        "the build's error is nowhere in the answer:\n{}",
        output.text()
    );
}

const LISTING_HARNESS: &str = r#"
fn append(file: &str, line: &str) {
    use std::io::Write;
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("records");
    std::fs::create_dir_all(&folder).unwrap();
    let mut out = std::fs::OpenOptions::new().create(true).append(true).open(folder.join(file)).unwrap();
    out.write_all(format!("{line}\n").as_bytes()).unwrap();
}

fn summary(passed: u32, failed: u32) {
    println!("\ntest result: {}. {passed} passed; {failed} failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s", if failed == 0 { "ok" } else { "FAILED" });
}

/// A runner of its own, as `harness = false` allows. What it prints and how it ends is set by the
/// name of the test it is asked to run, so a test of Azimuth can show each case of the pass rule.
fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    append("custom-arguments", &arguments.join(" "));
    if arguments.iter().any(|argument| argument == "--list") {
        for name in ["passes", "passes_nothing", "passes_twice", "exits_one", "fails_normally"] {
            println!("{name}: test");
        }
        return;
    }
    let name = &arguments[arguments.iter().position(|argument| argument == "--exact").unwrap() + 1];
    println!("noise on standard output from {name}");
    eprintln!("noise on standard error from {name}");
    match name.as_str() {
        "passes" => summary(1, 0),
        "passes_nothing" => summary(0, 0),
        "passes_twice" => summary(2, 0),
        "exits_one" => {
            summary(1, 0);
            std::process::exit(1);
        }
        "fails_normally" => {
            summary(0, 1);
            std::process::exit(101);
        }
        _ => std::process::exit(3),
    }
}
"#;

const PASS_RULE_CHECKS: [(&str, &str); 5] = [
    ("rule-passes", "passes"),
    ("rule-passes-nothing", "passes_nothing"),
    ("rule-passes-twice", "passes_twice"),
    ("rule-exits-one", "exits_one"),
    ("rule-fails-normally", "fails_normally"),
];

/// A package whose one test target brings its own runner, with a marked test for each case.
fn own_runner() -> Package {
    let package = Package::empty("custom");
    package.write(
        "Cargo.toml",
        &manifest("custom", "[[test]]\nname = \"custom\"\nharness = false\n"),
    );
    package.write("src/lib.rs", "");
    let marked: String = PASS_RULE_CHECKS
        .iter()
        .map(|(check, name)| marked_test(check, name, ""))
        .collect();
    package.write("tests/custom.rs", &format!("{marked}\n{LISTING_HARNESS}"));
    package
}

fn invocations(package: &Package) -> Vec<Vec<String>> {
    package
        .recorded("custom-arguments")
        .unwrap_or_default()
        .lines()
        .map(|line| line.split_whitespace().map(str::to_string).collect())
        .collect()
}

// behavior-cargo: The adapter lists each binary with `--list --format terse`
#[test]
fn the_adapter_lists_each_binary_with_list_format_terse() {
    let package = own_runner();
    package.report_for(&[]);
    assert!(
        invocations(&package)
            .iter()
            .any(|arguments| arguments == &strs(&["--list", "--format", "terse"])),
        "{:#?}",
        invocations(&package)
    );
}

// behavior-cargo: The report lists every marked test of the suite, also the ones not asked for
#[test]
fn the_report_lists_every_marked_test_also_the_ones_not_asked_for() {
    let package = with_target(&format!(
        "{}{}{}",
        marked_test("payout-waits-for-review", "holds_one", ""),
        marked_test("payout-is-sent", "holds_two", ""),
        marked_test("payout-is-paid", "holds_three", "")
    ));
    let report = package.report_for(&["payout-is-sent"]);
    assert_eq!(report.tests().len(), 3, "{report:#}");
}

// behavior-cargo: A test that a module marker enrolls is listed as a test of its own
#[test]
fn a_test_that_a_module_marker_enrolls_is_listed_as_a_test_of_its_own() {
    let report = with_target(MODULES).report_for(&[]);
    assert_eq!(report.tests().len(), 3, "{report:#}");
    for test in report.tests() {
        assert_eq!(
            test["checks"],
            json!(["payout-amounts-round-down"]),
            "{report:#}"
        );
    }
}

// behavior-cargo: Each test in the report has an outcome of `passed`, `failed`, `skipped` or `not_run`, and a duration
#[test]
fn each_test_has_an_outcome_and_a_duration() {
    let package = with_target(&format!(
        "{}{}{}{}",
        marked_test("payout-waits-for-review", "passes_here", ""),
        marked_test("payout-is-sent", "fails_here", "panic!(\"on purpose\");"),
        "/// Check: payout-is-paid\n#[test]\n#[ignore]\nfn is_ignored_here() {}\n",
        marked_test("payout-is-held", "is_not_asked_here", "")
    ));
    let report = package.report_for(&[
        "payout-waits-for-review",
        "payout-is-sent",
        "payout-is-paid",
    ]);
    assert_eq!(report.outcome("passes_here"), "passed");
    assert_eq!(report.outcome("fails_here"), "failed");
    assert_eq!(report.outcome("is_ignored_here"), "skipped");
    assert_eq!(report.outcome("is_not_asked_here"), "not_run");
    for test in report.tests() {
        assert!(
            test["duration_ms"].is_u64(),
            "a test has no duration: {test:#}"
        );
    }
}

// behavior-cargo: A marker whose path no binary lists enrolls no test
#[test]
fn a_marker_whose_path_no_binary_lists_enrolls_no_test() {
    let package = with_target(&format!(
        "{}/// Check: payout-is-sent\n#[cfg(any())]\n#[test]\nfn is_compiled_out() {{}}\n\n/// Check: payout-is-paid\n#[cfg(any())]\nmod is_gone {{\n    #[test]\n    fn is_compiled_out_too() {{}}\n}}\n",
        marked_test("payout-waits-for-review", "holds", "")
    ));
    let report = package.report_for(&[]);
    assert_eq!(report.tests().len(), 1, "{report:#}");
    assert!(
        report.tests_of_check("payout-is-sent").is_empty()
            && report.tests_of_check("payout-is-paid").is_empty(),
        "{report:#}"
    );
}

// behavior-cargo: The adapter reports what happened and judges neither a Check nor a condition
#[test]
fn the_adapter_judges_neither_a_check_nor_a_condition() {
    let package = with_target(&format!(
        "{}{}",
        marked_test("payout-waits-for-review", "passes_here", ""),
        marked_test("payout-is-sent", "fails_here", "panic!(\"on purpose\");")
    ));
    let mut request = package.request(&[]);
    request["condition"] = json!({ "payouts.instant": "true" });
    let report = package.report(&request);
    let top: BTreeSet<String> = report.as_object().unwrap().keys().cloned().collect();
    assert!(
        top.is_subset(&set_of(&[
            "format",
            "adapter",
            "build",
            "tests",
            "components"
        ])),
        "the report says more than what happened: {top:?}"
    );
    for test in report.tests() {
        let keys: BTreeSet<String> = test.as_object().unwrap().keys().cloned().collect();
        assert!(
            keys.is_subset(&set_of(&["name", "checks", "outcome", "duration_ms"])),
            "a test says more than what happened: {keys:?}"
        );
    }
}

// behavior-cargo: `run` builds a suite, lists its tests and runs the ones asked for
#[test]
fn run_builds_lists_and_runs_the_ones_asked_for() {
    let package = with_target(&format!(
        "{}{}",
        marked_test(
            "payout-waits-for-review",
            "chosen_one",
            "record(\"asked\", \"ran\");"
        ),
        marked_test(
            "payout-is-sent",
            "left_alone",
            "record(\"not-asked\", \"ran\");"
        )
    ));
    let (report, calls) =
        launch_recording(&package, &package.request(&["payout-waits-for-review"]));
    assert_eq!(
        calls
            .iter()
            .filter(|call| call.contains("--no-run"))
            .count(),
        1,
        "{calls:#?}"
    );
    assert_eq!(report.outcome("chosen_one"), "passed");
    assert_eq!(package.recorded("asked").as_deref(), Some("ran"));
}

// behavior-cargo: A marked test not asked for is listed and not run
#[test]
fn a_marked_test_not_asked_for_is_listed_and_not_run() {
    let package = with_target(&format!(
        "{}{}",
        marked_test("payout-waits-for-review", "chosen_one", ""),
        marked_test(
            "payout-is-sent",
            "left_alone",
            "record(\"not-asked\", \"ran\");"
        )
    ));
    let report = package.report_for(&["payout-waits-for-review"]);
    assert_eq!(report.outcome("left_alone"), "not_run", "{report:#}");
    assert_eq!(
        package.recorded("not-asked"),
        None,
        "a test that was not asked for ran"
    );
}

// behavior-cargo: Each marked test runs as the process `<binary> --exact <path>`
#[test]
fn each_marked_test_runs_as_binary_exact_path() {
    let package = with_target(&format!(
        "{}mod nested {{\n    {}}}\n",
        recording_arguments("payout-waits-for-review", "first_test"),
        recording_arguments("payout-is-sent", "second_test").replace('\n', "\n    ")
    ));
    package.report_for(&[]);
    assert_eq!(
        recorded_arguments(&package, "first_test")[1..],
        ["--exact", "first_test"]
    );
    assert_eq!(
        recorded_arguments(&package, "second_test")[1..],
        ["--exact", "nested::second_test"]
    );
}

// behavior-cargo: The test passed when its process exits 0 and its summary says that exactly one test passed
#[test]
fn the_test_passed_when_its_process_exits_0_and_exactly_one_test_passed() {
    let package = own_runner();
    let report = package.report_for(&[]);
    assert_eq!(report.outcome_exact("passes"), "passed", "{report:#}");
    let real = with_target(&marked_test(
        "payout-waits-for-review",
        "passes_in_libtest",
        "",
    ));
    assert_eq!(real.report_for(&[]).outcome("passes_in_libtest"), "passed");
}

// behavior-cargo: A process that exits 0 with a summary of no test passed is a failure
#[test]
fn a_process_that_exits_0_with_no_test_passed_is_a_failure() {
    let report = own_runner().report_for(&[]);
    assert_eq!(
        report.outcome_exact("passes_nothing"),
        "failed",
        "{report:#}"
    );
    assert_eq!(
        report.outcome_exact("passes_twice"),
        "failed",
        "a summary of two passed tests is not exactly one: {report:#}"
    );
}

// behavior-cargo: A process that exits with a status other than 0 is a failure
#[test]
fn a_process_that_exits_with_a_status_other_than_0_is_a_failure() {
    let report = own_runner().report_for(&[]);
    assert_eq!(
        report.outcome_exact("exits_one"),
        "failed",
        "a summary of one passed test with status 1: {report:#}"
    );
    assert_eq!(
        report.outcome_exact("fails_normally"),
        "failed",
        "{report:#}"
    );
}

// behavior-cargo: The output of a failed test goes to standard error
#[test]
fn the_output_of_a_failed_test_goes_to_standard_error() {
    let package = with_target(&marked_test(
        "payout-waits-for-review",
        "fails_loudly",
        "println!(\"words-on-standard-output\"); panic!(\"words-of-the-panic\");",
    ));
    let output = package.start(&package.request(&[]));
    output.expect_status(0);
    let report = output.json();
    assert_eq!(report["tests"][0]["outcome"], "failed", "{report:#}");
    assert!(
        output.stderr.contains("words-of-the-panic"),
        "the panic is not on standard error:\n{}",
        output.stderr
    );
    assert!(!output.stdout.contains("words-of-the-panic"));
}

// behavior-cargo: A test that fails is run once, and its first attempt is what the report says
#[test]
fn a_test_that_fails_is_run_once() {
    let package = with_target(&marked_test(
        "payout-waits-for-review",
        "fails_the_first_time",
        "let seen = std::fs::read_to_string(std::path::Path::new(env!(\"CARGO_MANIFEST_DIR\")).join(\"records/attempts\")).unwrap_or_default(); record(\"attempts\", &format!(\"{seen}x\")); panic!(\"on purpose\");",
    ));
    let report = package.report_for(&[]);
    assert_eq!(
        package.recorded("attempts").as_deref(),
        Some("x"),
        "the test ran more than once"
    );
    assert_eq!(
        report.outcome("fails_the_first_time"),
        "failed",
        "{report:#}"
    );
}

// behavior-cargo: The report is one document on standard output, and the output of the processes goes to standard error
#[test]
fn the_report_is_one_document_and_the_processes_write_to_standard_error() {
    let package = own_runner();
    let output = package.start(&package.request(&[]));
    output.expect_status(0);
    assert_eq!(output.json()["format"], "adapter-report-1");
    assert!(
        output
            .stderr
            .contains("noise on standard error from passes"),
        "{}",
        output.stderr
    );
    assert!(
        !output.stdout.contains("noise on standard"),
        "a process wrote to the report's stream:\n{}",
        output.stdout
    );
}

// behavior-cargo: The adapter ends with status 0 when it wrote a report, also when tests failed
#[test]
fn the_adapter_ends_with_status_0_also_when_tests_failed() {
    let package = with_target(&marked_test(
        "payout-waits-for-review",
        "fails_here",
        "panic!(\"on purpose\");",
    ));
    let output = package.start(&package.request(&[]));
    output.expect_status(0);
    assert_eq!(output.json()["tests"][0]["outcome"], "failed");
}

// behavior-cargo: Status other than 0 means the launch crashed
#[test]
fn a_status_other_than_0_means_the_launch_crashed() {
    // A file in the folder for reads that is no read ends the adapter with a status other than 0,
    // and the core reads that as a crashed launch with no result for any Check.
    let mut repo = Repo::sample();
    cargo_sample::add_suite(&mut repo);
    repo.append(
        cargo_sample::TESTS,
        "\n/// Check: payout-reads-its-component\n#[test]\nfn leaves_a_stray_file() {\n    if let Ok(folder) = std::env::var(\"AZIMUTH_READS\") {\n        std::fs::write(std::path::Path::new(&folder).join(\"stray.txt\"), \"not a read\").unwrap();\n    }\n}\n",
    );
    let document = repo.run_json(&[], 1);
    let suite = document["suites"]
        .as_array()
        .unwrap()
        .iter()
        .find(|suite| suite["name"] == "payout-limits")
        .unwrap()
        .clone();
    assert_eq!(suite["launch"], "crashed", "{document:#}");
    for check in cargo_sample::CHECKS {
        assert_eq!(state_of(&document, check), "owed", "{document:#}");
        assert_eq!(reason_of(&document, check), "no result", "{document:#}");
    }
}

// behavior-cargo: The adapter reports its version, which is stored with each result
#[test]
fn the_adapter_reports_its_version_and_the_result_stores_it() {
    let package = with_target(&marked_test("payout-waits-for-review", "holds", ""));
    let report = package.report_for(&[]);
    assert_eq!(
        report["adapter"],
        json!({ "name": ADAPTER, "version": cli_version() }),
        "{report:#}"
    );

    let mut repo = Repo::sample();
    cargo_sample::add_suite(&mut repo);
    repo.run_json(&[], 1);
    let results = repo.results_of(cargo_sample::PASSES);
    assert!(!results.is_empty(), "the passed Check has no result");
    for (_, record) in results {
        assert_eq!(
            record["body"]["method"]["adapter"]["version"],
            json!(cli_version()),
            "{record:#}"
        );
    }
}

const CONDITION: &str = r#"{"payouts.instant":"true","payouts.region":"north"}"#;

fn recording_the_environment(check: &str, function: &str, variable: &str, file: &str) -> String {
    marked_test(check, function, &format!("record(\"{file}\", &std::env::var(\"{variable}\").unwrap_or_else(|_| \"unset\".to_string()));"))
}

fn conditioned(package: &Package, condition: Value) -> Value {
    let mut request = package.request(&[]);
    request["condition"] = condition;
    request
}

fn parsed(text: Option<String>) -> Value {
    let text = text.expect("the test did not record the variable");
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("not JSON ({error}): {text}"))
}

// behavior-cargo: Every test process gets the launch's `AZIMUTH_CONTEXT`
#[test]
fn every_test_process_gets_the_launchs_azimuth_context() {
    let package = with_target(&format!(
        "{}{}",
        recording_the_environment(
            "payout-waits-for-review",
            "first_test",
            "AZIMUTH_CONTEXT",
            "first"
        ),
        recording_the_environment("payout-is-sent", "second_test", "AZIMUTH_CONTEXT", "second")
    ));
    package.report(&conditioned(
        &package,
        serde_json::from_str(CONDITION).unwrap(),
    ));
    for file in ["first", "second"] {
        assert_eq!(
            parsed(package.recorded(file)),
            serde_json::from_str::<Value>(CONDITION).unwrap(),
            "{file}"
        );
    }
}

// behavior-cargo: Every test process gets the launch's `AZIMUTH_READS`
#[test]
fn every_test_process_gets_the_launchs_azimuth_reads() {
    let package = with_target(&format!(
        "{}{}",
        recording_the_environment(
            "payout-waits-for-review",
            "first_test",
            "AZIMUTH_READS",
            "first"
        ),
        recording_the_environment("payout-is-sent", "second_test", "AZIMUTH_READS", "second")
    ));
    package.report_for(&[]);
    for file in ["first", "second"] {
        let folder = package.recorded(file).unwrap();
        assert!(Path::new(&folder).is_absolute(), "{file}: {folder}");
    }
}

// behavior-cargo: A launch with no condition gives its processes `{}`, replacing any inherited variable
#[test]
fn a_launch_with_no_condition_gives_its_processes_an_empty_object() {
    let package = with_target(&recording_the_environment(
        "payout-waits-for-review",
        "first_test",
        "AZIMUTH_CONTEXT",
        "context",
    ));
    package.report_with(
        &package.request(&[]),
        &[("AZIMUTH_CONTEXT", r#"{"inherited":"value"}"#)],
    );
    assert_eq!(parsed(package.recorded("context")), json!({}));
}

// behavior-cargo: The adapter sets no key that the condition does not state
#[test]
fn the_adapter_sets_no_key_that_the_condition_does_not_state() {
    let package = with_target(&recording_the_environment(
        "payout-waits-for-review",
        "first_test",
        "AZIMUTH_CONTEXT",
        "context",
    ));
    package.report(&conditioned(&package, json!({ "payouts.instant": "true" })));
    assert_eq!(
        parsed(package.recorded("context")),
        json!({ "payouts.instant": "true" })
    );
}

const FOLDER_LOOK: &str = r#"
fn look_at_the_folder(file: &str) {
    let folder = std::path::PathBuf::from(std::env::var("AZIMUTH_READS").unwrap());
    let mut listing: Vec<String> = std::fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().to_string()).collect();
    listing.sort();
    record(file, &format!("{}\n{}\n{}", folder.display(), listing.join(","), std::fs::read_to_string(folder.join("components.json")).unwrap_or_default()));
}
"#;

fn looking_at_the_folder(function: &str, check: &str, file: &str) -> String {
    marked_test(check, function, &format!("look_at_the_folder(\"{file}\");"))
}

fn folder_package() -> Package {
    with_target(&format!(
        "{FOLDER_LOOK}{}",
        looking_at_the_folder("looks", "payout-waits-for-review", "look")
    ))
}

fn looked(package: &Package, file: &str) -> (String, String, String) {
    let text = package
        .recorded(file)
        .unwrap_or_else(|| panic!("{file}: the test did not look"));
    let mut parts = text.splitn(3, '\n');
    (
        parts.next().unwrap().to_string(),
        parts.next().unwrap().to_string(),
        parts.next().unwrap_or_default().to_string(),
    )
}

const BOTH: [(&str, &str); 2] = [
    ("api", "/internal/azimuth"),
    ("website", "/azimuth/context"),
];

fn with_components(package: &Package, components: &[(&str, &str)]) -> Value {
    let mut request = package.request(&[]);
    request["components"] = json!(components
        .iter()
        .map(|(name, report)| json!({ "name": name, "report": report }))
        .collect::<Vec<_>>());
    request
}

// behavior-cargo: The adapter creates the folder and `components.json` as the xUnit adapter does
#[test]
fn the_adapter_creates_the_folder_and_components_json() {
    let package = folder_package();
    package.report(&with_components(&package, &BOTH));
    let (folder, listing, components) = looked(&package, "look");
    assert!(Path::new(&folder).is_absolute(), "{folder}");
    assert!(
        listing.split(',').any(|file| file == "components.json"),
        "{listing}"
    );
    serde_json::from_str::<Value>(&components)
        .unwrap_or_else(|error| panic!("components.json is not JSON ({error}): {components}"));
}

/// Whether some object or list in the JSON holds both strings among its direct members, or one of
/// them as a key whose value is the other. The design does not give the layout of `components.json`.
fn pairs_up(node: &Value, first: &str, second: &str) -> bool {
    let direct = |members: Vec<&Value>| {
        let strings: Vec<&str> = members
            .iter()
            .filter_map(|member| member.as_str())
            .collect();
        strings.contains(&first) && strings.contains(&second)
    };
    match node {
        Value::Object(map) => {
            direct(map.values().collect())
                || map.get(first).and_then(Value::as_str) == Some(second)
                || map.values().any(|child| pairs_up(child, first, second))
        }
        Value::Array(items) => {
            direct(items.iter().collect())
                || items.iter().any(|child| pairs_up(child, first, second))
        }
        _ => false,
    }
}

// behavior-cargo: `components.json` lists the request's components with their names and report paths
#[test]
fn components_json_lists_the_requests_components_with_names_and_report_paths() {
    let package = folder_package();
    package.report(&with_components(&package, &BOTH));
    let listed: Value = serde_json::from_str(&looked(&package, "look").2).unwrap();
    for (name, place) in BOTH {
        assert!(
            pairs_up(&listed, name, place),
            "{name} with {place} is not listed: {listed:#}"
        );
    }
}

// behavior-cargo: The folder is empty when the launch starts
#[test]
fn the_folder_is_empty_when_the_launch_starts() {
    let package = with_target(&format!(
        "{FOLDER_LOOK}{READS}{}{}",
        "/// Check: payout-waits-for-review\n#[test]\nfn writes_a_read() { write_read(\"api-built.json\", \"api\", \"built\", \"one\"); }\n",
        "/// Check: payout-is-sent\n#[test]\nfn looks_second() { look_at_the_folder(\"look\"); }\n"
    ));
    // An earlier launch leaves its reads behind in its folder; the next launch's folder is new.
    package.report(&package.request(&["payout-waits-for-review"]));
    package.report(&package.request(&["payout-is-sent"]));
    assert_eq!(looked(&package, "look").1, "components.json");
}

// behavior-cargo: One folder serves the whole launch, and every test process names the same one
#[test]
fn one_folder_serves_the_whole_launch() {
    let package = with_target(&format!(
        "{}{}{}",
        recording_the_environment(
            "payout-waits-for-review",
            "first_test",
            "AZIMUTH_READS",
            "first"
        ),
        recording_the_environment("payout-is-sent", "second_test", "AZIMUTH_READS", "second"),
        recording_the_environment("payout-is-paid", "third_test", "AZIMUTH_READS", "third")
    ));
    package.report_for(&[]);
    let folders: BTreeSet<String> = ["first", "second", "third"]
        .iter()
        .map(|file| package.recorded(file).unwrap())
        .collect();
    assert_eq!(folders.len(), 1, "{folders:?}");
}

// behavior-cargo: The adapter collects the reads after the last process ends
#[test]
fn the_adapter_collects_the_reads_after_the_last_process_ends() {
    // With one process at a time, the last test to run writes the last read; a report that lacks it was made too early.
    let package = with_target(&format!(
        "{READS}{}{}",
        "/// Check: payout-waits-for-review\n#[test]\nfn a_writes() { write_read(\"api-built.json\", \"api\", \"built\", \"first\"); }\n",
        "/// Check: payout-is-sent\n#[test]\nfn z_writes() { write_read(\"api-disposing.json\", \"api\", \"disposing\", \"last\"); }\n"
    ));
    let report = package.report_with(
        &with_components(&package, &BOTH),
        &[("RUST_TEST_THREADS", "1")],
    );
    let notes: BTreeSet<String> = report
        .reads_of("api")
        .iter()
        .map(|read| read["report"]["note"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(notes, set_of(&["first", "last"]), "{report:#}");
}

// behavior-cargo: Every read it finds goes into the report's `components`
#[test]
fn every_read_it_finds_goes_into_the_reports_components() {
    let package = with_target(&format!(
        "{READS}{}",
        "/// Check: payout-waits-for-review\n#[test]\nfn writes_reads() {\n    write_read(\"api-built.json\", \"api\", \"built\", \"one\");\n    write_read(\"api-disposing.json\", \"api\", \"disposing\", \"two\");\n    write_read(\"website-start.json\", \"website\", \"start\", \"three\");\n}\n"
    ));
    let report = package.report(&with_components(&package, &BOTH));
    assert_eq!(report.all_reads().len(), 3, "{report:#}");
}

// behavior-cargo: The reads of several test processes are all collected
#[test]
fn the_reads_of_several_test_processes_are_all_collected() {
    let package = with_target(&format!(
        "{READS}{}{}{}",
        "/// Check: payout-waits-for-review\n#[test]\nfn first_host() {\n    write_read(\"api-built-1.json\", \"api\", \"built\", \"built 1\");\n    write_read(\"api-disposing-1.json\", \"api\", \"disposing\", \"disposing 1\");\n}\n",
        "/// Check: payout-is-sent\n#[test]\nfn second_host() {\n    write_read(\"api-built-2.json\", \"api\", \"built\", \"built 2\");\n    write_read(\"api-disposing-2.json\", \"api\", \"disposing\", \"disposing 2\");\n}\n",
        "/// Check: payout-is-paid\n#[test]\nfn third_host() {\n    write_read(\"website-built.json\", \"website\", \"built\", \"built 3\");\n    write_read(\"website-disposing.json\", \"website\", \"disposing\", \"disposing 3\");\n}\n"
    ));
    let report = package.report(&with_components(&package, &BOTH));
    assert_eq!(report.reads_of("api").len(), 4, "{report:#}");
    assert_eq!(report.reads_of("website").len(), 2, "{report:#}");
}

const WRITES_BOTH_KINDS: &str = "/// Check: payout-waits-for-review
#[test]
fn writes_both_kinds() {
    write_read(\"api-built.json\", \"api\", \"built\", \"note\");
    std::fs::write(
        reads_folder().join(\"api-disposing.json\"),
        r#\"{\"name\":\"api\",\"phase\":\"disposing\",\"error\":\"the host was disposed before it could be read\"}\"#,
    )
    .unwrap();
}
";

// behavior-cargo: A read is a file with `name`, `phase` and either `report` or `error`, and the adapter passes it on as written
#[test]
fn a_read_is_passed_on_as_written() {
    let package = with_target(&format!("{READS}{WRITES_BOTH_KINDS}"));
    let report = package.report(&with_components(&package, &BOTH));
    let reads = report.reads_of("api");
    let built = reads.iter().find(|read| read["phase"] == "built").unwrap();
    assert_eq!(
        built["report"],
        json!({ "format": 1, "component": "api", "applying": "possible", "note": "note" }),
        "{report:#}"
    );
    assert!(built.get("error").is_none());
    let disposing = reads
        .iter()
        .find(|read| read["phase"] == "disposing")
        .unwrap();
    assert_eq!(
        disposing["error"], "the host was disposed before it could be read",
        "{report:#}"
    );
    assert!(disposing.get("report").is_none());
}

// behavior-cargo: A read of a host inside a test process has the phase `built` or `disposing`
#[test]
fn a_read_of_a_host_inside_a_test_process_has_the_phase_built_or_disposing() {
    let package = with_target(&format!("{READS}{WRITES_BOTH_KINDS}"));
    let report = package.report(&with_components(&package, &BOTH));
    let mut phases: Vec<String> = report
        .reads_of("api")
        .iter()
        .map(|read| read["phase"].as_str().unwrap().to_string())
        .collect();
    phases.sort();
    assert_eq!(phases, strs(&["built", "disposing"]), "{report:#}");
}

fn stray_file(content: &str) -> Package {
    with_target(&marked_test(
        "payout-waits-for-review",
        "writes_a_stray_file",
        &format!("std::fs::write(std::path::Path::new(&std::env::var(\"AZIMUTH_READS\").unwrap()).join(\"stray-file.json\"), r#\"{content}\"#).unwrap();"),
    ))
}

// behavior-cargo: A file in the folder that is not a read makes the launch `crashed`, and the adapter names the file
#[test]
fn a_file_in_the_folder_that_is_not_a_read_makes_the_launch_crashed() {
    for (case, content) in [
        ("not JSON", "this is not json"),
        ("no name", r#"{"phase":"built","report":{}}"#),
        ("no phase", r#"{"name":"api","report":{}}"#),
    ] {
        let package = stray_file(content);
        let output = package.start(&with_components(&package, &BOTH));
        assert_ne!(
            output.status, 0,
            "{case}: the launch did not crash:\n{}\n{}",
            output.stdout, output.stderr
        );
        assert!(
            output.text().contains("stray-file.json"),
            "{case}: the adapter does not name the file:\n{}",
            output.text()
        );
    }
    // The same package with a real read gives a report, so the crash is the file's doing.
    let good = with_target(&format!("{READS}{WRITES_BOTH_KINDS}"));
    good.report(&with_components(&good, &BOTH));
}

// behavior-cargo: The report lists each component collected under the name that the request gave
#[test]
fn the_report_lists_each_component_under_the_name_the_request_gave() {
    let package = with_target(&format!("{READS}{WRITES_BOTH_KINDS}"));
    let report = package.report(&with_components(&package, &BOTH));
    let entry = report["components"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["name"] == "api")
        .unwrap_or_else(|| panic!("{report:#}"));
    assert_eq!(entry["reads"].as_array().unwrap().len(), 2, "{report:#}");
}

// behavior-cargo: A variable that a test sets for its own plumbing is no key of the product
#[test]
fn a_variable_that_a_test_sets_for_its_own_plumbing_is_no_key_of_the_product() {
    // The test sets the address of a stand-in for itself. The launch has no condition and no
    // component for it: the context stays `{}` for the next test, and the launch gives a report.
    let package = with_target(&format!(
        "{}{}",
        marked_test(
            "payout-waits-for-review",
            "sets_its_own_address",
            "std::env::set_var(\"PAYOUTS_STAND_IN_ADDRESS\", \"127.0.0.1:9\");"
        ),
        recording_the_environment(
            "payout-is-sent",
            "sees_the_context",
            "AZIMUTH_CONTEXT",
            "context"
        )
    ));
    let report = package.report_for(&[]);
    assert_eq!(
        report.outcome("sets_its_own_address"),
        "passed",
        "{report:#}"
    );
    assert_eq!(parsed(package.recorded("context")), json!({}));
}

fn assert_no_look(listener_requests: usize) {
    assert_eq!(
        listener_requests, 0,
        "the adapter looked at an address before the start"
    );
}

// behavior-cargo: The adapter looks at no address before the start
#[test]
fn the_adapter_looks_at_no_address_before_the_start() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let package = with_target(&marked_test("payout-waits-for-review", "holds", ""));
    let report = package.report_with(
        &with_components(&package, &BOTH),
        &[
            ("PAYOUTS_API_ADDRESS", &address),
            ("PORT", address.split(':').nth(1).unwrap()),
        ],
    );
    assert_eq!(report.outcome("holds"), "passed", "{report:#}");
    assert!(
        !format!("{report:#}").contains("something else answers there"),
        "{report:#}"
    );
    assert_no_look(listener.accept().map(|_| 1).unwrap_or(0));
}

// behavior-cargo: A cargo suite has no address known before the start, so the adapter makes no look
#[test]
fn a_cargo_suite_has_no_address_known_before_the_start() {
    // Two components with ports on the machine that answer: nothing in a Cargo package names
    // them, so the tests run and no component is reported as answered by something else.
    let first = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let second = std::net::TcpListener::bind("[::1]:0").ok();
    first.set_nonblocking(true).unwrap();
    let package = with_target(&marked_test("payout-waits-for-review", "holds", ""));
    let report = package.report(&with_components(&package, &BOTH));
    assert_eq!(report.outcome("holds"), "passed", "{report:#}");
    assert!(report.all_reads().is_empty());
    assert_no_look(first.accept().map(|_| 1).unwrap_or(0));
    drop(second);
}

// behavior-cargo: A fixture test that must fail is reported `failed`
#[test]
fn a_fixture_test_that_must_fail_is_reported_failed() {
    let package = Package::from_kit("failing");
    let report = package.report_for(&[]);
    assert_eq!(report.outcome("fails_by_design"), "failed", "{report:#}");
    assert_eq!(report.outcome("passes_by_design"), "passed", "{report:#}");
    assert_eq!(report["build"], "ok");
}

// behavior-cargo: A fixture marker that must be listed is listed
#[test]
fn a_fixture_marker_that_must_be_listed_is_listed() {
    let package = Package::from_kit("listed");
    let report = package.report_for(&["kit-marker-must-be-listed"]);
    assert_eq!(
        report.tests_of_check("kit-marker-must-be-listed").len(),
        1,
        "{report:#}"
    );
    assert_eq!(
        report
            .tests_of_check("kit-module-marker-must-be-listed")
            .len(),
        2,
        "{report:#}"
    );
    assert!(
        !report.has_test("is_not_marked_and_not_listed"),
        "{report:#}"
    );
    // The marked tests that were not asked for are listed and not run.
    assert_eq!(
        report.outcome("first_of_the_group"),
        "not_run",
        "{report:#}"
    );
}

// behavior-cargo: A fixture that cannot be built gives `"build": "failed"` and no tests
#[test]
fn a_fixture_that_cannot_be_built_gives_build_failed_and_no_tests() {
    let report = Package::from_kit("broken").report_for(&[]);
    assert_eq!(report["build"], "failed", "{report:#}");
    assert!(report.tests().is_empty(), "{report:#}");
}

// behavior-cargo: A fixture with a test passed under a condition gives the reads of its components in the report
#[test]
fn a_fixture_with_a_test_passed_under_a_condition_gives_the_reads_of_its_components() {
    let package = Package::from_kit("reads");
    let mut request = with_components(&package, &BOTH);
    request["condition"] = json!({ "payouts.instant": "true" });
    let report = package.report(&request);
    assert_eq!(
        report.outcome("writes_what_a_component_reports"),
        "passed",
        "{report:#}"
    );
    let reads = report.reads_of("api");
    let mut phases: Vec<String> = reads
        .iter()
        .map(|read| read["phase"].as_str().unwrap().to_string())
        .collect();
    phases.sort();
    assert_eq!(phases, strs(&["built", "disposing"]), "{report:#}");
    let seen: Value =
        serde_json::from_str(reads[0]["report"]["context"].as_str().unwrap()).unwrap();
    assert_eq!(seen, json!({ "payouts.instant": "true" }), "{report:#}");
}

const OVERLAPS: &str = r#"
#[allow(dead_code)]
fn stamp(event: &str) {
    use std::io::Write;
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("records");
    std::fs::create_dir_all(&folder).unwrap();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let mut out = std::fs::OpenOptions::new().create(true).append(true).open(folder.join("stamps")).unwrap();
    out.write_all(format!("{now} {event}\n").as_bytes()).unwrap();
}

#[allow(dead_code)]
fn takes_a_moment() {
    stamp("start");
    std::thread::sleep(std::time::Duration::from_millis(1500));
    stamp("end");
}
"#;

/// A package of six marked tests that each take a moment and stamp their start and their end.
fn overlapping_package() -> Package {
    let tests: String = (1..=6)
        .map(|n| {
            marked_test(
                &format!("payout-check-{n}"),
                &format!("takes_a_moment_{n}"),
                "takes_a_moment();",
            )
        })
        .collect();
    with_target(&format!("{OVERLAPS}{tests}"))
}

/// The most test processes that were running at one moment, from the stamps they wrote.
fn most_at_once(package: &Package) -> usize {
    let text = package.recorded("stamps").unwrap_or_default();
    let mut events: Vec<(u128, i32)> = text
        .lines()
        .map(|line| {
            let (time, event) = line.split_once(' ').unwrap();
            (time.parse().unwrap(), if event == "start" { 1 } else { -1 })
        })
        .collect();
    assert_eq!(events.len(), 12, "not every test stamped: {text}");
    // An end that shares a moment with a start comes first.
    events.sort();
    let (mut running, mut most) = (0, 0);
    for (_, change) in events {
        running += change;
        most = most.max(running);
    }
    most as usize
}

// behavior-cargo: Several test processes run at once, at most as many as `RUST_TEST_THREADS` names, or else as many as the machine has CPUs
#[test]
fn several_test_processes_run_at_once_at_most_as_many_as_the_threads() {
    let one = overlapping_package();
    one.report_with(&one.request(&[]), &[("RUST_TEST_THREADS", "1")]);
    assert_eq!(
        most_at_once(&one),
        1,
        "RUST_TEST_THREADS=1 allows one process at a time"
    );

    let two = overlapping_package();
    two.report_with(&two.request(&[]), &[("RUST_TEST_THREADS", "2")]);
    assert_eq!(
        most_at_once(&two),
        2,
        "RUST_TEST_THREADS=2 allows two at once, and six tests fill both"
    );

    // With no variable the count is the machine's CPUs.
    let cpus = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let free = overlapping_package();
    free.report(&free.request(&[]));
    let most = most_at_once(&free);
    assert!(most <= cpus, "{most} processes ran at once on {cpus} CPUs");
    assert_eq!(
        most,
        cpus.min(6),
        "fewer processes ran at once than the machine has CPUs"
    );
}
