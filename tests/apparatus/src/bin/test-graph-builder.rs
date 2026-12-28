//! The graph builder of the core's tests. It reads no code: a test writes the `graph-1` document,
//! and the structure profile's `command` says what the builder does with it.
//!
//! - `--document <file>` prints that file as it is, whatever it holds.
//! - `--fail <word>` writes the word to standard error and ends with status 1, also after a
//!   document.
//!
//! With neither, it prints nothing and ends with status 0. Every other argument is ignored, which
//! covers what the core appends. Each start is recorded in the file named by `APPARATUS_LOG`, with
//! the arguments and the working folder.

use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    record(&args);
    let value_of = |name: &str| args.iter().position(|arg| arg == name).and_then(|at| args.get(at + 1));

    if let Some(document) = value_of("--document") {
        let text = std::fs::read(document).unwrap_or_else(|error| panic!("read {document}: {error}"));
        std::io::stdout().write_all(&text).expect("standard output is writable");
    }
    if let Some(word) = value_of("--fail") {
        eprintln!("{word}");
        std::process::exit(1);
    }
}

fn record(args: &[String]) {
    let Ok(path) = std::env::var("APPARATUS_LOG") else {
        return;
    };
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .expect("the apparatus log is writable");
    let entry = serde_json::json!({
        "program": "test-graph-builder",
        "args": args,
        "cwd": std::env::current_dir().map(|dir| dir.display().to_string()).unwrap_or_default(),
    });
    writeln!(file, "{entry}").expect("the apparatus log entry is written");
}
