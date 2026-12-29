//! What cargo and rustc say about the workspace: its packages, their targets and features, the
//! `cfg` values of the machine, and the mounts of the areas.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;
use toml::{Table, Value as Toml};

use crate::profile::{tables, texts};
use crate::Options;

/// The mounts of the areas, from the root.
pub struct Mounts {
    /// The root of the repository, at which every mount starts.
    pub root: PathBuf,
    mounts: Vec<(String, String)>,
    area: String,
}

impl Mounts {
    pub fn read(options: &Options) -> Result<Mounts, String> {
        let path = "azimuth/repository.toml";
        let text = std::fs::read_to_string(options.root.join(path))
            .map_err(|error| format!("the file `{path}` cannot be read: {error}"))?;
        let table: Table = toml::from_str(&text)
            .map_err(|error| format!("the file `{path}` is no TOML: {error}"))?;
        let mut mounts = Vec::new();
        for area in tables(&table, "area") {
            let name = area.get("name").and_then(Toml::as_str).unwrap_or_default();
            for mount in texts(area.get("mounts")) {
                let mount = mount.trim_matches('/');
                let mount = if mount == "." { "" } else { mount };
                mounts.push((name.to_string(), mount.to_string()));
            }
        }
        Ok(Mounts {
            root: options.root.clone(),
            mounts,
            area: options.area.clone(),
        })
    }

    /// Whether the area of the longest mount that holds the file is the one that is read.
    pub fn in_area(&self, file: &str) -> bool {
        self.mounts
            .iter()
            .filter(|(_, mount)| {
                mount.is_empty()
                    || file
                        .strip_prefix(mount.as_str())
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
            })
            .max_by_key(|(_, mount)| mount.len())
            .is_some_and(|(area, _)| *area == self.area)
    }
}

pub struct Target {
    pub crate_name: String,
    pub root_file: PathBuf,
    pub library: bool,
}

pub struct Package {
    pub name: String,
    pub version: String,
    /// The `Cargo.toml`, from the root of the repository.
    pub manifest: String,
    pub targets: Vec<Target>,
    pub features: BTreeSet<String>,
    pub dependencies: BTreeSet<String>,
    pub member: bool,
}

impl Package {
    /// The name under which other code names the library of the package.
    pub fn crate_name(&self) -> String {
        self.targets
            .iter()
            .find(|target| target.library)
            .map_or_else(|| self.name.replace('-', "_"), |lib| lib.crate_name.clone())
    }
}

fn output(command: &mut Command, what: &str) -> Result<String, String> {
    let output = command
        .output()
        .map_err(|error| format!("{what} could not start: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "{what} failed with {}:\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The packages of the repository that the workspace builds: its members and its path dependencies.
pub fn packages(root: &Path, manifest: &Path) -> Result<Vec<Package>, String> {
    let text = output(
        Command::new("cargo")
            .current_dir(root)
            .args(["metadata", "--format-version", "1", "--manifest-path"])
            .arg(manifest),
        "cargo metadata",
    )?;
    let metadata: Value = serde_json::from_str(&text)
        .map_err(|error| format!("cargo metadata printed no JSON: {error}"))?;
    let list = |value: &Value| value.as_array().cloned().unwrap_or_default();
    let string = |value: &Value| value.as_str().unwrap_or_default().to_string();

    let members: BTreeSet<String> = list(&metadata["workspace_members"])
        .iter()
        .map(string)
        .collect();
    let features: BTreeMap<String, BTreeSet<String>> = list(&metadata["resolve"]["nodes"])
        .iter()
        .map(|node| {
            (
                string(&node["id"]),
                list(&node["features"]).iter().map(string).collect(),
            )
        })
        .collect();

    let mut packages = Vec::new();
    for package in list(&metadata["packages"]) {
        if !package["source"].is_null() {
            continue;
        }
        let Some(manifest) = relative(root, Path::new(&string(&package["manifest_path"]))) else {
            continue;
        };
        let id = string(&package["id"]);
        let mut targets: Vec<Target> = list(&package["targets"])
            .iter()
            .map(|target| Target {
                crate_name: string(&target["name"]).replace('-', "_"),
                root_file: PathBuf::from(string(&target["src_path"])),
                library: list(&target["kind"]).iter().any(|kind| {
                    matches!(
                        kind.as_str(),
                        Some("lib" | "rlib" | "dylib" | "staticlib" | "cdylib" | "proc-macro")
                    )
                }),
            })
            .collect();
        targets.sort_by_key(|target| (!target.library, target.root_file.clone()));
        packages.push(Package {
            name: string(&package["name"]),
            version: string(&package["version"]),
            manifest,
            targets,
            features: features.get(&id).cloned().unwrap_or_default(),
            dependencies: list(&package["dependencies"])
                .iter()
                .map(|dependency| string(&dependency["name"]))
                .collect(),
            member: members.contains(&id),
        });
    }
    Ok(packages)
}

pub fn relative(root: &Path, path: &Path) -> Option<String> {
    let relative = path.strip_prefix(root).ok()?;
    Some(
        relative
            .components()
            .map(|part| part.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/"),
    )
}

/// The `cfg` values of the build that the tests run: the machine's target and `test`.
pub struct Cfg {
    values: BTreeSet<String>,
}

impl Cfg {
    pub fn read(root: &Path) -> Result<Cfg, String> {
        let text = output(
            Command::new("rustc")
                .current_dir(root)
                .args(["--print", "cfg"]),
            "rustc --print cfg",
        )?;
        let mut values: BTreeSet<String> = text.lines().map(str::to_string).collect();
        values.insert("test".to_string());
        Ok(Cfg { values })
    }

    pub fn holds(&self, flag: &str) -> bool {
        self.values.contains(flag)
    }
}
