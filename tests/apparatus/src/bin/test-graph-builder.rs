//! The graph builder of the core's tests. It reads no code: a test writes the `graph-1` document,
//! and the structure profile's `command` says what the builder does with it.
//!
//! - `--document <file>` prints that file as it is, whatever it holds.
//! - `--fail <word>` writes the word to standard error and ends with status 1, also after a
//!   document.
//! - `--add <path> <file>`, any number of times: while `<path>` is in the working folder, the lists
//!   and facts of the document in `<file>` are added to the one that is printed. This is how a
//!   planted case is read and reported. The record of a start then holds under `planted` each such
//!   path with its text, which is `null` while the path holds no file.
//! - `--hang-when <path> <signal>`: while `<path>` is in the working folder, writes the file
//!   `<signal>` and then stays until it is stopped, so a test can stop a run that has planted cases.
//!
//! With neither, it prints nothing and ends with status 0. Every other argument is ignored, which
//! covers what the core appends. Each start is recorded in the file named by `APPARATUS_LOG`, with
//! the arguments and the working folder.

use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    record(&args);
    let value_of = |name: &str| args.iter().position(|arg| arg == name).and_then(|at| args.get(at + 1));

    if let Some((path, signal)) = pairs_of(&args, "--hang-when").first() {
        if std::path::Path::new(path).exists() {
            std::fs::write(signal, path.as_bytes()).expect("the signal file is writable");
            std::thread::sleep(std::time::Duration::from_secs(60));
        }
    }
    if let Some(document) = value_of("--document") {
        let mut text = std::fs::read(document).unwrap_or_else(|error| panic!("read {document}: {error}"));
        let added: Vec<_> = pairs_of(&args, "--add").into_iter().filter(|(path, _)| std::path::Path::new(path).exists()).collect();
        if !added.is_empty() {
            text = with_added(&text, &added);
        }
        std::io::stdout().write_all(&text).expect("standard output is writable");
    }
    if let Some(word) = value_of("--fail") {
        eprintln!("{word}");
        std::process::exit(1);
    }
}

/// The two arguments after each occurrence of the flag.
fn pairs_of<'a>(args: &'a [String], flag: &str) -> Vec<(&'a String, &'a String)> {
    args.windows(3).filter(|window| window[0] == flag).map(|window| (&window[1], &window[2])).collect()
}

fn read_json(text: &[u8]) -> serde_json::Value {
    serde_json::from_slice(text).expect("a document that is added to, or adds, is JSON")
}

fn with_added(text: &[u8], added: &[(&String, &String)]) -> Vec<u8> {
    let mut document = read_json(text);
    for (_, file) in added {
        let fragment = std::fs::read(file).unwrap_or_else(|error| panic!("read {file}: {error}"));
        append(&mut document, read_json(&fragment));
    }
    document.to_string().into_bytes()
}

/// Lists are joined, and `facts` is joined name by name.
fn append(into: &mut serde_json::Value, from: serde_json::Value) {
    match (into, from) {
        (serde_json::Value::Array(into), serde_json::Value::Array(from)) => into.extend(from),
        (serde_json::Value::Object(into), serde_json::Value::Object(from)) => {
            for (name, value) in from {
                match into.get_mut(&name) {
                    Some(existing) => append(existing, value),
                    None => {
                        into.insert(name, value);
                    }
                }
            }
        }
        _ => {}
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
    let mut entry = serde_json::json!({
        "program": "test-graph-builder",
        "args": args,
        "cwd": std::env::current_dir().map(|dir| dir.display().to_string()).unwrap_or_default(),
    });
    let planted: Vec<_> = pairs_of(args, "--add")
        .into_iter()
        .map(|(path, _)| serde_json::json!({ "path": path, "text": std::fs::read_to_string(path).ok() }))
        .collect();
    if !planted.is_empty() {
        entry["planted"] = planted.into();
    }
    writeln!(file, "{entry}").expect("the apparatus log entry is written");
}
