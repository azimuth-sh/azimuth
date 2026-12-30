//! The fingerprint of a Check: named parts, each with its own digest, so a different fingerprint
//! can say which kind of thing changed.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Map, Value};

use crate::digest::{self, FINGERPRINT_SCHEMES};
use crate::git::Entry;
use crate::graph::Graph;
use crate::model::Condition;
use crate::project::Suite;
use crate::tree;

/// Every part a fingerprint can have, in the order its lines are combined. A suite that no graph
/// builder reads has `files` where a suite that one reads has the parts from `tests` to `floor`.
pub const PART_NAMES: [&str; 10] =
    ["claim", FILES, TESTS, OPERATION, HELPERS, GLOBAL, OTHER, FLOOR, "environment", "method"];

pub const FILES: &str = "files";
pub const TESTS: &str = "tests";
pub const OPERATION: &str = "operation";
pub const HELPERS: &str = "helpers";
pub const GLOBAL: &str = "global";
pub const OTHER: &str = "other";
pub const FLOOR: &str = "floor";

/// The parts that hold files when a graph builder reads the suite.
const SPLIT_PARTS: [&str; 5] = [TESTS, OPERATION, HELPERS, GLOBAL, OTHER];

/// Whether the part is a digest of files.
pub fn holds_files(part: &str) -> bool {
    part == FILES || part == FLOOR || SPLIT_PARTS.contains(&part)
}

/// The environment part on a developer's machine. No fact of the machine is measured, so it is
/// one fixed value; a reference environment gets a name of its own at the server rung.
const DEVELOPER_MACHINE: &str = "this machine";

#[derive(Clone, Debug, PartialEq)]
pub struct Parts(BTreeMap<&'static str, String>);

impl Parts {
    pub fn get(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }

    pub fn digests(&self) -> impl Iterator<Item = &str> {
        self.0.values().map(String::as_str)
    }

    pub fn to_json(&self) -> Value {
        Value::Object(self.0.iter().map(|(name, digest)| (name.to_string(), json!(digest))).collect::<Map<_, _>>())
    }

    /// `None` unless the stored parts are those of one of the two layouts.
    pub fn from_json(stored: &Value) -> Option<Parts> {
        let parts = Parts(
            PART_NAMES.iter().filter_map(|&name| Some((name, stored[name].as_str()?.to_string()))).collect(),
        );
        let has = |name: &&str| parts.0.contains_key(*name);
        let complete = ["claim", "environment", "method"].iter().all(has)
            && (has(&FILES) || SPLIT_PARTS.iter().all(has));
        complete.then_some(parts)
    }
}

/// What measured a Check of a suite that a graph builder reads.
#[derive(Clone, Debug)]
pub struct Providers {
    /// Name, version and, where the graph names it, the version of rust-analyzer.
    builders: BTreeSet<(String, String, Option<String>)>,
    /// Each area with a structure profile, with the object ids of the profile and its concern files.
    profiles: BTreeMap<String, Vec<String>>,
}

impl Providers {
    pub fn new<'g>(graphs: impl Iterator<Item = &'g Graph>, profiles: BTreeMap<String, Vec<String>>) -> Providers {
        let builders = graphs
            .map(|graph| {
                let builder = graph.builder();
                let text = |key: &str| builder[key].as_str().map(str::to_string);
                (text("name").unwrap_or_default(), text("version").unwrap_or_default(), text("rust_analyzer"))
            })
            .collect();
        Providers { builders, profiles }
    }

    fn lines(&self) -> String {
        let mut lines = String::new();
        for (name, version, rust_analyzer) in &self.builders {
            lines.push_str(&format!("\nprovider {name} {version}"));
            if let Some(rust_analyzer) = rust_analyzer {
                lines.push_str(&format!(" {rust_analyzer}"));
            }
        }
        for (area, ids) in &self.profiles {
            lines.push_str(&format!("\nprofile {area} {}", ids.join(" ")));
        }
        lines
    }

    /// The `providers` and `profiles` of the `method` of a result.
    pub fn write_to(&self, method: &mut Value) {
        method["providers"] = self
            .builders
            .iter()
            .map(|(name, version, rust_analyzer)| {
                let mut provider = json!({ "name": name, "version": version });
                if let Some(rust_analyzer) = rust_analyzer {
                    provider["rust_analyzer"] = json!(rust_analyzer);
                }
                provider
            })
            .collect();
        method["profiles"] = self
            .profiles
            .iter()
            .map(|(area, ids)| {
                json!({ "area": area, "files": ids.iter().map(|id| digest::file_digest(id)).collect::<Vec<_>>() })
            })
            .collect();
    }
}

#[derive(Clone, Debug)]
pub struct Fingerprint {
    pub value: String,
    pub parts: Parts,
    /// `None` when no graph builder reads the Check's suite.
    pub providers: Option<Providers>,
}

/// What the suite of a Check adds to its fingerprint.
pub struct OfSuite<'a> {
    /// Given when a graph builder reads the suite: the files are then split.
    pub providers: Option<&'a Providers>,
    pub suite: Option<&'a Suite>,
    /// The Check ids of the suite, for its floor Check alone.
    pub floor_of: Option<&'a BTreeSet<&'a str>>,
}

/// The fingerprint of one Check: its claim text with its condition, the input files of this tree
/// by the parts `parts_of` puts them in, and the machine and method. A Check with no condition
/// keeps the digest of its claim text alone. The suite's own entry ends the part that holds the
/// files of no unit.
pub fn of_check(
    claim: &str,
    condition: &Condition,
    files: &BTreeMap<String, Entry>,
    parts_of: &dyn Fn(&str) -> BTreeSet<&'static str>,
    of_suite: OfSuite,
    object_format: &str,
) -> Fingerprint {
    let OfSuite { providers, suite, floor_of } = of_suite;
    let claim_part = format!("{}{}", digest::normalize_text(claim), condition.claim_lines());
    let mut names: Vec<&'static str> = if providers.is_some() { SPLIT_PARTS.to_vec() } else { vec![FILES] };
    names.extend(floor_of.map(|_| FLOOR));
    let mut held: BTreeMap<&str, Vec<(&String, &Entry)>> = BTreeMap::new();
    for (path, entry) in files {
        for part in parts_of(path) {
            held.entry(part).or_default().push((path, entry));
        }
    }
    let mut parts: BTreeMap<&'static str, String> = names
        .iter()
        .map(|&name| {
            let mut bytes = tree::files_bytes(name, held.remove(name).unwrap_or_default());
            if let Some(suite) = suite.filter(|_| name == OTHER || name == FILES) {
                bytes.extend_from_slice(format!("suite {} {}", suite.name, suite.entry_sha256).as_bytes());
            }
            if let Some(checks) = floor_of.filter(|_| name == FLOOR) {
                let lines: Vec<String> = checks.iter().map(|check| format!("check {check}")).collect();
                bytes.extend_from_slice(lines.join("\n").as_bytes());
            }
            (name, digest::parts_digest(&bytes))
        })
        .collect();
    parts.insert("claim", digest::text_digest(&claim_part));
    parts.insert("environment", digest::parts_digest(format!("environment\n{DEVELOPER_MACHINE}").as_bytes()));
    parts.insert("method", method_digest(object_format, providers));
    let combined: String = PART_NAMES
        .iter()
        .filter_map(|name| Some(format!("{name} {}\n", parts.get(name)?)))
        .collect();
    Fingerprint {
        value: digest::parts_digest(combined.as_bytes()),
        parts: Parts(parts),
        providers: providers.cloned(),
    }
}

fn method_digest(object_format: &str, providers: Option<&Providers>) -> String {
    let lines = providers.map(Providers::lines).unwrap_or_default();
    digest::parts_digest(
        format!("method\nschemes {}\nobject_format {object_format}{lines}", FINGERPRINT_SCHEMES.join(" ")).as_bytes(),
    )
}
