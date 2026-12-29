//! The folder one launch gives the files for their reads: empty at the start, described by
//! `components.json`, and read into the report's `components` at the end. It has the form that
//! the adapter for `cargo test` gives, so one code that starts a component serves both.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

pub const ENVIRONMENT_VARIABLE: &str = "AZIMUTH_READS";
const COMPONENTS_FILE: &str = "components.json";

pub struct ReadsFolder {
    path: PathBuf,
    requested: Vec<String>,
}

impl ReadsFolder {
    pub fn create(components: &[Value]) -> Result<ReadsFolder, String> {
        let path = new_folder()
            .map_err(|error| format!("the folder for reads could not be created: {error}"))?;
        let requested = components
            .iter()
            .filter_map(|component| component["name"].as_str().map(str::to_string))
            .collect();
        let folder = ReadsFolder { path, requested };
        let listed: Vec<Value> = components
            .iter()
            .map(|component| json!({ "name": component["name"], "report": component["report"] }))
            .collect();
        std::fs::write(
            folder.path.join(COMPONENTS_FILE),
            Value::Array(listed).to_string(),
        )
        .map_err(|error| format!("{COMPONENTS_FILE} could not be written: {error}"))?;
        Ok(folder)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Every read file in the folder, grouped by component name: the components of the request
    /// first in their order, then the names no component of the request has. A file that is not
    /// a read stops the launch.
    pub fn collect(&self) -> Result<Vec<Value>, String> {
        let unreadable =
            |error: std::io::Error| format!("the folder for reads could not be read: {error}");
        let mut files = Vec::new();
        for entry in std::fs::read_dir(&self.path).map_err(unreadable)? {
            let entry = entry.map_err(unreadable)?;
            if entry.file_type().map_err(unreadable)?.is_file()
                && entry.file_name() != COMPONENTS_FILE
            {
                files.push(entry.path());
            }
        }
        files.sort();

        let mut by_name: BTreeMap<String, Vec<Value>> = BTreeMap::new();
        for file in files {
            let (name, read) = read(&file)?;
            by_name.entry(name).or_default().push(read);
        }
        let mut ordered: Vec<(String, Vec<Value>)> = self
            .requested
            .iter()
            .filter_map(|name| by_name.remove_entry(name))
            .collect();
        ordered.extend(by_name);
        Ok(ordered
            .into_iter()
            .map(|(name, reads)| json!({ "name": name, "reads": reads }))
            .collect())
    }
}

impl Drop for ReadsFolder {
    fn drop(&mut self) {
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
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => attempt += 1,
            Err(error) => return Err(error),
        }
    }
}

fn read(file: &Path) -> Result<(String, Value), String> {
    let name_of_file = file
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();
    let not_a_read =
        |why: &str| format!("the file {name_of_file} in the folder for reads is not a read: {why}");
    let document: Value = std::fs::read(file)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .ok_or_else(|| not_a_read("it is not JSON text"))?;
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
