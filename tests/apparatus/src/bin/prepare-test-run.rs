//! The setup script of a `cargo nextest` run of these tests (see `.config/nextest.toml`): it builds
//! once what every test process would otherwise ask cargo for, and names the folder it built into.

use std::io::Write;
use std::path::Path;
use std::process::Command;

fn main() {
    let exe = std::env::current_exe().expect("this program knows its path");
    let dir = exe.parent().expect("this program sits in target/<profile>");
    azimuth_tests::build_binaries(dir);
    build_cargo_adapter(dir);
    let env = std::env::var_os("NEXTEST_ENV").expect("nextest runs this program and sets NEXTEST_ENV");
    let mut file = std::fs::OpenOptions::new().append(true).open(env).expect("nextest made the file");
    writeln!(file, "{}={}", azimuth_tests::PREPARED_BINARIES, dir.display()).expect("the file takes a line");
}

/// The tests of the adapter for `cargo test` ask cargo for it themselves, with these arguments.
/// Built here, that request finds it fresh, so no test spends its time limit on the build.
fn build_cargo_adapter(dir: &Path) {
    let profile_folder = dir.file_name().and_then(|name| name.to_str()).expect("a profile folder");
    let profile = if profile_folder == "debug" { "dev" } else { profile_folder };
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let status = Command::new(cargo)
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .args(["build", "--quiet", "--profile", profile, "--package", "azimuth-cargo", "--bin", "azimuth-cargo"])
        .env("CARGO_TARGET_DIR", dir.parent().expect("the profile folder sits in the target folder"))
        .status()
        .expect("cargo starts");
    assert!(status.success(), "cargo could not build azimuth-cargo ({status})");
}
