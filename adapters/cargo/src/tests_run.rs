//! Listing a test binary and running one marked test as a process of its own.

use std::collections::BTreeSet;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use crate::build::TestBinary;
use crate::error::AdapterError;
use crate::processes;

/// What every process of the launch is given beyond the environment the adapter has.
pub struct Environment {
    pub context: String,
    pub reads: String,
}

fn command(binary: &TestBinary, environment: &Environment) -> Command {
    let mut command = Command::new(&binary.executable);
    command
        .current_dir(&binary.package_folder)
        .env("CARGO_MANIFEST_DIR", &binary.package_folder)
        .env("AZIMUTH_CONTEXT", &environment.context)
        .env(crate::reads::ENVIRONMENT_VARIABLE, &environment.reads);
    command
}

/// The paths a binary lists with `--list --format terse`.
pub fn list(
    binary: &TestBinary,
    environment: &Environment,
) -> Result<BTreeSet<String>, AdapterError> {
    let (status, output) = processes::capture_stdout(
        command(binary, environment).args(["--list", "--format", "terse"]),
    )?;
    if !status.success() {
        eprintln!("azimuth-cargo: {} ended with {status} when asked for its tests, so none of its tests is listed", binary.executable.display());
        return Ok(BTreeSet::new());
    }
    Ok(String::from_utf8_lossy(&output)
        .lines()
        .filter_map(|line| line.strip_suffix(": test"))
        .map(str::to_string)
        .collect())
}

pub struct Ran {
    pub passed: bool,
    pub duration_ms: u64,
}

pub struct Job<'a> {
    pub binary: &'a TestBinary,
    pub path: String,
}

/// Runs every job as `<binary> --exact <path>`, at most `parallel` at once. A job's output is
/// kept together and goes to standard error when the job ends.
pub fn run_all(
    jobs: &[Job],
    environment: &Environment,
    parallel: usize,
) -> Result<Vec<Ran>, AdapterError> {
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<Result<Ran, AdapterError>>>> =
        Mutex::new((0..jobs.len()).map(|_| None).collect());
    let output = Mutex::new(());
    std::thread::scope(|scope| {
        for _ in 0..parallel.max(1).min(jobs.len()) {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(job) = jobs.get(index) else {
                    return;
                };
                let ran = run_one(job, environment, &output);
                results
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())[index] = Some(ran);
            });
        }
    });
    results
        .into_inner()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .into_iter()
        .map(|ran| ran.expect("every job ran"))
        .collect()
}

fn run_one(job: &Job, environment: &Environment, output: &Mutex<()>) -> Result<Ran, AdapterError> {
    let file = scratch_file().map_err(|cause| {
        crate::error::error(format!("the output of a test could not be held: {cause}"))
    })?;
    let both = |file: &File| file.try_clone().map(Stdio::from);
    let held = |cause: std::io::Error| {
        crate::error::error(format!("the output of a test could not be held: {cause}"))
    };
    let started = Instant::now();
    let mut child = processes::spawn(
        command(job.binary, environment)
            .args(["--exact", &job.path])
            .stdout(both(&file).map_err(held)?)
            .stderr(both(&file).map_err(held)?),
    )?;
    let status = processes::wait(&mut child)?;
    let duration_ms = started.elapsed().as_millis() as u64;

    let mut text = Vec::new();
    let mut file = file;
    file.seek(SeekFrom::Start(0))
        .and_then(|_| file.read_to_end(&mut text))
        .map_err(held)?;
    let text = String::from_utf8_lossy(&text);
    {
        let _together = output
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut stderr = std::io::stderr().lock();
        let _ = writeln!(
            stderr,
            "azimuth-cargo: output of {} {}",
            job.binary.target, job.path
        );
        let _ = stderr.write_all(text.as_bytes());
        if !text.is_empty() && !text.ends_with('\n') {
            let _ = stderr.write_all(b"\n");
        }
    }
    Ok(Ran {
        passed: status.success() && summary_says_one_passed(&text),
        duration_ms,
    })
}

/// The summary line of libtest: `test result: ok. 1 passed; 0 failed; ...`.
fn summary_says_one_passed(text: &str) -> bool {
    text.lines().any(|line| {
        let Some(counts) = line.trim().strip_prefix("test result: ok.") else {
            return false;
        };
        counts
            .split(';')
            .next()
            .is_some_and(|passed| passed.trim() == "1 passed")
    })
}

/// A file nobody can reach by name, so the output of a process leaves nothing behind.
fn scratch_file() -> std::io::Result<File> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    loop {
        let path = std::env::temp_dir().join(format!(
            "azimuth-cargo-{}-{}.log",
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
                remove(&path);
                return Ok(file);
            }
            Err(cause) if cause.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(cause) => return Err(cause),
        }
    }
}

fn remove(path: &Path) {
    let _ = std::fs::remove_file(path);
}
