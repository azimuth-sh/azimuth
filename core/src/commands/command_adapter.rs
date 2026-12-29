//! `azimuth command-adapter`, the adapter for a runner that has no tags: it runs every executable
//! file of the suite's folder that carries a marker. It speaks the adapter contract, so the core
//! starts it as it starts any other adapter.

mod reads;

use std::collections::BTreeSet;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::git;
use crate::launch;
use crate::markers;
use crate::output::{self, status};
use reads::ReadsFolder;

const NAME: &str = "azimuth-command-adapter";
const NOT_RUN_STATUS: i32 = 2;

/// A marked executable file of the suite's folder, which is one test.
struct MarkedFile {
    /// Relative to the suite's folder.
    path: String,
    checks: Vec<String>,
}

struct Ran {
    outcome: &'static str,
    /// Why the file was not run, when it said so.
    reason: Option<String>,
    duration_ms: u64,
}

pub fn run() -> i32 {
    match answer() {
        Ok(report) => {
            if launch::stop_requested() {
                return status::COULD_NOT;
            }
            let mut stdout = std::io::stdout().lock();
            match stdout
                .write_all(report.to_string().as_bytes())
                .and_then(|_| stdout.flush())
            {
                Ok(()) => status::FINE,
                Err(error) => {
                    output::could_not(&format!("{NAME}: the report could not be written: {error}"))
                }
            }
        }
        Err(cause) => output::could_not(&format!("{NAME}: {cause}")),
    }
}

fn answer() -> Result<Value, String> {
    let mut text = String::new();
    std::io::stdin()
        .read_to_string(&mut text)
        .map_err(|error| format!("the request could not be read: {error}"))?;
    let request: Value =
        serde_json::from_str(&text).map_err(|_| "the request is not one JSON object")?;
    if request["format"] != launch::REQUEST_FORMAT {
        return Err("the request is not an adapter-request-1".to_string());
    }
    if request["verb"] != "run" {
        return Err(
            "the verb of the request is not `run`, the one verb this adapter knows".to_string(),
        );
    }
    let asked: BTreeSet<&str> = request["checks"]
        .as_array()
        .ok_or("the request has no `checks`")?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let marker = request["marker"]
        .as_str()
        .ok_or("the request has no `marker`")?;
    let components = request["components"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let context = if request["condition"].is_object() {
        request["condition"].to_string()
    } else {
        "{}".to_string()
    };

    let folder = std::env::current_dir()
        .map_err(|error| format!("the suite's folder could not be read: {error}"))?;
    let files = marked_files(&folder, marker)?;
    let reads = ReadsFolder::create(&components)?;
    let mut tests = Vec::new();
    for file in files {
        let ran = if file
            .checks
            .iter()
            .any(|check| asked.contains(check.as_str()))
        {
            run_file(&folder, &file.path, &context, reads.path())?
        } else {
            Ran {
                outcome: "not_run",
                reason: None,
                duration_ms: 0,
            }
        };
        let mut test = json!({ "name": file.path, "checks": file.checks, "outcome": ran.outcome, "duration_ms": ran.duration_ms });
        output::set_present(&mut test, "reason", ran.reason);
        tests.push(test);
    }
    Ok(json!({
        "format": launch::REPORT_FORMAT,
        "adapter": { "name": NAME, "version": crate::VERSION },
        "build": "ok",
        "tests": tests,
        "components": reads.collect()?,
    }))
}

/// Only the files git would commit are looked at, as lint looks: a marker in ignored build output
/// is no marker, and such a file is no input of a Check.
fn marked_files(folder: &Path, marker: &str) -> Result<Vec<MarkedFile>, String> {
    let mut found = Vec::new();
    for path in git::files_of_folder(folder)? {
        let file = folder.join(&path);
        let executable = std::fs::metadata(&file)
            .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0);
        if !executable {
            continue;
        }
        let bytes =
            std::fs::read(&file).map_err(|error| format!("{path} could not be read: {error}"))?;
        let mut checks: Vec<String> = Vec::new();
        for check in markers::ids_in(marker, &String::from_utf8_lossy(&bytes)) {
            if !checks.contains(&check) {
                checks.push(check);
            }
        }
        if !checks.is_empty() {
            found.push(MarkedFile { path, checks });
        }
    }
    Ok(found)
}

/// Runs one file in the suite's folder. Standard output belongs to the report, so what the file
/// prints is held, and then passed on to standard error unless it is the reason.
fn run_file(folder: &Path, path: &str, context: &str, reads: &Path) -> Result<Ran, String> {
    let held = |error: std::io::Error| format!("the output of {path} could not be held: {error}");
    // A file and no pipe: a process the file leaves behind must not hold the adapter open.
    let mut printed = scratch_file().map_err(held)?;
    eprintln!("{NAME}: running {path}");
    let started = Instant::now();
    let spawned = Command::new(folder.join(path))
        .current_dir(folder)
        .env("AZIMUTH_CONTEXT", context)
        .env(reads::ENVIRONMENT_VARIABLE, reads)
        .stdin(Stdio::null())
        .stdout(Stdio::from(printed.try_clone().map_err(held)?))
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(error) => {
            let reason = format!("the file could not be started: {error}");
            eprintln!("{NAME}: {path}: {reason}");
            return Ok(Ran {
                outcome: "not_run",
                reason: Some(reason),
                duration_ms: 0,
            });
        }
    };
    let exit = loop {
        if launch::stop_requested() {
            return Err("asked to stop".to_string());
        }
        match child.try_wait() {
            Ok(Some(exit)) => break exit,
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            Err(error) => return Err(format!("wait for {path}: {error}")),
        }
    };
    let duration_ms = started.elapsed().as_millis() as u64;

    let mut bytes = Vec::new();
    printed
        .seek(SeekFrom::Start(0))
        .and_then(|_| printed.read_to_end(&mut bytes))
        .map_err(held)?;
    if exit.code() == Some(NOT_RUN_STATUS) {
        let reason = String::from_utf8_lossy(&bytes).trim().to_string();
        return Ok(Ran {
            outcome: "not_run",
            reason: Some(reason).filter(|reason| !reason.is_empty()),
            duration_ms,
        });
    }
    // Losing what a file printed must not lose its result.
    let _ = std::io::stderr().lock().write_all(&bytes);
    Ok(Ran {
        outcome: if exit.success() { "passed" } else { "failed" },
        reason: None,
        duration_ms,
    })
}

/// A file nobody can reach by name, so the output of a process leaves nothing behind.
fn scratch_file() -> std::io::Result<File> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    loop {
        let path = std::env::temp_dir().join(format!(
            "azimuth-command-{}-{}.log",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        match OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => {
                std::fs::remove_file(&path)?;
                return Ok(file);
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
}
