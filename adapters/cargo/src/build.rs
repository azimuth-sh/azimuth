//! One `cargo test --no-run --message-format=json` for the whole launch. Its messages name each
//! test binary and its target.

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde_json::Value;

use crate::error::AdapterError;
use crate::processes;

#[derive(Debug)]
pub struct TestBinary {
    pub target: String,
    pub kind: String,
    /// The root file of the target, where its `mod` declarations start.
    pub root_file: PathBuf,
    pub executable: PathBuf,
    /// Each test process runs from its package's folder, as `cargo test` runs it.
    pub package_folder: PathBuf,
}

pub enum Built {
    Failed,
    Binaries(Vec<TestBinary>),
}

pub fn build(package: Option<&str>) -> Result<Built, AdapterError> {
    let mut command = Command::new("cargo");
    command.args(["test", "--no-run", "--message-format=json"]);
    if let Some(package) = package {
        command.args(["-p", package]);
    }
    let mut child = processes::spawn(command.stdout(Stdio::piped()))?;
    let pipe = child.stdout.take().expect("standard output is piped");
    let reader = std::thread::spawn(move || {
        let mut binaries: Vec<TestBinary> = Vec::new();
        for line in BufReader::new(pipe).lines().map_while(Result::ok) {
            let Ok(message) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            match message["reason"].as_str() {
                // Standard output belongs to the report, so the compiler's words go to standard error.
                Some("compiler-message") => {
                    if let Some(text) = message["message"]["rendered"].as_str() {
                        eprint!("{text}");
                    }
                }
                Some("compiler-artifact") if message["profile"]["test"] == true => {
                    if let Some(binary) = test_binary(&message) {
                        if !binaries
                            .iter()
                            .any(|known| known.executable == binary.executable)
                        {
                            binaries.push(binary);
                        }
                    }
                }
                _ => {}
            }
        }
        binaries
    });
    let status = processes::wait(&mut child)?;
    let binaries = reader.join().unwrap_or_default();
    Ok(if status.success() {
        Built::Binaries(binaries)
    } else {
        Built::Failed
    })
}

fn test_binary(message: &Value) -> Option<TestBinary> {
    let target = &message["target"];
    Some(TestBinary {
        target: target["name"].as_str()?.to_string(),
        kind: target["kind"].get(0)?.as_str()?.to_string(),
        root_file: PathBuf::from(target["src_path"].as_str()?),
        executable: PathBuf::from(message["executable"].as_str()?),
        package_folder: PathBuf::from(message["manifest_path"].as_str()?)
            .parent()?
            .to_path_buf(),
    })
}
