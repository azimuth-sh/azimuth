//! The Rust graph builder. It reads the code of one area through `rust-analyzer scip` of the
//! repository's toolchain and prints one `graph-1` document.

mod address;
mod cache;
mod calls;
mod cargo;
mod facts;
mod graph;
mod index;
mod needs;
mod paths;
mod profile;
mod resources;
mod routes;
mod source;
mod units;

use std::path::PathBuf;
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const USAGE: &str = "usage: azimuth-graph-rust --root <repository> --profile <profile.toml>... --project-file <project.toml> --cache <folder> --area <name>";

pub struct Options {
    pub root: PathBuf,
    pub profiles: Vec<String>,
    pub cache: Option<PathBuf>,
    pub area: String,
}

fn options(arguments: &[String]) -> Option<Options> {
    let mut root = None;
    let mut project_file = None;
    let mut cache = None;
    let mut area = None;
    let mut profiles = Vec::new();
    for pair in arguments.chunks(2) {
        let [name, value] = pair else {
            return None;
        };
        match name.as_str() {
            "--root" => root = Some(PathBuf::from(value)),
            "--profile" => profiles.push(value.clone()),
            "--project-file" => project_file = Some(value),
            "--cache" => cache = Some(PathBuf::from(value)),
            "--area" => area = Some(value.clone()),
            _ => return None,
        }
    }
    project_file?;
    if profiles.is_empty() {
        return None;
    }
    let root = root?.canonicalize().ok()?;
    Some(Options {
        cache: cache.map(|cache| root.join(cache)),
        root,
        profiles,
        area: area?,
    })
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments == ["--version"] {
        println!("{VERSION}");
        return ExitCode::SUCCESS;
    }
    let Some(options) = options(&arguments) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match graph::document(&options) {
        Ok(document) => {
            println!("{document:#}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
