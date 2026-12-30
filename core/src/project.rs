//! The project file, `azimuth/project.toml`. It is data, so the reader is strict: a key or a
//! table that the CLI does not know is a reading error, because a mistyped key ignored silently
//! could make a suite run without its proof.

use std::collections::BTreeMap;

use toml::{Table, Value};

use crate::canonical::canonical_json;
use crate::digest::sha256_hex;
use crate::reading::ReadingError;
use crate::source::Source;
use crate::verdicts::glob;

pub const PROJECT_FILE: &str = "azimuth/project.toml";

/// The key the adapter asks the runner by when a suite declares no `marker_key`.
pub const DEFAULT_MARKER_KEY: &str = "Check";

const KIND: &str = "project file";

#[derive(Debug)]
pub struct Project {
    pub cli: String,
    pub repositories: Vec<Repository>,
    pub areas: Vec<Area>,
    pub suites: Vec<Suite>,
    pub facilities: Vec<Facility>,
    pub components: Vec<Component>,
}

/// One repository of the project and the branch its changes are compared with.
#[derive(Debug)]
pub struct Repository {
    pub name: String,
    pub target: String,
}

/// An area is declared here by name and by the repository that owns it. Its mounts are in the
/// `azimuth/repository.toml` of that repository.
#[derive(Debug)]
pub struct Area {
    pub name: String,
    pub repository: String,
    /// The area where resources of a kind live, by the kind. A kind with no entry lives in the
    /// area whose structure profile finds it.
    pub resources: BTreeMap<String, String>,
    /// The line of the `resources` key, for a reading error found after the project file was read.
    pub resources_line: u64,
}

#[derive(Debug)]
pub struct Suite {
    pub name: String,
    pub area: String,
    /// A folder from the root of the repository its area names, without a trailing slash.
    pub path: String,
    /// The line of the `path` key, for a reading error found after the project file was read.
    pub path_line: u64,
    pub adapter: String,
    pub marker: String,
    pub marker_key: Option<String>,
    /// Prose on what holds for every test of the suite, printed above the claim of each of its Checks.
    pub about: Option<String>,
    pub needs: Vec<String>,
    /// The names of the components the suite starts. Lint compares them with the declarations.
    pub starts: Vec<String>,
    /// The patterns of the files that the runner loads, from the root of the repository.
    pub loads: Vec<String>,
    pub time_limit_minutes: u64,
    /// The SHA-256 of the suite's `[[suite]]` table as written, in the canonical JSON of RFC 8785.
    /// The table and not the file, so that an edit elsewhere in the project file owes nothing.
    pub entry_sha256: String,
}

impl Suite {
    pub fn marker_key(&self) -> &str {
        self.marker_key.as_deref().unwrap_or(DEFAULT_MARKER_KEY)
    }

    /// Whether a path from the repository root lies inside the suite's folder.
    pub fn contains(&self, path: &str) -> bool {
        self.path == "." || path == self.path || path.starts_with(&format!("{}/", self.path))
    }

    /// Whether one entry of `loads` names the file.
    pub fn loads_entry_names(entry: &str, path: &str) -> bool {
        glob(entry.trim_start_matches("./"), path)
    }

    pub fn loads_file(&self, path: &str) -> bool {
        self.loads
            .iter()
            .any(|entry| Suite::loads_entry_names(entry, path))
    }
}

/// Something that runs, made from one or more areas.
#[derive(Debug)]
pub struct Component {
    pub name: String,
    pub areas: Vec<String>,
    /// `None` for a component that exposes no report, such as a bank nobody in the project builds.
    /// No launch reads it or applies a condition to it.
    pub report: Option<String>,
    /// The names of the component sides.
    pub sides: Vec<String>,
}

#[derive(Debug)]
pub struct Facility {
    pub name: String,
    pub proof: String,
}

impl Project {
    pub fn repository(&self, name: &str) -> Option<&Repository> {
        self.repositories.iter().find(|repository| repository.name == name)
    }

    pub fn area(&self, name: &str) -> Option<&Area> {
        self.areas.iter().find(|area| area.name == name)
    }

    /// The suites whose area names the repository.
    pub fn suites_of<'p>(&'p self, repository: &'p str) -> impl Iterator<Item = &'p Suite> + 'p {
        self.suites.iter().filter(move |suite| self.area(&suite.area).is_some_and(|area| area.repository == repository))
    }

    pub fn component(&self, name: &str) -> Option<&Component> {
        self.components.iter().find(|component| component.name == name)
    }

    /// The component of that name and its report path, when it declares both.
    pub fn reporting_component(&self, name: &str) -> Option<(&Component, &str)> {
        self.component(name).and_then(|component| Some((component, component.report.as_deref()?)))
    }

    pub fn suite(&self, name: &str) -> Option<&Suite> {
        self.suites.iter().find(|suite| suite.name == name)
    }

    pub fn facility(&self, name: &str) -> Option<&Facility> {
        self.facilities.iter().find(|facility| facility.name == name)
    }
}

pub fn read(source: &dyn Source) -> Result<Project, Vec<ReadingError>> {
    let text = match source.read_text(PROJECT_FILE) {
        Some(text) => text,
        None => {
            return Err(vec![ReadingError::new(
                KIND,
                PROJECT_FILE,
                1,
                "there is no project file azimuth/project.toml here. Run `azimuth init` at the root of the repository",
            )])
        }
    };
    parse(&text)
}

fn parse(text: &str) -> Result<Project, Vec<ReadingError>> {
    let table = match text.parse::<Table>() {
        Ok(table) => table,
        Err(error) => {
            let line = error.span().map(|span| line_at(text, span.start)).unwrap_or(1);
            let message = format!("the project file is not valid TOML: {}", error.message());
            return Err(vec![ReadingError::new(KIND, PROJECT_FILE, line, message)]);
        }
    };
    let mut reader = Reader::new(text, KIND, PROJECT_FILE, "the project file");
    let project = reader.project(&table);
    if reader.errors.is_empty() {
        Ok(project)
    } else {
        Err(reader.errors)
    }
}

/// Where a key stands: at the top of the file, in a table, or in one entry of an array of tables.
#[derive(Clone, Copy, PartialEq)]
pub enum Place<'a> {
    Top,
    Table(&'a str),
    Entry(&'a str, usize),
}

impl Place<'_> {
    fn describe(&self, noun: &str) -> String {
        match self {
            Place::Top => format!("the top of {noun}"),
            Place::Table(name) => format!("[{name}]"),
            Place::Entry(name, index) => format!("entry {} of [[{name}]]", index + 1),
        }
    }
}

/// Reads a TOML file that is data, so a key or a table the CLI does not know is a reading error.
pub struct Reader {
    locator: Locator,
    pub errors: Vec<ReadingError>,
    kind: &'static str,
    file: String,
    /// How a message calls the file, such as "the project file".
    noun: &'static str,
}

impl Reader {
    pub fn new(text: &str, kind: &'static str, file: &str, noun: &'static str) -> Reader {
        Reader { locator: Locator::new(text), errors: Vec::new(), kind, file: file.to_string(), noun }
    }

    pub fn describe(&self, place: Place) -> String {
        place.describe(self.noun)
    }

    pub fn line_of(&self, place: Place, key: Option<&str>) -> u64 {
        self.locator.line_of(place, key)
    }


    pub fn error(&mut self, place: Place, key: Option<&str>, message: String) {
        let line = self.locator.line_of(place, key);
        self.errors.push(ReadingError::new(self.kind, &self.file, line, message));
    }

    pub fn refuse_unknown_keys(&mut self, table: &Table, place: Place, known: &[&str]) {
        for key in table.keys() {
            if !known.contains(&key.as_str()) {
                self.unknown_key(place, key, key, &place.describe(self.noun), known);
            }
        }
    }

    /// `line_key` is the key whose line the error stands on, which differs from `key` inside an
    /// inline table.
    pub fn unknown_key(&mut self, place: Place, line_key: &str, key: &str, described: &str, known: &[&str]) {
        let message = format!(
            "{} has the key `{key}` in {described}, and the CLI does not know it. Remove it or correct its name; known keys there are {}",
            self.noun,
            known.iter().map(|known| format!("`{known}`")).collect::<Vec<_>>().join(", ")
        );
        self.error(place, Some(line_key), message);
    }

    fn project(&mut self, table: &Table) -> Project {
        self.refuse_unknown_keys(table, Place::Top, &["cli", "repository", "area", "suite", "facility", "component"]);
        let cli = self.cli(table);
        let single_table = matches!(table.get("repository"), Some(Value::Table(_)));
        let repositories: Vec<Repository> = if single_table {
            self.single_table(table);
            Vec::new()
        } else {
            let repositories: Vec<Repository> =
                self.entries(table, "repository").iter().map(|(index, entry)| self.repository(entry, *index)).collect();
            if repositories.is_empty() {
                self.error(Place::Top, None, "the project file declares no repository. Add one [[repository]] with `name` and `target`".to_string());
            }
            self.refuse_duplicates("repository", repositories.iter().map(|repository| repository.name.as_str()));
            repositories
        };
        let errors_before_areas = self.errors.len();
        let areas: Vec<Area> = self.entries(table, "area").iter().map(|(index, entry)| self.area(entry, *index, &repositories)).collect();
        if single_table {
            // The one error for the table says what to write, so each area of the old form adds nothing.
            self.errors.truncate(errors_before_areas);
        }
        let area_names: Vec<String> = areas.iter().map(|area| area.name.clone()).collect();
        let suites: Vec<Suite> = self.entries(table, "suite").iter().map(|(index, entry)| self.suite(entry, *index)).collect();
        let facilities: Vec<Facility> = self.entries(table, "facility").iter().map(|(index, entry)| self.facility(entry, *index)).collect();
        let components: Vec<Component> =
            self.entries(table, "component").iter().map(|(index, entry)| self.component(entry, *index, &area_names)).collect();
        self.refuse_duplicates("area", areas.iter().map(|area| area.name.as_str()));
        self.refuse_duplicates("suite", suites.iter().map(|suite| suite.name.as_str()));
        self.refuse_duplicates("facility", facilities.iter().map(|facility| facility.name.as_str()));
        self.refuse_duplicates("component", components.iter().map(|component| component.name.as_str()));
        for (index, area) in areas.iter().enumerate() {
            for named in area.resources.values().filter(|named| !area_names.contains(named)) {
                let message = format!("the `resources` of the area `{}` name the area `{named}`, which no [[area]] declares", area.name);
                self.error(Place::Entry("area", index), Some("resources"), message);
            }
        }
        for (index, suite) in suites.iter().enumerate() {
            if !suite.area.is_empty() && !area_names.contains(&suite.area) {
                let message = format!("the suite `{}` names the area `{}`, which no [[area]] declares", suite.name, suite.area);
                self.error(Place::Entry("suite", index), Some("area"), message);
            }
        }
        Project { cli, repositories, areas, suites, facilities, components }
    }

    fn single_table(&mut self, table: &Table) {
        let name = match table.get("repository") {
            Some(Value::Table(repository)) => repository.get("name").and_then(Value::as_str).unwrap_or("<name>").to_string(),
            _ => "<name>".to_string(),
        };
        let message = format!(
            "the table [repository] is no longer read. The project file lists every repository as [[repository]] with `name` and `target`, for example [[repository]] with name = \"{name}\", and each [[area]] names its own with repository = \"{name}\". The mounts of an area are in azimuth/repository.toml"
        );
        self.error(Place::Top, Some("repository"), message);
    }

    fn cli(&mut self, table: &Table) -> String {
        match table.get("cli") {
            Some(Value::String(version)) => {
                if !is_exact_version(version) {
                    let message = format!(
                        "`cli` must name one exact CLI version, such as `{}`, and `{version}` is not one. A range is not allowed while versions start with 0",
                        crate::VERSION
                    );
                    self.error(Place::Top, Some("cli"), message);
                }
                version.clone()
            }
            Some(_) => {
                self.error(Place::Top, Some("cli"), "`cli` must be text that names one exact CLI version".to_string());
                String::new()
            }
            None => {
                self.error(Place::Top, None, format!("the project file names no CLI version. Add `cli = \"{}\"`", crate::VERSION));
                String::new()
            }
        }
    }

    fn repository(&mut self, table: &Table, index: usize) -> Repository {
        let place = Place::Entry("repository", index);
        self.refuse_unknown_keys(table, place, &["name", "target"]);
        Repository { name: self.text(table, place, "name"), target: self.text(table, place, "target") }
    }

    fn area(&mut self, table: &Table, index: usize, repositories: &[Repository]) -> Area {
        let place = Place::Entry("area", index);
        self.refuse_unknown_keys(table, place, &["name", "repository", "mounts", "resources"]);
        if table.contains_key("mounts") {
            self.error(
                place,
                Some("mounts"),
                "`mounts` is no longer read in the project file. The mounts of an area are in azimuth/repository.toml of the repository it names".to_string(),
            );
        }
        let name = self.text(table, place, "name");
        let repository = self.text(table, place, "repository");
        if !repository.is_empty() && !repositories.iter().any(|declared| declared.name == repository) {
            let message = format!("the area `{name}` names the repository `{repository}`, which no [[repository]] declares");
            self.error(place, Some("repository"), message);
        }
        let resources = self.resources(table, place);
        Area { name, repository, resources, resources_line: self.line_of(place, Some("resources")) }
    }

    fn resources(&mut self, table: &Table, place: Place) -> BTreeMap<String, String> {
        let entries = match table.get("resources") {
            None => return BTreeMap::new(),
            Some(Value::Table(entries)) => entries,
            Some(_) => {
                let message = format!("`resources` in {} must be a table of a resource kind and an area, such as {{ table = \"<area>\" }}", place.describe(self.noun));
                self.error(place, Some("resources"), message);
                return BTreeMap::new();
            }
        };
        let mut resources = BTreeMap::new();
        for (kind, area) in entries {
            match area.as_str().filter(|area| !area.is_empty()) {
                Some(area) => {
                    resources.insert(kind.clone(), area.to_string());
                }
                None => {
                    let message = format!("`resources` in {} must name an area for the kind `{kind}`", place.describe(self.noun));
                    self.error(place, Some("resources"), message);
                }
            }
        }
        resources
    }

    fn suite(&mut self, table: &Table, index: usize) -> Suite {
        let place = Place::Entry("suite", index);
        self.refuse_unknown_keys(table, place, &["name", "area", "path", "adapter", "marker", "marker_key", "about", "needs", "starts", "loads", "time_limit_minutes"]);
        let path = self.text(table, place, "path");
        let marker = self.text(table, place, "marker");
        if !marker.is_empty() && marker.matches("<id>").count() != 1 {
            self.error(place, Some("marker"), format!("the marker form `{marker}` must hold `<id>` once, where the Check id stands"));
        }
        if marker.starts_with("<id>") {
            self.error(place, Some("marker"), "the marker form must have text before `<id>` so a marker has a beginning".to_string());
        }
        if path.starts_with('/') || path.split('/').any(|part| part == "..") {
            self.error(
                place,
                Some("path"),
                format!("the suite path `{path}` must be a folder inside the repository, written from its root"),
            );
        }
        let marker_key = match table.get("marker_key") {
            None => None,
            Some(Value::String(key)) if !key.is_empty() => Some(key.clone()),
            Some(_) => {
                self.error(place, Some("marker_key"), "`marker_key` must be a word, the key the runner tags tests with".to_string());
                None
            }
        };
        let about = match table.get("about") {
            None => None,
            Some(Value::String(about)) => Some(about.clone()),
            Some(_) => {
                self.error(place, Some("about"), "`about` must be text, the prose on what holds for every test of the suite".to_string());
                None
            }
        };
        let time_limit_minutes = match table.get("time_limit_minutes") {
            None => 30,
            Some(Value::Integer(minutes)) if *minutes >= 1 => *minutes as u64,
            Some(_) => {
                self.error(place, Some("time_limit_minutes"), "`time_limit_minutes` must be a whole number of at least 1".to_string());
                30
            }
        };
        // A table with a number that the canonical form refuses is already a reading error.
        let entry = serde_json::to_value(table).unwrap_or_default();
        let entry_sha256 = sha256_hex(canonical_json(&entry).unwrap_or_default().as_bytes());
        Suite {
            entry_sha256,
            path_line: self.line_of(place, Some("path")),
            time_limit_minutes,
            name: self.text(table, place, "name"),
            area: self.text(table, place, "area"),
            path: normalize_folder(&path),
            adapter: self.text(table, place, "adapter"),
            marker,
            marker_key,
            about,
            needs: self.texts(table, place, "needs", false),
            starts: self.texts(table, place, "starts", false),
            loads: self.texts(table, place, "loads", false),
        }
    }

    fn component(&mut self, table: &Table, index: usize, areas: &[String]) -> Component {
        let place = Place::Entry("component", index);
        self.refuse_unknown_keys(table, place, &["name", "areas", "report", "sides"]);
        let name = self.text(table, place, "name");
        let component_areas = self.texts(table, place, "areas", true);
        if matches!(table.get("areas"), Some(Value::Array(items)) if items.is_empty()) {
            self.error(place, Some("areas"), format!("the component `{name}` is made from no area. List one or more areas"));
        }
        for area in component_areas.iter().filter(|area| !areas.contains(area)) {
            let message = format!("the component `{name}` names the area `{area}`, which no [[area]] declares");
            self.error(place, Some("areas"), message);
        }
        let report = table.contains_key("report").then(|| self.text(table, place, "report"));
        if let Some(path) = report.as_ref().filter(|path| !path.is_empty() && !path.starts_with('/')) {
            self.error(place, Some("report"), format!("the report path `{path}` of the component `{name}` must be absolute and start with `/`"));
        }
        let sides = self.texts(table, place, "sides", false);
        Component { name, areas: component_areas, report, sides }
    }

    fn facility(&mut self, table: &Table, index: usize) -> Facility {
        let place = Place::Entry("facility", index);
        self.refuse_unknown_keys(table, place, &["name", "proof"]);
        Facility { name: self.text(table, place, "name"), proof: self.text(table, place, "proof") }
    }

    pub fn entries<'t>(&mut self, table: &'t Table, name: &str) -> Vec<(usize, &'t Table)> {
        match table.get(name) {
            None => Vec::new(),
            Some(Value::Array(items)) => {
                let mut entries = Vec::new();
                for (index, item) in items.iter().enumerate() {
                    match item {
                        Value::Table(entry) => entries.push((index, entry)),
                        _ => self.error(Place::Top, Some(name), format!("every entry of `{name}` must be a table, written [[{name}]]")),
                    }
                }
                entries
            }
            Some(_) => {
                self.error(Place::Top, Some(name), format!("`{name}` must be a list of tables, written [[{name}]]"));
                Vec::new()
            }
        }
    }

    pub fn text(&mut self, table: &Table, place: Place, key: &str) -> String {
        match table.get(key) {
            Some(Value::String(text)) if !text.is_empty() => text.clone(),
            Some(_) => {
                self.error(place, Some(key), format!("`{key}` in {} must be text that is not empty", place.describe(self.noun)));
                String::new()
            }
            None => {
                self.error(place, None, format!("{} has no `{key}`", place.describe(self.noun)));
                String::new()
            }
        }
    }

    pub fn texts(&mut self, table: &Table, place: Place, key: &str, required: bool) -> Vec<String> {
        match table.get(key) {
            Some(Value::Array(items)) => {
                let texts: Vec<String> = items.iter().filter_map(|item| item.as_str().map(str::to_string)).collect();
                if texts.len() != items.len() {
                    self.error(place, Some(key), format!("`{key}` in {} must be a list of text", place.describe(self.noun)));
                }
                texts
            }
            Some(_) => {
                self.error(place, Some(key), format!("`{key}` in {} must be a list of text", place.describe(self.noun)));
                Vec::new()
            }
            None => {
                if required {
                    self.error(place, None, format!("{} has no `{key}`", place.describe(self.noun)));
                }
                Vec::new()
            }
        }
    }

    pub fn refuse_duplicates<'n>(&mut self, table: &str, names: impl Iterator<Item = &'n str>) {
        let mut seen: Vec<&str> = Vec::new();
        for (index, name) in names.enumerate() {
            if name.is_empty() {
                continue;
            }
            if seen.contains(&name) {
                let message = format!("two [[{table}]] entries have the name `{name}`. A name is unique; rename one");
                self.error(Place::Entry(table, index), Some("name"), message);
            }
            seen.push(name);
        }
    }
}

/// An exact version is `MAJOR.MINOR.PATCH` with an optional pre-release and build part, so any
/// operator, wildcard or list makes it a range.
fn is_exact_version(version: &str) -> bool {
    let (core, rest) = match version.find(['-', '+']) {
        Some(index) => (&version[..index], &version[index..]),
        None => (version, ""),
    };
    let numbers: Vec<&str> = core.split('.').collect();
    let numbers_ok = numbers.len() == 3 && numbers.iter().all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()));
    let rest_ok =
        rest.chars().skip(1).all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '+') && (rest.is_empty() || rest.len() > 1);
    numbers_ok && rest_ok
}

pub fn normalize_folder(path: &str) -> String {
    let trimmed = path.trim_start_matches("./").trim_end_matches('/');
    if trimmed.is_empty() {
        ".".to_string()
    } else {
        trimmed.to_string()
    }
}

fn line_at(text: &str, offset: usize) -> u64 {
    text[..offset.min(text.len())].matches('\n').count() as u64 + 1
}

/// Finds the line of a key in the text of the project file. The TOML reader keeps no positions,
/// so the lines of table headers and keys are found by reading the file line by line.
struct Locator {
    /// For each line: the place it belongs to and the key or header it holds.
    lines: Vec<(OwnedPlace, LineHolds)>,
}

#[derive(Clone, PartialEq)]
enum OwnedPlace {
    Top,
    Table(String),
    Entry(String, usize),
}

enum LineHolds {
    Header,
    Key(String),
    Other,
}

impl Locator {
    fn new(text: &str) -> Locator {
        let mut lines = Vec::new();
        let mut place = OwnedPlace::Top;
        let mut entry_counts: Vec<(String, usize)> = Vec::new();
        for line in text.lines() {
            let trimmed = line.trim();
            if let Some(name) = trimmed.strip_prefix("[[").and_then(|rest| rest.split("]]").next()) {
                let name = name.trim().to_string();
                let index = match entry_counts.iter_mut().find(|(seen, _)| *seen == name) {
                    Some((_, count)) => {
                        *count += 1;
                        *count
                    }
                    None => {
                        entry_counts.push((name.clone(), 0));
                        0
                    }
                };
                place = OwnedPlace::Entry(name, index);
                lines.push((place.clone(), LineHolds::Header));
            } else if let Some(name) = trimmed.strip_prefix('[').and_then(|rest| rest.split(']').next()) {
                place = OwnedPlace::Table(name.trim().to_string());
                lines.push((place.clone(), LineHolds::Header));
            } else if let Some((key, _)) = trimmed.split_once('=') {
                let key = key.trim().trim_matches(['"', '\'']).to_string();
                lines.push((place.clone(), LineHolds::Key(key)));
            } else {
                lines.push((place.clone(), LineHolds::Other));
            }
        }
        Locator { lines }
    }

    /// The line of a key in a place, or of the place's header when no key is given. A table
    /// written as a header at the top level is found by its header.
    fn line_of(&self, place: Place, key: Option<&str>) -> u64 {
        let wanted = match place {
            Place::Top => OwnedPlace::Top,
            Place::Table(name) => OwnedPlace::Table(name.to_string()),
            Place::Entry(name, index) => OwnedPlace::Entry(name.to_string(), index),
        };
        let found = self.lines.iter().position(|(line_place, holds)| {
            *line_place == wanted
                && match (key, holds) {
                    (Some(key), LineHolds::Key(held)) => held == key,
                    (None, LineHolds::Header) => true,
                    _ => false,
                }
        });
        let found = found.or_else(|| match (place, key) {
            (Place::Top, Some(key)) => self.lines.iter().position(|(line_place, holds)| {
                matches!(holds, LineHolds::Header)
                    && match line_place {
                        OwnedPlace::Table(name) | OwnedPlace::Entry(name, _) => name == key || name.starts_with(&format!("{key}.")),
                        OwnedPlace::Top => false,
                    }
            }),
            (_, Some(_)) => self.line_index_of_place(&wanted),
            _ => None,
        });
        found.map(|index| index as u64 + 1).unwrap_or(1)
    }

    fn line_index_of_place(&self, wanted: &OwnedPlace) -> Option<usize> {
        self.lines.iter().position(|(line_place, holds)| line_place == wanted && matches!(holds, LineHolds::Header))
    }
}
