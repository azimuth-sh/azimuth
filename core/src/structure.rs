//! Structure profiles. An area names one with `profile` in `repository.toml`, and the profile may
//! join concern files with `include`. A key that the CLI does not know is a reading error, except
//! in `[builder]`, whose other keys only the graph builder reads and reports.

use std::collections::{BTreeMap, BTreeSet};

use toml::{Table, Value};

use crate::project::{Place, Reader};
use crate::reading::ReadingError;
use crate::repository::{covers, RepositoryFile, REPOSITORY_FILE};
use crate::source::Source;

const KIND: &str = "structure profile";

const PROFILE_KEYS: [&str; 11] = [
    "managed",
    "link_kinds",
    "extension_points",
    "builder",
    "include",
    "kind",
    "rule",
    "need",
    "fact",
    "resource",
    "reads",
];
const PROFILE_ONLY_KEYS: [&str; 3] = ["managed", "builder", "include"];
const KIND_KEYS: [&str; 11] = [
    "name",
    "role",
    "match",
    "unit_name",
    "side",
    "measuring",
    "discovered_through",
    "units",
    "follow",
    "reached_with",
    "serves",
];
const MATCH_TEXTS_KEYS: [&str; 7] = [
    "path",
    "implements",
    "nested_implements",
    "derives_from",
    "method_attribute",
    "dbset_of",
    "fn_attribute",
];
const MATCH_FLAG_KEYS: [&str; 7] = [
    "any_type",
    "cfg_test",
    "run_by_start_up",
    "bound_as_options",
    "under_suite_path",
    "only_function_exports",
    "no_jsx",
];
const MATCH_DIRECTIVE_KEY: &str = "directive";
const ROLES: [&str; 8] = [
    "operation",
    "shared",
    "private",
    "global",
    "setup",
    "test",
    "apparatus",
    "other",
];
const DISCOVERABLE_ROLES: [&str; 2] = ["operation", "setup"];
const MEASURING_ROLE: &str = "apparatus";
const CORE_LINK_KINDS: [&str; 2] = ["route", "message"];

/// The structure profile of one area, joined with its concern files.
#[derive(Debug)]
pub struct StructureProfile {
    pub area: String,
    /// The profile first, then its concern files in the order of `include`.
    pub files: Vec<String>,
    /// The component sides that the kinds declare.
    pub sides: BTreeSet<String>,
    /// The folders of the planted cases of the rules.
    planted: Vec<String>,
}

impl StructureProfile {
    /// Whether a file is part of what judges the code: the profile, a concern file or a planted case.
    pub fn judges(&self, path: &str) -> bool {
        self.files.iter().any(|file| file == path)
            || self.planted.iter().any(|folder| covers(folder, path))
    }
}

/// Where each kind name and rule id of one structure profile stands.
#[derive(Default)]
struct Declared {
    kinds: BTreeMap<String, String>,
    rules: BTreeMap<String, String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Profile,
    Concern,
}

/// The profiles that the areas of one repository name, as far as they can be read, and every
/// reading error in them.
pub fn read(
    source: &dyn Source,
    repository: &RepositoryFile,
) -> (Vec<StructureProfile>, Vec<ReadingError>) {
    let mut profiles = Vec::new();
    let mut errors = Vec::new();
    for area in &repository.areas {
        let Some(written) = &area.profile else {
            continue;
        };
        match find(source, written) {
            Some((path, bytes)) => profiles.push(read_profile(source, &area.name, path, bytes, &mut errors)),
            None => errors.push(ReadingError::new(
                "repository file",
                REPOSITORY_FILE,
                area.profile_line,
                format!(
                    "the area `{}` names `{written}` under `profile`, and the repository holds no such file. Write the path of the structure profile from the root of the repository",
                    area.name
                ),
            )),
        }
    }
    (profiles, errors)
}

/// A file named by its path from the root of the repository. A path that leaves the repository
/// names no file of it.
fn find(source: &dyn Source, written: &str) -> Option<(String, Vec<u8>)> {
    if written.starts_with('/') || written.split('/').any(|part| part == "..") {
        return None;
    }
    let path = from_root(written);
    source.read(&path).map(|bytes| (path, bytes))
}

fn from_root(written: &str) -> String {
    let parts: Vec<&str> = written
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    }
}

fn read_profile(
    source: &dyn Source,
    area: &str,
    path: String,
    bytes: Vec<u8>,
    errors: &mut Vec<ReadingError>,
) -> StructureProfile {
    let mut profile = StructureProfile {
        area: area.to_string(),
        files: vec![path.clone()],
        sides: BTreeSet::new(),
        planted: Vec::new(),
    };
    let mut declared = Declared::default();
    let (included, include_line) = read_file(
        &mut profile,
        &mut declared,
        &path,
        bytes,
        Part::Profile,
        errors,
    );
    for written in included {
        match find(source, &written) {
            Some((concern, bytes)) => {
                profile.files.push(concern.clone());
                read_file(&mut profile, &mut declared, &concern, bytes, Part::Concern, errors);
            }
            None => errors.push(ReadingError::new(
                KIND,
                &path,
                include_line,
                format!("`include` names `{written}`, and the repository holds no such file. Write the path of the concern file from the root of the repository"),
            )),
        }
    }
    profile
}

/// Adds what one file declares to the profile. Returns what the file includes, which only the
/// structure profile may do, and the line of its `include`.
fn read_file(
    profile: &mut StructureProfile,
    declared: &mut Declared,
    path: &str,
    bytes: Vec<u8>,
    part: Part,
    errors: &mut Vec<ReadingError>,
) -> (Vec<String>, u64) {
    let nothing = (Vec::new(), 1);
    let Ok(text) = String::from_utf8(bytes) else {
        errors.push(ReadingError::new(
            KIND,
            path,
            1,
            format!("{path} is not valid TOML: it is not UTF-8 text"),
        ));
        return nothing;
    };
    let table = match text.parse::<Table>() {
        Ok(table) => table,
        Err(error) => {
            let line = error
                .span()
                .map(|span| text[..span.start.min(text.len())].matches('\n').count() as u64 + 1)
                .unwrap_or(1);
            errors.push(ReadingError::new(
                KIND,
                path,
                line,
                format!("{path} is not valid TOML: {}", error.message()),
            ));
            return nothing;
        }
    };
    let noun = match part {
        Part::Profile => "the structure profile",
        Part::Concern => "the concern file",
    };
    let mut reader = Reader::new(&text, KIND, path, noun);
    let included = reader.structure_file(&table, profile, declared, path, part);
    let line = reader.line_of(Place::Top, Some("include"));
    errors.append(&mut reader.errors);
    (included, line)
}

impl Reader {
    fn structure_file(
        &mut self,
        table: &Table,
        profile: &mut StructureProfile,
        declared: &mut Declared,
        path: &str,
        part: Part,
    ) -> Vec<String> {
        let mut known = PROFILE_KEYS.to_vec();
        let mut judged = table.clone();
        if part == Part::Concern {
            known.retain(|key| !PROFILE_ONLY_KEYS.contains(key));
            judged.retain(|key, _| !PROFILE_ONLY_KEYS.contains(&key));
            for key in PROFILE_ONLY_KEYS
                .into_iter()
                .filter(|key| table.contains_key(*key))
            {
                let message = format!(
                    "the concern file has `{key}`, and only the structure profile `{}` holds `managed`, `[builder]` and `include`. Move it there",
                    profile.files[0]
                );
                self.error(Place::Top, Some(key), message);
            }
        }
        self.refuse_unknown_keys(&judged, Place::Top, &known);

        self.link_kinds(table);
        self.texts(table, Place::Top, "extension_points", false);
        for (index, entry) in self.entries(table, "kind") {
            self.structure_kind(entry, index, profile, declared, path);
        }
        for (index, entry) in self.entries(table, "rule") {
            self.structure_rule(entry, index, profile, declared, path);
        }
        for name in ["need", "fact", "resource", "reads"] {
            self.entries(table, name);
        }
        if part == Part::Concern {
            return Vec::new();
        }
        self.texts(table, Place::Top, "managed", false);
        self.builder(table);
        self.texts(table, Place::Top, "include", false)
    }

    fn link_kinds(&mut self, table: &Table) {
        for kind in self.texts(table, Place::Top, "link_kinds", false) {
            if CORE_LINK_KINDS.contains(&kind.as_str()) {
                let message = format!("`link_kinds` lists `{kind}`, a link kind that Azimuth itself has. Remove it from the list");
                self.error(Place::Top, Some("link_kinds"), message);
            }
        }
    }

    fn builder(&mut self, table: &Table) {
        match table.get("builder") {
            None => {}
            Some(Value::Table(builder)) => {
                self.text(builder, Place::Table("builder"), "command");
            }
            Some(_) => self.error(
                Place::Top,
                Some("builder"),
                "`builder` must be a table, written [builder]".to_string(),
            ),
        }
    }

    fn structure_kind(
        &mut self,
        table: &Table,
        index: usize,
        profile: &mut StructureProfile,
        declared: &mut Declared,
        path: &str,
    ) {
        let place = Place::Entry("kind", index);
        self.refuse_unknown_keys(table, place, &KIND_KEYS);
        let name = self.text(table, place, "name");
        let role = self.text(table, place, "role");
        self.text(table, place, "unit_name");
        self.kind_match(table, place);
        if !role.is_empty() && !ROLES.contains(&role.as_str()) {
            let message = format!(
                "the kind `{name}` has the role `{role}`, and the roles are {}",
                ROLES.join(", ")
            );
            self.error(place, Some("role"), message);
        }
        if let Some(side) = self.optional_text(table, place, "side") {
            profile.sides.insert(side);
        }
        match table.get("measuring") {
            None | Some(Value::Boolean(false)) => {}
            Some(Value::Boolean(true)) => {
                if !role.is_empty() && role != MEASURING_ROLE {
                    let message = format!("the kind `{name}` has `measuring = true` and the role `{role}`. Only a kind of the role {MEASURING_ROLE} may be measuring");
                    self.error(place, Some("measuring"), message);
                }
            }
            Some(_) => self.error(
                place,
                Some("measuring"),
                format!("`measuring` of the kind `{name}` must be true or false"),
            ),
        }
        if table.contains_key("discovered_through") {
            self.text_or_texts(table, place, "discovered_through", "discovered_through");
            if !role.is_empty() && !DISCOVERABLE_ROLES.contains(&role.as_str()) {
                let message = format!(
                    "the kind `{name}` has `discovered_through` and the role `{role}`. Only a kind of the role {} may declare it",
                    DISCOVERABLE_ROLES.join(" or ")
                );
                self.error(place, Some("discovered_through"), message);
            }
        }
        for key in ["units", "follow", "reached_with", "serves"] {
            self.optional_text(table, place, key);
        }
        if name.is_empty() {
            return;
        }
        if let Some(first) = declared.kinds.insert(name.clone(), path.to_string()) {
            let message = format!("two kinds of one structure profile have the name `{name}`, in {first} and in {path}. A name is unique; rename one");
            self.error(place, Some("name"), message);
        }
    }

    fn kind_match(&mut self, table: &Table, place: Place) {
        let matched = match table.get("match") {
            Some(Value::Table(matched)) => matched,
            Some(_) => {
                return self.error(
                    place,
                    Some("match"),
                    format!("`match` in {} must be a table", self.describe(place)),
                )
            }
            None => {
                return self.error(
                    place,
                    None,
                    format!("{} has no `match`", self.describe(place)),
                )
            }
        };
        let described = format!("`match` of {}", self.describe(place));
        let known: Vec<&str> = MATCH_TEXTS_KEYS
            .into_iter()
            .chain(MATCH_FLAG_KEYS)
            .chain([MATCH_DIRECTIVE_KEY])
            .collect();
        for (key, value) in matched {
            let key = key.as_str();
            if MATCH_TEXTS_KEYS.contains(&key) {
                self.text_or_texts(matched, place, key, "match");
            } else if MATCH_FLAG_KEYS.contains(&key) {
                if !value.is_bool() {
                    self.error(
                        place,
                        Some("match"),
                        format!("`{key}` in {described} must be true or false"),
                    );
                }
            } else if key == MATCH_DIRECTIVE_KEY {
                if !value.is_str() {
                    self.error(
                        place,
                        Some("match"),
                        format!("`{key}` in {described} must be text"),
                    );
                }
            } else {
                self.unknown_key(place, "match", key, &described, &known);
            }
        }
    }

    /// Only the keys that say where the rule stands and which files prove it.
    fn structure_rule(
        &mut self,
        table: &Table,
        index: usize,
        profile: &mut StructureProfile,
        declared: &mut Declared,
        path: &str,
    ) {
        let place = Place::Entry("rule", index);
        if let Some(folder) = self.optional_text(table, place, "planted") {
            profile.planted.push(from_root(&folder));
        }
        let Some(id) = self.optional_text(table, place, "id") else {
            return;
        };
        if let Some(first) = declared.rules.insert(id.clone(), path.to_string()) {
            if first != path {
                let message = format!("two files of one structure profile have the rule id `{id}`, {first} and {path}. An id is unique; rename one");
                self.error(place, Some("id"), message);
            }
        }
    }

    fn optional_text(&mut self, table: &Table, place: Place, key: &str) -> Option<String> {
        table
            .contains_key(key)
            .then(|| self.text(table, place, key))
            .filter(|text| !text.is_empty())
    }

    /// `line_key` is the key whose line the error stands on, which differs from `key` inside an
    /// inline table.
    fn text_or_texts(&mut self, table: &Table, place: Place, key: &str, line_key: &str) {
        let fits = match table.get(key) {
            Some(Value::String(_)) => true,
            Some(Value::Array(items)) => items.iter().all(Value::is_str),
            _ => false,
        };
        if !fits {
            let message = format!(
                "`{key}` in {} must be text or a list of text",
                self.describe(place)
            );
            self.error(place, Some(line_key), message);
        }
    }
}
