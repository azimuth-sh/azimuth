//! One `dotnet pack` for every test process of a run.
//!
//! Under `cargo nextest` each test is a process of its own, and packs of one project share its
//! `obj/` and `bin/`, so two at once break each other. A lock file lets one process pack and the
//! others reuse the finished package.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use crate::{binaries_dir, run_with_time_limit, sha256_hex};

/// Where a pack restores the packages of the project from.
pub enum PackPackages {
    /// The package folder of the machine.
    Machine,
    /// A package folder and a .NET home that start empty.
    Empty,
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn sources_under(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display())) {
        let entry = entry.unwrap();
        let name = entry.file_name();
        if name == "bin" || name == "obj" || name == ".DS_Store" {
            continue;
        }
        if entry.file_type().unwrap().is_dir() {
            sources_under(&entry.path(), files);
        } else {
            files.push(entry.path());
        }
    }
}

/// A digest of what decides the content of the package of `project`, a path from the repository
/// root: the files of its folder, `global.json` and the .NET SDK that packs it.
pub fn pack_source_digest(project: &str) -> String {
    let root = repo_root();
    let folder = root
        .join(project)
        .parent()
        .expect("a project lies in a folder")
        .to_path_buf();
    assert!(
        root.join(project).is_file(),
        "the code is not in {} yet",
        folder.display()
    );
    let mut files = Vec::new();
    sources_under(&folder, &mut files);
    files.push(root.join("global.json"));
    files.sort();
    let mut command = Command::new("dotnet");
    command.arg("--version").current_dir(&root);
    let sdk = run_with_time_limit(command, Duration::from_secs(600), None);
    sdk.expect_status(0);
    let mut inputs = sdk.stdout.clone();
    for file in files {
        let bytes = fs::read(&file).unwrap_or_else(|e| panic!("read {}: {e}", file.display()));
        inputs.push_str(&format!(
            "{}\0{}\n",
            file.strip_prefix(&root).unwrap().display(),
            sha256_hex(&bytes)
        ));
    }
    sha256_hex(inputs.as_bytes())
}

/// The folder that holds the package of `project` at `version`. The first process to ask packs it;
/// the folder appears only when the pack has ended, so no process reads half a package.
pub fn packed_project(project: &str, version: &str, packages: PackPackages) -> PathBuf {
    let root = repo_root();
    let name = Path::new(project)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .expect("a project file name");
    let base = binaries_dir().join("packed").join(name);
    fs::create_dir_all(&base).unwrap();
    // One lock for the project, not for the version: every version builds in the same `obj/`.
    let lock = fs::File::create(base.join("lock")).unwrap();
    lock.lock().unwrap();
    let key = sha256_hex(format!("{}\0{version}", pack_source_digest(project)).as_bytes());
    let work = base.join(&key[..16]);
    let feed = work.join("feed");
    if feed.is_dir() {
        return feed;
    }
    let partial = work.join(format!("feed.partial-{}", std::process::id()));
    fs::create_dir_all(&partial).unwrap();
    let mut command = Command::new("dotnet");
    command
        .args(["pack", project, "--configuration", "Release", "--output"])
        .arg(&partial)
        .arg("-maxcpucount:4")
        .arg(format!("-p:Version={version}"))
        .current_dir(&root);
    if let PackPackages::Empty = packages {
        command
            .env("NUGET_PACKAGES", work.join("nuget-packages"))
            .env("DOTNET_CLI_HOME", work.join("dotnet-home"))
            .env("DOTNET_NOLOGO", "1");
    }
    run_with_time_limit(command, Duration::from_secs(900), None).expect_status(0);
    fs::rename(&partial, &feed).unwrap();
    feed
}
