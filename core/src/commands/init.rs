//! `azimuth init` writes only what it cannot get wrong. It starts a project: `azimuth/repository.toml`
//! with one area for all of the repository, the project file with this repository, that area and
//! the suites an installed adapter reports, and `.azimuth/` with its own ignore file. With
//! `--model <folder>` it joins the project of a model checkout instead and prints what a person adds
//! to the project file there. It never changes a file that exists, needs no account and no
//! network, and writes no model and no process.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{json, Value};

use crate::git::Git;
use crate::launch::{self, Started};
use crate::output::{self, status};
use crate::checkouts::CHECKOUTS_FILE;
use crate::project::PROJECT_FILE;
use crate::repository::{self, REPOSITORY_FILE};
use crate::source::Disk;
use crate::runners::{Runner, RUNNERS};
use crate::store::{self, WORKTREE_FOLDER};
use crate::tree::Tree;

const CI_LINE: &str = "azimuth run --lane commit";

struct DiscoveredSuite {
    name: String,
    path: String,
    runner: &'static Runner,
}

pub fn run(model: Option<String>) -> i32 {
    let git = match Git::open_here() {
        Ok(git) => git,
        Err(message) => return output::could_not(&message),
    };
    let root = git.root();
    if root.join(REPOSITORY_FILE).exists() {
        let way = if model.is_some() { "join a project" } else { "start a project" };
        return output::could_not(&format!(
            "{REPOSITORY_FILE} exists, so init does not {way} here. Init never changes a file that exists"
        ));
    }
    let outcome = match &model {
        Some(folder) => join(&git, folder),
        None if root.join(PROJECT_FILE).exists() => write_repository_file_beside_project_file(&git),
        None => start(&git),
    };
    if outcome != status::FINE {
        return outcome;
    }
    match store::ensure_worktree_folder(&root.join(WORKTREE_FOLDER)) {
        Ok(true) => println!("wrote {WORKTREE_FOLDER}/.gitignore, so the folder ignores itself."),
        Ok(false) => {}
        Err(message) => return output::could_not(&message),
    }
    println!("For CI, one job runs: {CI_LINE}");
    status::FINE
}

/// The suites an installed adapter reports for this repository, with a line for each stack whose
/// adapter is not installed.
fn discover_suites(git: &Git) -> Result<Vec<DiscoveredSuite>, i32> {
    let root = git.root();
    let tree = match Tree::current(git) {
        Ok(tree) => tree,
        Err(message) => return Err(output::could_not(&message)),
    };
    let mut suites = Vec::new();
    for runner in &RUNNERS {
        let applications: BTreeMap<String, bool> = tree
            .files
            .keys()
            .filter(|path| path.rsplit('/').next() == Some("package.json"))
            .filter(|path| !path.split('/').any(|part| part == "node_modules"))
            .filter_map(|path| {
                let text = std::fs::read_to_string(root.join(path)).ok()?;
                let declares_adapter = runner.lists_adapter(path, &text);
                (declares_adapter || runner.recognizes(root, path, &text))
                    .then(|| (path.rsplit_once('/').map_or(".", |(folder, _)| folder).to_string(), declares_adapter))
            })
            .collect();
        let mut folders = BTreeSet::from([".".to_string()]);
        folders.extend(applications.iter().filter(|(_, declares_adapter)| **declares_adapter).map(|(folder, _)| folder.clone()));
        let mut found = BTreeSet::new();
        let mut missing = BTreeMap::new();
        let mut root_failure = None;
        for folder in folders {
            match discover(root, &folder, runner) {
                Ok(paths) => {
                    for path in paths {
                        let Some(path) = discovered_folder(root, &folder, &path) else {
                            continue;
                        };
                        match git.ignores(&path) {
                            Ok(true) => continue,
                            Ok(false) => {}
                            Err(message) => return Err(output::could_not(&message)),
                        }
                        if !found.insert(path.clone()) {
                            continue;
                        }
                        let name = suite_name(&path, &suites);
                        suites.push(DiscoveredSuite { name, path, runner });
                    }
                }
                Err(Started::Preparation(message)) => return Err(output::could_not(&message)),
                Err(Started::No(why) | Started::Crashed(why)) => {
                    if folder == "." {
                        root_failure = Some(why.clone());
                    }
                    if applications.get(&folder) == Some(&true) || (folder == "." && applications.is_empty() && stack_exists(root, &tree, runner)) {
                        missing.insert(folder, why);
                    }
                }
            }
        }
        if let Some(why) = root_failure {
            for (folder, declares_adapter) in &applications {
                if !declares_adapter {
                    missing.insert(folder.clone(), why.clone());
                }
            }
        }
        for (folder, why) in missing {
            // The line stands alone, so it can be copied whole without a full stop.
            let omitted = if found.is_empty() {
                "The suites of this stack are not in the project file; add them by hand."
            } else {
                "The suites of this application are not in the project file; add them by hand."
            };
            println!(
                "{} at {folder}: the adapter `{}` is not installed here ({why}). Install it with this line:\n  {}\n{omitted}",
                runner.stack,
                runner.adapter,
                runner.install_line()
            );
        }
    }
    Ok(suites)
}

fn write_file(root: &Path, relative: &str, text: String) -> Result<(), i32> {
    let path = root.join(relative);
    std::fs::create_dir_all(path.parent().expect("a file of init has a folder"))
        .and_then(|_| std::fs::write(&path, text))
        .map_err(|error| output::could_not(&format!("write {relative}: {error}")))
}

fn start(git: &Git) -> i32 {
    let Some(target) = target_branch(git) else {
        return output::could_not(
            "the head is detached, so there is no branch to name as the target. Check out a branch and run `azimuth init` again",
        );
    };
    let suites = match discover_suites(git) {
        Ok(suites) => suites,
        Err(status) => return status,
    };
    let name = repository_name(git);
    let root = git.root();
    if let Err(status) = write_file(root, REPOSITORY_FILE, repository_file(&name, &name, &[(name.clone(), vec![".".to_string()])])) {
        return status;
    }
    if let Err(status) = write_file(root, PROJECT_FILE, project_file(&name, &target, &suites)) {
        return status;
    }
    println!(
        "wrote {REPOSITORY_FILE} and {PROJECT_FILE}: the repository `{name}` with the target `{target}`, the area `{name}` for all of it, and {} suites.",
        suites.len()
    );
    for suite in &suites {
        println!("  suite `{}` at {}, run by `{}`", suite.name, suite.path, suite.runner.adapter);
    }
    status::FINE
}

/// The repository holds a project file from before `repository.toml` existed. The project file stays
/// as it is, and the mounts it holds move into the new file for a person to review.
fn write_repository_file_beside_project_file(git: &Git) -> i32 {
    let root = git.root();
    let name = repository_name(git);
    let text = std::fs::read_to_string(root.join(PROJECT_FILE)).unwrap_or_default();
    let areas = mounts_in_project_file(&text, &name);
    if let Err(status) = write_file(root, REPOSITORY_FILE, repository_file(&name, &name, &areas)) {
        return status;
    }
    println!(
        "wrote {REPOSITORY_FILE}: the repository `{name}` is its own model repository, with {} areas copied from the mounts of {PROJECT_FILE}. The project file is as it was.",
        areas.len()
    );
    status::FINE
}

/// The mounts that a project file holds for the areas of one repository. With the single table
/// `[repository]` every area belongs to the repository.
fn mounts_in_project_file(text: &str, repository: &str) -> Vec<(String, Vec<String>)> {
    let Ok(table) = text.parse::<toml::Table>() else {
        return Vec::new();
    };
    let single_table = matches!(table.get("repository"), Some(toml::Value::Table(_)));
    table
        .get("area")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|area| {
            let area = area.as_table()?;
            let own = single_table || area.get("repository").and_then(toml::Value::as_str) == Some(repository);
            let mounts: Vec<String> = area.get("mounts")?.as_array()?.iter().filter_map(|mount| mount.as_str().map(str::to_string)).collect();
            let name = area.get("name")?.as_str()?.to_string();
            own.then_some((name, mounts))
        })
        .collect()
}

/// Joins the project whose model is checked out in a folder. It writes only into this repository
/// and prints what a person adds to the project file of the model.
fn join(git: &Git, folder: &str) -> i32 {
    let root = git.root();
    let folder_path = Path::new(folder);
    let absolute = if folder_path.is_absolute() {
        folder_path.to_path_buf()
    } else {
        match std::env::current_dir() {
            Ok(here) => here.join(folder_path),
            Err(error) => return output::could_not(&format!("read the current folder: {error}")),
        }
    };
    let model_git = match Git::open_at(&absolute) {
        Ok(model_git) => model_git,
        Err(message) => return output::could_not(&format!("{folder} is not a checkout of the model repository: {message}")),
    };
    let model_file = match repository::read(&Disk { root: model_git.root() }, &format!("{folder}/{REPOSITORY_FILE}")) {
        Ok(Some(file)) => file,
        Ok(None) => {
            return output::could_not(&format!("{folder} holds no {REPOSITORY_FILE}, so it is not a checkout of a model repository"));
        }
        Err(errors) => {
            for error in &errors {
                eprintln!("azimuth: {}", error.message);
            }
            return status::COULD_NOT;
        }
    };
    if !model_file.is_model() {
        return output::could_not(&format!(
            "{folder} holds the repository `{}`, whose model repository is `{}`, so it is not the checkout of its own model repository. Name the checkout of `{}`",
            model_file.name, model_file.model_repository, model_file.model_repository
        ));
    }
    let Some(target) = target_branch(git) else {
        return output::could_not(
            "the head is detached, so there is no branch to name as the target. Check out a branch and run `azimuth init --model` again",
        );
    };
    let suites = match discover_suites(git) {
        Ok(suites) => suites,
        Err(status) => return status,
    };
    let name = repository_name(git);
    // A relative folder is kept relative to the worktree's root, which is where the file counts it from.
    let written = if folder_path.is_absolute() { folder.to_string() } else { relative_to(root, &absolute) };
    if let Err(status) = write_file(root, REPOSITORY_FILE, repository_file(&model_file.model_repository, &name, &[(name.clone(), vec![".".to_string()])])) {
        return status;
    }
    if let Err(status) = write_file(root, CHECKOUTS_FILE, format!("{} = {}\n", quoted_key(&model_file.model_repository), quoted(&written))) {
        return status;
    }
    println!(
        "wrote {REPOSITORY_FILE} and {CHECKOUTS_FILE}: the repository `{name}` joins the project of `{}`, whose checkout is {written}.",
        model_file.model_repository
    );
    println!("Add this to the project file of the model, {PROJECT_FILE} in `{}`:", model_file.model_repository);
    println!("{}", joining_tables(&name, &target, &suites));
    status::FINE
}

/// The path from the worktree's root to a folder, with `..` where the folder lies outside it.
fn relative_to(root: &Path, folder: &Path) -> String {
    let normalized = |path: &Path| {
        let mut parts: Vec<std::ffi::OsString> = Vec::new();
        for component in path.components() {
            match component {
                std::path::Component::ParentDir => {
                    parts.pop();
                }
                std::path::Component::CurDir => {}
                other => parts.push(other.as_os_str().to_os_string()),
            }
        }
        parts
    };
    let (from, to) = (normalized(root), normalized(folder));
    let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<String> = vec!["..".to_string(); from.len() - shared];
    parts.extend(to[shared..].iter().map(|part| part.to_string_lossy().to_string()));
    if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    }
}

/// The remote's default branch as the clone already knows it, or the current branch with no
/// remote. Nothing is fetched.
fn target_branch(git: &Git) -> Option<String> {
    let mut remotes = git.remotes();
    remotes.sort_by_key(|remote| remote != "origin");
    remotes.iter().find_map(|remote| git.remote_default_branch(remote)).or_else(|| git.current_branch())
}

fn repository_name(git: &Git) -> String {
    let mut remotes = git.remotes();
    remotes.sort_by_key(|remote| remote != "origin");
    remotes
        .iter()
        .find_map(|remote| git.remote_address(remote))
        .map(|address| {
            let address = address.trim_end_matches('/');
            let path =
                address.split_once(':').filter(|(host, _)| host.contains('@') && !host.contains('/')).map_or(address, |(_, path)| path);
            let name = path.rsplit('/').next().unwrap_or("");
            name.strip_suffix(".git").unwrap_or(name).to_string()
        })
        .unwrap_or_else(|| git.root().file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default())
}

fn stack_exists(root: &Path, tree: &Tree, runner: &Runner) -> bool {
    tree.files.keys().any(|path| {
        !path.split('/').any(|part| part == "node_modules")
            && runner.project_file_endings.iter().any(|ending| path.ends_with(ending))
            && std::fs::read_to_string(root.join(path)).is_ok_and(|text| runner.recognizes(root, path, &text))
    })
}

/// The test projects the adapter reports. For `discover` the adapter starts at the root of the
/// repository, because no suite exists yet.
fn discover(root: &Path, folder: &str, runner: &Runner) -> Result<Vec<String>, Started> {
    let request = json!({ "format": launch::REQUEST_FORMAT, "verb": "discover", "folder": folder });
    let stdout = launch::start_adapter(&root.join(folder), runner.adapter, &request)?;
    discovered_paths(&stdout).map_err(Started::Crashed)
}

fn discovered_paths(stdout: &str) -> Result<Vec<String>, String> {
    let report: Value = serde_json::from_str(stdout).map_err(|_| "it wrote no report".to_string())?;
    if report["format"] != launch::REPORT_FORMAT {
        return Err("it wrote a document that is not an adapter-report-1".to_string());
    }
    let projects = report["projects"].as_array().ok_or("its report has no `projects`")?;
    projects
        .iter()
        .map(|project| {
            let path = project["path"].as_str().ok_or("a project in its report has no `path`")?;
            let path = path.trim_end_matches('/');
            Ok(path.strip_prefix("./").unwrap_or(path).to_string())
        })
        .collect()
}

fn discovered_folder(root: &Path, asked: &str, reported: &str) -> Option<String> {
    if reported.is_empty() || Path::new(reported).is_absolute() || reported.split('/').any(|part| part == "..") {
        return None;
    }
    let parts: Vec<_> = reported.split('/').filter(|part| !part.is_empty() && *part != ".").collect();
    let path = if parts.is_empty() { ".".to_string() } else { parts.join("/") };
    if asked != "." && path != asked && !path.starts_with(&format!("{asked}/")) {
        return None;
    }
    if !root.join(&path).is_dir() {
        return None;
    }
    let physical = root.join(&path).canonicalize().ok()?;
    if !physical.starts_with(root.join(asked).canonicalize().ok()?) {
        return None;
    }
    Some(path)
}

fn suite_name(path: &str, suites: &[DiscoveredSuite]) -> String {
    let last = path.rsplit('/').next().unwrap_or(path).to_string();
    for name in [last, path.to_string()] {
        if !suites.iter().any(|suite| suite.name == name) {
            return name;
        }
    }
    (2..).map(|number| format!("{path}-{number}")).find(|name| !suites.iter().any(|suite| &suite.name == name)).unwrap()
}

fn quoted(text: &str) -> String {
    toml::Value::String(text.to_string()).to_string()
}

fn quoted_key(key: &str) -> String {
    if !key.is_empty() && key.chars().all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_') {
        key.to_string()
    } else {
        quoted(key)
    }
}

fn repository_file(model_repository: &str, name: &str, areas: &[(String, Vec<String>)]) -> String {
    let mut text = format!("model_repository = {}\nname = {}\n", quoted(model_repository), quoted(name));
    for (area, mounts) in areas {
        let mounts: Vec<String> = mounts.iter().map(|mount| quoted(mount)).collect();
        text.push_str(&format!("\n[[area]]\nname = {}\nmounts = [{}]\n", quoted(area), mounts.join(", ")));
    }
    text
}

fn suite_tables(area: &str, suites: &[DiscoveredSuite]) -> String {
    let mut text = String::new();
    for suite in suites {
        text.push_str(&format!(
            "\n[[suite]]\nname = {}\narea = {}\npath = {}\nadapter = {}\nmarker = {}\nneeds = []\n",
            quoted(&suite.name),
            quoted(area),
            quoted(&suite.path),
            quoted(suite.runner.adapter),
            quoted(suite.runner.marker)
        ));
    }
    text
}

fn project_file(name: &str, target: &str, suites: &[DiscoveredSuite]) -> String {
    let mut text = format!(
        "cli = {}\n\n[[repository]]\nname = {}\ntarget = {}\n\n[[area]]\nname = {}\nrepository = {}\n",
        quoted(crate::VERSION),
        quoted(name),
        quoted(target),
        quoted(name),
        quoted(name)
    );
    text.push_str(&suite_tables(name, suites));
    text
}

/// What a person adds to the project file of the model so that it lists a joining repository: the
/// repository, its one area and its suites.
fn joining_tables(name: &str, target: &str, suites: &[DiscoveredSuite]) -> String {
    format!(
        "\n[[repository]]\nname = {}\ntarget = {}\n\n[[area]]\nname = {}\nrepository = {}\n{}",
        quoted(name),
        quoted(target),
        quoted(name),
        quoted(name),
        suite_tables(name, suites)
    )
}
