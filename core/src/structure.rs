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
const DEFAULT_LINK_KIND: &str = "route";

const RULE_KEYS: [&str; 10] = [
    "id",
    "says",
    "level",
    "forbidden",
    "required",
    "allowed",
    "applies_to",
    "author_guide",
    "reviewer_guide",
    "planted",
];
const VERDICT_KEYS: [(&str, Effect); 3] = [
    ("forbidden", Effect::Forbidden),
    ("required", Effect::Required),
    ("allowed", Effect::Allowed),
];
const NEED_CALL_KEYS: [&str; 5] = ["receiver", "function", "client", "base", "host"];
const BUILT_IN_FACTS: [&str; 4] = ["file_units", "package", "link", "resource"];
const SELECTION_FORMS: [&str; 6] = [
    "call",
    "creation",
    "declaration",
    "argument",
    "statements",
    "members",
];
const PLAIN_VALUE_FORMS: [&str; 8] = [
    "callee_name",
    "callee",
    "only_argument_type",
    "member_name",
    "member_type",
    "type_name",
    "container_kind",
    "container_static",
];
const NUMBERED_VALUE_FORMS: [&str; 3] = ["argument_form", "argument_text", "type_argument"];
const TYPE_ARGUMENT_FORM: &str = "type_argument";

/// The structure profile of one area, joined with its concern files.
#[derive(Debug)]
pub struct StructureProfile {
    pub area: String,
    /// The profile first, then its concern files in the order of `include`.
    pub files: Vec<String>,
    /// The component sides that the kinds declare.
    pub sides: BTreeSet<String>,
    pub rules: Vec<Rule>,
    pub needs: Vec<Need>,
    pub facts: Vec<Fact>,
    pub resources: Vec<Resource>,
    pub reads: Vec<Reads>,
}

impl StructureProfile {
    /// Whether a file is part of what judges the code: the profile, a concern file or a planted case.
    pub fn judges(&self, path: &str) -> bool {
        self.files.iter().any(|file| file == path)
            || self
                .rules
                .iter()
                .filter_map(|rule| rule.planted.as_deref())
                .any(|folder| covers(folder, path))
    }
}

// The entries below are read in full so that their faults are reading errors. The commands that
// print and judge them do not read every field.

#[allow(dead_code)]
#[derive(Debug)]
pub struct Rule {
    pub id: String,
    pub says: String,
    pub level: Level,
    /// `None` for a rule that a reviewer judges.
    pub verdict: Option<Verdict>,
    pub applies_to: AppliesTo,
    pub author_guide: Option<String>,
    pub reviewer_guide: Option<String>,
    /// The folder of the planted cases.
    pub planted: Option<String>,
    /// The structure profile or the concern file that holds the rule.
    pub file: String,
    pub line: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Level {
    Enforced,
    Warn,
    Review,
}

#[allow(dead_code)]
#[derive(Debug)]
pub struct Verdict {
    pub effect: Effect,
    pub form: Form,
}

#[derive(Debug, Clone, Copy)]
pub enum Effect {
    Forbidden,
    Required,
    Allowed,
}

#[allow(dead_code)]
#[derive(Debug)]
pub enum Form {
    Reference {
        from: Vec<Selector>,
        to: Vec<Selector>,
    },
    Fact {
        name: String,
        in_roles: Vec<String>,
        /// The `where` tables, each a test of some columns.
        conditions: Vec<Table>,
        column: Option<String>,
        values: Vec<String>,
    },
}

#[allow(dead_code)]
#[derive(Debug)]
pub struct Selector {
    pub kind: Option<String>,
    pub role: Option<String>,
    pub path: Option<String>,
}

/// Where the guides of a rule stand. All empty means the whole area of the structure profile.
#[allow(dead_code)]
#[derive(Debug, Default)]
pub struct AppliesTo {
    pub kinds: Vec<String>,
    pub roles: Vec<String>,
    pub folders: Vec<String>,
}

#[allow(dead_code)]
#[derive(Debug)]
pub struct Need {
    pub name: String,
    pub link_kind: String,
    pub guarded_by: Vec<String>,
    pub receiver: Option<String>,
    pub function: Option<String>,
    pub client: Option<String>,
    pub base: Option<String>,
    pub host: Option<String>,
    pub methods: Vec<String>,
    pub from_side: Option<String>,
    pub component: Option<String>,
    pub verb: Option<String>,
    pub address: Option<String>,
    pub route_argument: i64,
    pub options_argument: Option<i64>,
    pub verb_argument: Option<i64>,
    pub verb_call: Option<String>,
    pub spread_has_no_method: bool,
}

#[allow(dead_code)]
#[derive(Debug)]
pub struct Fact {
    pub name: String,
    pub select: Vec<Selection>,
    pub columns: BTreeMap<String, ValueForm>,
}

#[allow(dead_code)]
#[derive(Debug)]
pub enum Selection {
    Call {
        receiver: Vec<String>,
        receiver_not: Vec<String>,
        method: Vec<String>,
    },
    Creation {
        types: Vec<String>,
    },
    Declaration {
        implements: Vec<String>,
    },
    Argument {
        types: Vec<String>,
        callee_outside_repository: bool,
    },
    Statements {
        in_method: Option<String>,
        in_role: Option<String>,
    },
    Members {
        of_type_named: Option<String>,
        nested_in_kind: Option<String>,
    },
}

#[allow(dead_code)]
#[derive(Debug)]
pub enum ValueForm {
    /// A form written as one word, such as `callee` or `argument_text:0`.
    Named(String),
    FirstOf(Vec<ValueForm>),
    CallOn {
        on: String,
        reads: Vec<String>,
    },
    DeclaredAt(String),
}

#[allow(dead_code)]
#[derive(Debug)]
pub struct Resource {
    pub kind: String,
    pub edge: String,
    pub select: Vec<Selection>,
    /// The value form that gives the name of a resource found in code.
    pub name: Option<String>,
    pub files: Option<String>,
    pub keys: Option<String>,
    pub separators: Vec<String>,
}

#[allow(dead_code)]
#[derive(Debug)]
pub struct Reads {
    pub files: String,
    pub by: String,
    /// The structure profile or the concern file that holds the entry.
    pub file: String,
    pub line: u64,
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
    refuse_rule_ids_of_other_profiles(&profiles, &mut errors);
    (profiles, errors)
}

/// A rule id stands in one file of a repository. A concern file that several profiles include is
/// one file, and ids repeated inside one profile are refused while it is read.
fn refuse_rule_ids_of_other_profiles(
    profiles: &[StructureProfile],
    errors: &mut Vec<ReadingError>,
) {
    let mut first_places: BTreeMap<&str, (usize, &str)> = BTreeMap::new();
    for (index, profile) in profiles.iter().enumerate() {
        for rule in profile.rules.iter().filter(|rule| !rule.id.is_empty()) {
            let (first_index, first) = *first_places.entry(&rule.id).or_insert((index, &rule.file));
            if first_index != index && first != rule.file {
                errors.push(ReadingError::new(
                    KIND,
                    &rule.file,
                    rule.line,
                    format!("two files of one repository have the rule id `{}`, {first} and {}. An id is unique; rename one", rule.id, rule.file),
                ));
            }
        }
    }
}

/// A file named by its path from the root of the repository. A path that leaves the repository
/// names no file of it.
fn find(source: &dyn Source, written: &str) -> Option<(String, Vec<u8>)> {
    if leaves_repository(written) {
        return None;
    }
    let path = from_root(written);
    source.read(&path).map(|bytes| (path, bytes))
}

fn leaves_repository(written: &str) -> bool {
    written.starts_with('/') || written.split('/').any(|part| part == "..")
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
        rules: Vec::new(),
        needs: Vec::new(),
        facts: Vec::new(),
        resources: Vec::new(),
        reads: Vec::new(),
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
        for (index, entry) in self.entries(table, "need") {
            profile.needs.push(self.need_finder(entry, index));
        }
        for (index, entry) in self.entries(table, "fact") {
            profile.facts.push(self.declared_fact(entry, index));
        }
        for (index, entry) in self.entries(table, "resource") {
            profile.resources.push(self.resource_finder(entry, index));
        }
        for (index, entry) in self.entries(table, "reads") {
            profile.reads.extend(self.reads_entry(entry, index, path));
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

    fn structure_rule(
        &mut self,
        table: &Table,
        index: usize,
        profile: &mut StructureProfile,
        declared: &mut Declared,
        path: &str,
    ) {
        let place = Place::Entry("rule", index);
        self.refuse_unknown_keys(table, place, &RULE_KEYS);
        let id = self.text(table, place, "id");
        let says = self.text(table, place, "says");
        let level = self.rule_level(table, place, &id);
        let (verdict, author_guide, reviewer_guide) = if level == Level::Review {
            self.refuse_judged_by_machine(table, place, &id);
            let author_guide = self.text(table, place, "author_guide");
            let reviewer_guide = self.text(table, place, "reviewer_guide");
            (None, Some(author_guide), Some(reviewer_guide))
        } else {
            (
                self.verdict(table, place, &id),
                text_of(table, "author_guide"),
                text_of(table, "reviewer_guide"),
            )
        };
        let planted = self
            .optional_text(table, place, "planted")
            .filter(|folder| self.inside_repository(place, "planted", folder))
            .map(|folder| from_root(&folder));
        profile.rules.push(Rule {
            id: id.clone(),
            says,
            level,
            verdict,
            applies_to: applies_to(table),
            author_guide,
            reviewer_guide,
            planted,
            file: path.to_string(),
            line: self.line_of(place, None),
        });
        if id.is_empty() {
            return;
        }
        if let Some(first) = declared.rules.insert(id.clone(), path.to_string()) {
            let message = format!("two rules of one structure profile have the id `{id}`, in {first} and in {path}. An id is unique; rename one");
            self.error(place, Some("id"), message);
        }
    }

    fn rule_level(&mut self, table: &Table, place: Place, id: &str) -> Level {
        match self.optional_text(table, place, "level").as_deref() {
            None => Level::Enforced,
            Some("warn") => Level::Warn,
            Some("review") => Level::Review,
            Some(other) => {
                let message = format!("the rule `{id}` has the level `{other}`, and a level is `warn` or `review`. Remove `level` for a rule that is enforced");
                self.error(place, Some("level"), message);
                Level::Enforced
            }
        }
    }

    fn refuse_judged_by_machine(&mut self, table: &Table, place: Place, id: &str) {
        for (key, _) in VERDICT_KEYS {
            if table.contains_key(key) {
                let message = format!("the rule `{id}` has `level = \"review\"` and `{key}`. A rule that a reviewer judges has no verdict; remove `{key}` or `level`");
                self.error(place, Some(key), message);
            }
        }
        if table.contains_key("planted") {
            let message = format!("the rule `{id}` has `level = \"review\"` and `planted`. Nothing runs a rule that a reviewer judges; remove `planted` or `level`");
            self.error(place, Some("planted"), message);
        }
    }

    fn verdict(&mut self, table: &Table, place: Place, id: &str) -> Option<Verdict> {
        let stated: Vec<(&str, Effect)> = VERDICT_KEYS
            .into_iter()
            .filter(|(key, _)| table.contains_key(*key))
            .collect();
        match stated[..] {
            [(key, effect)] => {
                let form = self.verdict_form(&table[key], place, key, id)?;
                Some(Verdict { effect, form })
            }
            [] => {
                let message = format!("the rule `{id}` has none of `forbidden`, `required` and `allowed`. State its verdict with exactly one of them, or write `level = \"review\"`");
                self.error(place, None, message);
                None
            }
            [_, (second, _), ..] => {
                let keys: Vec<&str> = stated.iter().map(|(key, _)| *key).collect();
                let message = format!(
                    "the rule `{id}` has {}. A rule states its verdict with exactly one of `forbidden`, `required` and `allowed`; keep one",
                    quoted(&keys)
                );
                self.error(place, Some(second), message);
                None
            }
        }
    }

    fn verdict_form(&mut self, value: &Value, place: Place, key: &str, id: &str) -> Option<Form> {
        if let Some(verdict) = value.as_table() {
            if let Some(reference) = verdict.get("reference") {
                return Some(Form::Reference {
                    from: selectors(reference.get("from")),
                    to: selectors(reference.get("to")),
                });
            }
            if verdict.contains_key("fact") {
                return Some(Form::Fact {
                    name: text_of(verdict, "fact").unwrap_or_default(),
                    in_roles: texts_of(verdict.get("in_roles")),
                    conditions: tables_of(verdict.get("where")),
                    column: text_of(verdict, "column"),
                    values: texts_of(verdict.get("values")),
                });
            }
        }
        let written: Vec<&str> = value
            .as_table()
            .map(|verdict| verdict.keys().map(String::as_str).collect())
            .unwrap_or_default();
        let held = if written.is_empty() {
            "no form".to_string()
        } else {
            quoted(&written)
        };
        let message = format!("`{key}` of the rule `{id}` holds {held}, and a verdict has the form `reference` or `fact`");
        self.error(place, Some(key), message);
        None
    }

    fn need_finder(&mut self, table: &Table, index: usize) -> Need {
        let place = Place::Entry("need", index);
        let name = self.text(table, place, "name");
        if !NEED_CALL_KEYS.iter().any(|key| table.contains_key(*key)) {
            let message = format!(
                "{} has none of `receiver`, `function`, `client`, `base` and `host`, so it picks out no call. Add one of them",
                self.describe(place)
            );
            self.error(place, None, message);
        }
        Need {
            name,
            link_kind: text_of(table, "kind").unwrap_or_else(|| DEFAULT_LINK_KIND.to_string()),
            guarded_by: texts_of(table.get("guarded_by")),
            receiver: text_of(table, "receiver"),
            function: text_of(table, "function"),
            client: text_of(table, "client"),
            base: text_of(table, "base"),
            host: text_of(table, "host"),
            methods: texts_of(table.get("methods")),
            from_side: text_of(table, "from_side"),
            component: text_of(table, "component"),
            verb: text_of(table, "verb"),
            address: text_of(table, "address"),
            route_argument: number_of(table, "route_argument").unwrap_or(0),
            options_argument: number_of(table, "options_argument"),
            verb_argument: number_of(table, "verb_argument"),
            verb_call: text_of(table, "verb_call"),
            spread_has_no_method: flag_of(table, "spread_has_no_method"),
        }
    }

    fn declared_fact(&mut self, table: &Table, index: usize) -> Fact {
        let place = Place::Entry("fact", index);
        let name = self.text(table, place, "name");
        if BUILT_IN_FACTS.contains(&name.as_str()) {
            let message = format!(
                "{} has the name `{name}`, which is the name of a built-in fact. Rename the fact",
                self.describe(place)
            );
            self.error(place, Some("name"), message);
        }
        self.required(table, place, "select");
        let select = self.selections(table, place);
        self.required(table, place, "columns");
        let columns = self.columns(table, place);
        Fact {
            name,
            select,
            columns,
        }
    }

    fn required(&mut self, table: &Table, place: Place, key: &str) {
        if !table.contains_key(key) {
            let message = format!("{} has no `{key}`", self.describe(place));
            self.error(place, None, message);
        }
    }

    fn selections(&mut self, table: &Table, place: Place) -> Vec<Selection> {
        let Some(written) = table.get("select") else {
            return Vec::new();
        };
        let Some(items) = written
            .as_array()
            .filter(|items| items.iter().all(Value::is_table))
        else {
            let message = format!(
                "`select` in {} must be a list of selections",
                self.describe(place)
            );
            self.error(place, Some("select"), message);
            return Vec::new();
        };
        let mut selections = Vec::new();
        for item in items.iter().filter_map(Value::as_table) {
            if item.is_empty() {
                let message = format!(
                    "a selection in `select` of {} holds no form, and the forms of a selection are {}",
                    self.describe(place),
                    quoted(&SELECTION_FORMS)
                );
                self.error(place, Some("select"), message);
            }
            for (form, body) in item {
                match selection(form, body) {
                    Some(selection) => selections.push(selection),
                    None => {
                        let message = format!(
                            "`select` in {} has the selection form `{form}`, and the forms of a selection are {}",
                            self.describe(place),
                            quoted(&SELECTION_FORMS)
                        );
                        self.error(place, Some("select"), message);
                    }
                }
            }
        }
        selections
    }

    fn columns(&mut self, table: &Table, place: Place) -> BTreeMap<String, ValueForm> {
        let mut columns = BTreeMap::new();
        match table.get("columns") {
            None => {}
            Some(Value::Table(written)) => {
                for (column, value) in written {
                    match value_form(value) {
                        Ok(form) => {
                            columns.insert(column.clone(), form);
                        }
                        Err(unknown) => {
                            let message = format!(
                                "the column `{column}` in {} has the value form `{unknown}`, and the value forms are {}, `argument_form:<n>`, `argument_text:<n>`, `type_argument:<n>`, `first_of`, `call_on` and `declared_at`",
                                self.describe(place),
                                quoted(&PLAIN_VALUE_FORMS)
                            );
                            self.error(place, Some("columns"), message);
                        }
                    }
                }
            }
            Some(_) => {
                let message = format!(
                    "`columns` in {} must be a table of columns and their value forms",
                    self.describe(place)
                );
                self.error(place, Some("columns"), message);
            }
        }
        columns
    }

    fn resource_finder(&mut self, table: &Table, index: usize) -> Resource {
        let place = Place::Entry("resource", index);
        let kind = self.text(table, place, "kind");
        let edge = self.text(table, place, "edge");
        let select = self.selections(table, place);
        let name = table
            .contains_key("select")
            .then(|| self.text(table, place, "name"));
        let keys = table
            .contains_key("files")
            .then(|| self.text(table, place, "keys"));
        Resource {
            kind,
            edge,
            select,
            name,
            files: text_of(table, "files"),
            keys,
            separators: texts_of(table.get("separators")),
        }
    }

    fn reads_entry(&mut self, table: &Table, index: usize, path: &str) -> Option<Reads> {
        let place = Place::Entry("reads", index);
        let files = self.text(table, place, "files");
        let by = self.text(table, place, "by");
        if files.is_empty() || !self.inside_repository(place, "files", &files) || by.is_empty() {
            return None;
        }
        Some(Reads {
            files: from_root(&files),
            by,
            file: path.to_string(),
            line: self.line_of(place, None),
        })
    }

    fn inside_repository(&mut self, place: Place, key: &str, written: &str) -> bool {
        let inside = !leaves_repository(written);
        if !inside {
            let message = format!(
                "`{key}` in {} is `{written}`, which is not a path inside the repository. Write it from the root of the repository, with no `..`",
                self.describe(place)
            );
            self.error(place, Some(key), message);
        }
        inside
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

fn quoted(words: &[&str]) -> String {
    words
        .iter()
        .map(|word| format!("`{word}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn text_of(table: &Table, key: &str) -> Option<String> {
    table.get(key).and_then(Value::as_str).map(str::to_string)
}

/// One text or a list of texts.
fn texts_of(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::String(text)) => vec![text.clone()],
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|item| item.as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    }
}

/// One table or a list of tables.
fn tables_of(value: Option<&Value>) -> Vec<Table> {
    match value {
        Some(Value::Table(table)) => vec![table.clone()],
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|item| item.as_table().cloned())
            .collect(),
        _ => Vec::new(),
    }
}

fn number_of(table: &Table, key: &str) -> Option<i64> {
    table.get(key).and_then(Value::as_integer)
}

fn flag_of(table: &Table, key: &str) -> bool {
    table.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn selectors(value: Option<&Value>) -> Vec<Selector> {
    tables_of(value)
        .iter()
        .map(|table| Selector {
            kind: text_of(table, "kind"),
            role: text_of(table, "role"),
            path: text_of(table, "path"),
        })
        .collect()
}

fn applies_to(rule: &Table) -> AppliesTo {
    match rule.get("applies_to") {
        Some(Value::Table(table)) => AppliesTo {
            kinds: texts_of(table.get("kind")),
            roles: texts_of(table.get("role")),
            folders: texts_of(table.get("folder")),
        },
        _ => AppliesTo::default(),
    }
}

/// `None` for a form that a selection does not have.
fn selection(form: &str, body: &Value) -> Option<Selection> {
    let empty = Table::new();
    let body = body.as_table().unwrap_or(&empty);
    let selection = match form {
        "call" => Selection::Call {
            receiver: texts_of(body.get("receiver")),
            receiver_not: texts_of(body.get("receiver_not")),
            method: texts_of(body.get("method")),
        },
        "creation" => Selection::Creation {
            types: texts_of(body.get("type")),
        },
        "declaration" => Selection::Declaration {
            implements: texts_of(body.get("implements")),
        },
        "argument" => Selection::Argument {
            types: texts_of(body.get("type")),
            callee_outside_repository: flag_of(body, "callee_outside_repository"),
        },
        "statements" => Selection::Statements {
            in_method: text_of(body, "in_method"),
            in_role: text_of(body, "in_role"),
        },
        "members" => Selection::Members {
            of_type_named: text_of(body, "of_type_named"),
            nested_in_kind: text_of(body, "nested_in_kind"),
        },
        _ => return None,
    };
    Some(selection)
}

/// The error is what was written in the place of a value form.
fn value_form(value: &Value) -> Result<ValueForm, String> {
    match value {
        Value::String(word) if is_named_value_form(word) => Ok(ValueForm::Named(word.clone())),
        Value::String(word) => Err(word.clone()),
        Value::Table(table) => {
            if let Some(Value::Array(choices)) = table.get("first_of") {
                return choices
                    .iter()
                    .map(value_form)
                    .collect::<Result<_, _>>()
                    .map(ValueForm::FirstOf);
            }
            if let Some(on) = text_of(table, "call_on") {
                return Ok(ValueForm::CallOn {
                    on,
                    reads: texts_of(table.get("reads")),
                });
            }
            if let Some(column) = text_of(table, "declared_at") {
                return Ok(ValueForm::DeclaredAt(column));
            }
            Err(table.keys().cloned().collect::<Vec<_>>().join(", "))
        }
        other => Err(other.to_string()),
    }
}

fn is_named_value_form(word: &str) -> bool {
    if PLAIN_VALUE_FORMS.contains(&word) {
        return true;
    }
    word.split_once(':').is_some_and(|(form, argument)| {
        let numbered = !argument.is_empty() && argument.bytes().all(|byte| byte.is_ascii_digit());
        let from_an_end = form == TYPE_ARGUMENT_FORM && ["first", "last"].contains(&argument);
        NUMBERED_VALUE_FORMS.contains(&form) && (numbered || from_an_end)
    })
}
