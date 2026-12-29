//! The rows of step R5 of docs/increments/graph-builder-rust.md about how the CLI finds
//! `azimuth-graph-rust` and which copy it accepts. A stand-in builder is a shell script that
//! answers `--version` and prints an empty document. The CLI under test is a copy in the folder
//! of its own version, as the install script puts it, so that no builder of this test build lies
//! beside it.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use azimuth_tests::serde_json::json;
use azimuth_tests::*;

const BUILDER: &str = "azimuth-graph-rust";
const INSTALL_LINE: &str = "curl -fsSL https://azimuth.sh/install | sh";

fn desk() -> Repo {
    let profile = format!("[builder]\ncommand = \"{BUILDER}\"\n\n{GRAPH_KINDS}");
    Repo::desk_with_profile(&profile, &[])
}

/// A copy of the CLI in the folder of its own version. Returns the folder.
fn install_cli(repo: &Repo) -> PathBuf {
    let folder = repo.beside("machine/.azimuth/versions").join(cli_version());
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::copy(binaries_dir().join("azimuth"), folder.join("azimuth")).unwrap();
    folder
}

/// A stand-in builder of `version` in `folder`. A start that reads the code creates `started`.
fn stand_in(repo: &Repo, folder: &Path, version: &str, started: &Path) {
    let document = repo.beside("graph.json");
    repo.write_graph("graph.json", &graph_document(json!({})));
    std::fs::create_dir_all(folder).unwrap();
    let path = folder.join(BUILDER);
    std::fs::write(
        &path,
        format!(
            "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo {version}; exit 0; fi\necho started >> '{}'\ncat '{}'\n",
            started.display(),
            document.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// `structure units` of the installed CLI, with `first` before a `PATH` that holds no builder.
fn units(repo: &Repo, cli: &Path, first: Option<&Path>) -> Output {
    let mut path = repo.path_without(BUILDER);
    if let Some(folder) = first {
        path = format!("{}:{path}", folder.display());
    }
    repo.azimuth_from(
        &cli.join("azimuth"),
        &["structure", "units"],
        &[("PATH", &path)],
    )
}

fn expect_refusal(output: &Output) {
    output.expect_status(2);
    let text = output.text();
    assert!(
        text.contains(OTHER_CLI),
        "the version of the builder is not named:\n{text}"
    );
    assert!(text.contains(INSTALL_LINE), "no install line:\n{text}");
}

// behavior-graph-builder-rust: The core finds the builder first in its own version's folder, before a copy on the `PATH`
#[test]
fn the_builder_of_the_versions_folder_comes_before_one_on_the_path() {
    let repo = desk();
    let cli = install_cli(&repo);
    let (beside, on_path) = (repo.beside("beside.log"), repo.beside("on-path.log"));
    stand_in(&repo, &cli, &cli_version(), &beside);
    let other = repo.beside("tools");
    stand_in(&repo, &other, &cli_version(), &on_path);
    units(&repo, &cli, Some(&other)).expect_status(0);
    assert!(
        beside.is_file(),
        "the builder beside the CLI was not started"
    );
    assert!(!on_path.exists(), "the builder on the PATH was started");
}

// behavior-graph-builder-rust: For a missing `azimuth-graph-rust` the message of a `structure` command holds the CLI's install line
#[test]
fn a_missing_rust_builder_comes_with_the_clis_install_line() {
    let repo = desk();
    let cli = install_cli(&repo);
    let output = units(&repo, &cli, None);
    output.expect_status(2);
    let text = output.text();
    assert!(
        text.contains(BUILDER),
        "the missing program is not named:\n{text}"
    );
    assert!(text.contains(INSTALL_LINE), "no install line:\n{text}");
}

// behavior-graph-builder-rust: The CLI refuses a builder whose `--version` differs from its own and prints the install line
#[test]
fn a_builder_of_another_version_in_the_versions_folder_is_refused() {
    let repo = desk();
    let cli = install_cli(&repo);
    let started = repo.beside("started.log");
    stand_in(&repo, &cli, OTHER_CLI, &started);
    expect_refusal(&units(&repo, &cli, None));
    assert!(
        !started.exists(),
        "the builder of another version read the code"
    );
}

// behavior-graph-builder-rust: The CLI refuses a builder whose `--version` differs from its own and prints the install line
#[test]
fn a_builder_of_another_version_on_the_path_is_refused() {
    let repo = desk();
    let cli = install_cli(&repo);
    let (other, started) = (repo.beside("tools"), repo.beside("started.log"));
    stand_in(&repo, &other, OTHER_CLI, &started);
    expect_refusal(&units(&repo, &cli, Some(&other)));
    assert!(
        !started.exists(),
        "the builder of another version read the code"
    );
}
