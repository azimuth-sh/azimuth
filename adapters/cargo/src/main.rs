// The adapter contract: no arguments, one adapter-request-1 on standard input, one
// adapter-report-1 on standard output, and the runner's output on standard error. Status 0 means
// a report was written, also when tests failed; anything else is a crashed launch.

mod build;
mod discover;
mod error;
mod interrupt;
mod processes;
mod reads;
mod source;
mod suite;
mod tests_run;

use std::collections::BTreeSet;
use std::io::{Read, Write};

use serde_json::{json, Value};

use error::{error, AdapterError};

const NAME: &str = "azimuth-cargo";
const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments == ["--version"] {
        println!("{VERSION}");
        return;
    }
    if !arguments.is_empty() {
        eprintln!("{NAME}: it takes no arguments but `--version`; a launch sends one adapter-request-1 on standard input");
        std::process::exit(1);
    }
    interrupt::install_stop_handlers();
    match answer() {
        Ok(report) => {
            interrupt::exit_if_stopped();
            let mut stdout = std::io::stdout().lock();
            if stdout
                .write_all(report.to_string().as_bytes())
                .and_then(|_| stdout.flush())
                .is_err()
            {
                std::process::exit(1);
            }
        }
        Err(cause) => {
            eprintln!("{NAME}: {cause}");
            std::process::exit(1);
        }
    }
}

fn answer() -> Result<Value, AdapterError> {
    let mut text = String::new();
    std::io::stdin()
        .read_to_string(&mut text)
        .map_err(|cause| error(format!("the request could not be read: {cause}")))?;
    let request: Value =
        serde_json::from_str(&text).map_err(|_| error("the request is not one JSON object"))?;
    if !request.is_object() {
        return Err(error("the request is not one JSON object"));
    }
    if request["format"] != "adapter-request-1" {
        return Err(error("the request is not an adapter-request-1"));
    }

    let mut report = match request["verb"].as_str() {
        Some("discover") => discover::report(text_of(&request, "folder")?)?,
        Some("run") => {
            let checks = request["checks"]
                .as_array()
                .ok_or_else(|| error("the request has no `checks`"))?;
            let asked = checks
                .iter()
                .map(|check| {
                    check
                        .as_str()
                        .map(str::to_string)
                        .ok_or_else(|| error("a Check id in `checks` is not text"))
                })
                .collect::<Result<BTreeSet<String>, AdapterError>>()?;
            let components = request["components"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            suite::run(
                text_of(&request, "marker_key")?,
                &asked,
                &request["condition"],
                &components,
            )?
        }
        Some(verb) => {
            return Err(error(format!(
                "the verb `{verb}` is not known; this adapter knows `discover` and `run`"
            )))
        }
        None => return Err(error("the request has no `verb`")),
    };
    report["format"] = json!("adapter-report-1");
    report["adapter"] = json!({ "name": NAME, "version": VERSION });
    Ok(report)
}

fn text_of<'a>(request: &'a Value, field: &str) -> Result<&'a str, AdapterError> {
    request[field]
        .as_str()
        .ok_or_else(|| error(format!("the request has no `{field}`")))
}
