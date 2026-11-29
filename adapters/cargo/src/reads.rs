//! The folder one launch gives the code of the tests for its reads: empty at the start, described
//! by `components.json`, and emptied of its files into the report's `components` at the end.

use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use crate::error::{error, AdapterError};
use crate::interrupt;

pub const ENVIRONMENT_VARIABLE: &str = "AZIMUTH_READS";
const COMPONENTS_FILE: &str = "components.json";

pub struct ReadsFolder {
    path: PathBuf,
    requested: Vec<String>,
}

impl ReadsFolder {
    pub fn create(components: &[Value]) -> Result<ReadsFolder, AdapterError> {
        let path = new_folder().map_err(|cause| {
            error(format!(
                "the folder for reads could not be created: {cause}"
            ))
        })?;
        interrupt::remove_on_stop(Some(path.clone()));
        let listed: Vec<Value> = components
            .iter()
            .map(|component| json!({ "name": component["name"], "report": component["report"] }))
            .collect();
        std::fs::write(path.join(COMPONENTS_FILE), Value::Array(listed).to_string())
            .map_err(|cause| error(format!("{COMPONENTS_FILE} could not be written: {cause}")))?;
        let requested = components
            .iter()
            .filter_map(|component| component["name"].as_str().map(str::to_string))
            .collect();
        Ok(ReadsFolder { path, requested })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Every read file in the folder, grouped by component name: the components of the request
    /// first in their order, then the names no component of the request has. A file that is not
    /// a read stops the launch.
    pub fn collect(&self) -> Result<Vec<Value>, AdapterError> {
        let mut files: Vec<PathBuf> = std::fs::read_dir(&self.path)
            .map_err(|cause| error(format!("the folder for reads could not be read: {cause}")))?
            .filter_map(Result::ok)
            .filter(|entry| {
                entry.file_type().is_ok_and(|kind| kind.is_file())
                    && entry.file_name() != COMPONENTS_FILE
            })
            .map(|entry| entry.path())
            .collect();
        files.sort();

        let mut by_name: Vec<(String, Vec<Value>)> = Vec::new();
        for file in files {
            let (name, read) = read(&file)?;
            match by_name.iter_mut().find(|(known, _)| *known == name) {
                Some((_, reads)) => reads.push(read),
                None => by_name.push((name, vec![read])),
            }
        }

        let mut ordered: Vec<(String, Vec<Value>)> = Vec::new();
        for name in &self.requested {
            if let Some(position) = by_name.iter().position(|(known, _)| known == name) {
                ordered.push(by_name.remove(position));
            }
        }
        by_name.sort_by(|first, second| first.0.cmp(&second.0));
        ordered.extend(by_name);
        Ok(ordered
            .into_iter()
            .map(|(name, reads)| json!({ "name": name, "reads": reads }))
            .collect())
    }

    pub fn remove(self) {
        interrupt::remove_on_stop(None);
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn new_folder() -> std::io::Result<PathBuf> {
    let mut attempt = 0u32;
    loop {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.subsec_nanos());
        let path = std::env::temp_dir().join(format!(
            "azimuth-reads-{}-{nanos}-{attempt}",
            std::process::id()
        ));
        match std::fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(cause) if cause.kind() == std::io::ErrorKind::AlreadyExists => attempt += 1,
            Err(cause) => return Err(cause),
        }
    }
}

fn read(file: &Path) -> Result<(String, Value), AdapterError> {
    let name_of_file = file
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();
    let not_a_read = |why: &str| {
        error(format!(
            "the file {name_of_file} in the folder for reads is not a read: {why}"
        ))
    };
    let text = std::fs::read(file)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .ok_or_else(|| not_a_read("it is not JSON text"))?;
    let document: Value =
        serde_json::from_str(&text).map_err(|_| not_a_read("it is not JSON text"))?;
    let Value::Object(document) = document else {
        return Err(not_a_read("it is not a JSON object"));
    };
    let name = document
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| not_a_read("it has no `name`"))?;
    let phase = document
        .get("phase")
        .and_then(Value::as_str)
        .ok_or_else(|| not_a_read("it has no `phase`"))?;
    let mut read = Map::new();
    read.insert("phase".to_string(), json!(phase));
    for field in ["report", "error"] {
        if let Some(value) = document.get(field) {
            read.insert(field.to_string(), value.clone());
        }
    }
    Ok((name.to_string(), Value::Object(read)))
}
