//! The verb `run`: builds the suite once, lists its tests, runs the ones of the asked Checks as
//! processes of their own and reports every marked test, also the ones not asked for.

use std::collections::BTreeSet;

use serde_json::{json, Value};

use crate::build::{self, Built, TestBinary};
use crate::error::AdapterError;
use crate::reads::ReadsFolder;
use crate::source;
use crate::tests_run::{self, Environment, Job};

struct Entry<'a> {
    binary: &'a TestBinary,
    path: String,
    checks: Vec<String>,
    ignored: bool,
}

pub fn run(
    marker_key: &str,
    asked: &BTreeSet<String>,
    condition: &Value,
    components: &[Value],
) -> Result<Value, AdapterError> {
    let binaries = match build::build(package_name().as_deref())? {
        Built::Failed => return Ok(json!({ "build": "failed", "tests": [] })),
        Built::Binaries(binaries) => binaries,
    };

    let reads = ReadsFolder::create(components)?;
    let environment = Environment {
        context: if condition.is_object() {
            condition.to_string()
        } else {
            "{}".to_string()
        },
        reads: reads.path().to_string_lossy().to_string(),
    };

    let mut entries = Vec::new();
    for binary in &binaries {
        let listed = tests_run::list(binary, &environment)?;
        for test in source::marked_tests(&binary.root_file, marker_key) {
            if listed.contains(&test.path) {
                entries.push(Entry {
                    binary,
                    path: test.path,
                    checks: test.checks,
                    ignored: test.ignored,
                });
            }
        }
    }

    let to_run: Vec<usize> = (0..entries.len())
        .filter(|&index| {
            !entries[index].ignored
                && entries[index]
                    .checks
                    .iter()
                    .any(|check| asked.contains(check))
        })
        .collect();
    let jobs: Vec<Job> = to_run
        .iter()
        .map(|&index| Job {
            binary: entries[index].binary,
            path: entries[index].path.clone(),
        })
        .collect();
    let ran = tests_run::run_all(&jobs, &environment, parallel_processes())?;

    let names = names(&entries);
    let mut reported: Vec<Value> = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let (outcome, duration_ms) = match to_run.iter().position(|&candidate| candidate == index) {
            Some(position) => (
                if ran[position].passed {
                    "passed"
                } else {
                    "failed"
                },
                ran[position].duration_ms,
            ),
            None if entry.ignored && entry.checks.iter().any(|check| asked.contains(check)) => {
                ("skipped", 0)
            }
            None => ("not_run", 0),
        };
        reported.push(json!({ "name": names[index], "checks": entry.checks, "outcome": outcome, "duration_ms": duration_ms }));
    }
    reported.sort_by(|first, second| first["name"].as_str().cmp(&second["name"].as_str()));

    let components = reads.collect();
    reads.remove();
    Ok(json!({ "build": "ok", "tests": reported, "components": components? }))
}

/// `-p` names the suite's package, which is the one the adapter was started in.
fn package_name() -> Option<String> {
    let text = std::fs::read_to_string("Cargo.toml").ok()?;
    let manifest = text.parse::<toml::Table>().ok()?;
    manifest
        .get("package")?
        .get("name")?
        .as_str()
        .map(str::to_string)
}

/// As many processes at once as `RUST_TEST_THREADS` names, or else as many as the machine has
/// CPUs, as `cargo test` decides its threads.
fn parallel_processes() -> usize {
    std::env::var("RUST_TEST_THREADS")
        .ok()
        .and_then(|text| text.trim().parse::<usize>().ok())
        .filter(|&count| count > 0)
        .or_else(|| {
            std::thread::available_parallelism()
                .ok()
                .map(|count| count.get())
        })
        .unwrap_or(1)
}

/// `<target>::<path>`, with the kind of the target before it when two targets give one name.
fn names(entries: &[Entry]) -> Vec<String> {
    let plain: Vec<String> = entries
        .iter()
        .map(|entry| format!("{}::{}", entry.binary.target, entry.path))
        .collect();
    plain
        .iter()
        .zip(entries)
        .map(|(name, entry)| {
            if plain.iter().filter(|other| *other == name).count() > 1 {
                format!("{}:{name}", entry.binary.kind)
            } else {
                name.clone()
            }
        })
        .collect()
}
