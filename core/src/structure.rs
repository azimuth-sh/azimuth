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
const KIND_KEYS: [&str; 12] = [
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
    "schema",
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
pub const ROLES: [&str; 8] = [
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
const SCHEMA_ROLE: &str = "global";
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
const NEED_KEYS: [(&str, Shape); 18] = [
    ("name", Shape::CheckedApart),
    ("kind", Shape::Text),
    ("guarded_by", Shape::Texts),
    ("receiver", Shape::Text),
    ("function", Shape::Text),
    ("client", Shape::Text),
    ("base", Shape::Text),
    ("host", Shape::Text),
    ("methods", Shape::Texts),
    ("from_side", Shape::Text),
    ("component", Shape::Text),
    ("verb", Shape::Text),
    ("address", Shape::Text),
    ("route_argument", Shape::Integer),
    ("options_argument", Shape::Integer),
    ("verb_argument", Shape::Integer),
    ("verb_call", Shape::Text),
    ("spread_has_no_method", Shape::Flag),
];
const ADDRESSES: [&str; 3] = ["path", "glob", "regex"];
const FACT_KEYS: [(&str, Shape); 3] = [
    ("name", Shape::CheckedApart),
    ("select", Shape::CheckedApart),
    ("columns", Shape::CheckedApart),
];
const RESOURCE_KEYS: [(&str, Shape); 7] = [
    ("kind", Shape::CheckedApart),
    ("edge", Shape::CheckedApart),
    ("select", Shape::CheckedApart),
    ("name", Shape::CheckedApart),
    ("files", Shape::Text),
    ("keys", Shape::CheckedApart),
    ("separators", Shape::Texts),
];
const EDGES: [&str; 2] = ["defines", "uses"];
const READS_KEYS: [(&str, Shape); 2] =
    [("files", Shape::CheckedApart), ("by", Shape::CheckedApart)];
const APPLIES_TO_KEYS: [(&str, Shape); 3] = [
    ("kind", Shape::Texts),
    ("role", Shape::Texts),
    ("folder", Shape::Texts),
];
const VERDICT_TABLE_KEYS: [(&str, Shape); 6] = [
    ("reference", Shape::CheckedApart),
    ("fact", Shape::Text),
    ("in_roles", Shape::Texts),
    ("where", Shape::CheckedApart),
    ("column", Shape::Text),
    ("values", Shape::Texts),
];
const REFERENCE_KEYS: [(&str, Shape); 2] =
    [("from", Shape::CheckedApart), ("to", Shape::CheckedApart)];
const SELECTOR_KEYS: [(&str, Shape); 3] = [
    ("kind", Shape::Text),
    ("role", Shape::Text),
    ("path", Shape::Text),
];
const COLUMN_TEST_KEYS: [(&str, Shape); 6] = [
    ("in", Shape::Values),
    ("not_in", Shape::Values),
    ("glob", Shape::Text),
    ("above", Shape::Number),
    ("below", Shape::Number),
    ("outside_folder_of_file", Shape::Flag),
];
/// The keys of a verdict table that only the `fact` form has.
const FACT_FORM_KEYS: [&str; 4] = ["in_roles", "where", "column", "values"];
/// Each built-in fact with its columns.
const BUILT_IN_FACTS: [(&str, &[&str]); 4] = [
    ("file_units", &["file", "units", "roles"]),
    ("package", &["project", "package"]),
    (
        "link",
        &[
            "kind",
            "address",
            "from_component",
            "from_side",
            "to_component",
            "to_side",
        ],
    ),
    (
        "resource",
        &["kind", "name", "area", "edge_area", "unit", "edge"],
    ),
];
/// The columns that every declared fact has besides the keys of its `columns`. `line` is none,
/// because a line number changes whenever code moves.
const DECLARED_FACT_COLUMNS: [&str; 2] = ["unit", "file"];
const VALUE_FORM_TABLE_KEYS: [&str; 3] = ["first_of", "call_on", "declared_at"];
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

/// A rule about code that is always on, so no structure profile lists it.
pub struct CoreRule {
    pub id: &'static str,
    pub says: &'static str,
    pub author_guide: &'static str,
    /// The roles that the rule judges. None means the whole area.
    pub roles: &'static [&'static str],
    /// Whether the rule judges only an area that no component lists.
    pub only_library_areas: bool,
}

pub const CORE_RULES: [CoreRule; 8] = [
    CoreRule {
        id: "only-tests-apparatus-and-global-units-reference-an-operation",
        says: "Only tests, apparatus and global units reference an operation.",
        author_guide: "Do not call another operation. Move what both need into shared code.",
        roles: &["operation", "setup", "shared", "private"],
        only_library_areas: false,
    },
    CoreRule {
        id: "code-and-tests-stand-in-separate-files",
        says: "A file holds no units of a code role together with units of the role test or apparatus.",
        author_guide: "Write tests and test helpers in files of their own. In Rust, write `#[cfg(test)] mod tests;` and put the tests in `tests.rs` in the folder of the module.",
        roles: &["operation", "shared", "private", "global", "setup", "test", "apparatus"],
        only_library_areas: false,
    },
    CoreRule {
        id: "a-kind-claims-every-file",
        says: "A kind claims every file that the graph builder reads in a managed folder.",
        author_guide: "Put a new file where a kind of this area matches it. When no kind fits, ask for a new kind before you write the file.",
        roles: &[],
        only_library_areas: false,
    },
    CoreRule {
        id: "code-is-reached-or-loaded",
        says: "Unreached code is a finding.",
        author_guide: "Reference new code from the code that uses it, or delete it. Code that a suite loads by path needs a `loads` entry on that suite.",
        roles: &["operation", "shared", "private"],
        only_library_areas: false,
    },
    CoreRule {
        id: "apparatus-is-reached-or-loaded",
        says: "Apparatus that nothing reaches and no suite loads is a finding.",
        author_guide: "Delete test helpers that no test uses. A helper that a runner loads by path needs a `loads` entry on its suite.",
        roles: &["apparatus"],
        only_library_areas: false,
    },
    CoreRule {
        id: "a-marked-test-stands-in-a-test-unit",
        says: "A marked test stands in a unit of the role test.",
        author_guide: "Put a marker only on a test, in a file that a kind of the role test claims.",
        roles: &["test"],
        only_library_areas: false,
    },
    CoreRule {
        id: "an-area-of-no-component-offers-nothing",
        says: "An area of no component offers nothing.",
        author_guide: "Map a route and write its handler in an area of the component that serves the route.",
        roles: &[],
        only_library_areas: true,
    },
    CoreRule {
        id: "code-references-only-its-own-component-and-libraries",
        says: "Code references only areas of its own component and library areas.",
        author_guide: "Call another component over a link. Put code that several components use into a library area, which no component lists, and keep that code free of references to any component.",
        roles: &["operation", "shared", "private", "global", "setup"],
        only_library_areas: false,
    },
];

/// The structure profile of one area, joined with its concern files.
#[derive(Debug)]
pub struct StructureProfile {
    pub area: String,
    /// The profile first, then its concern files in the order of `include`.
    pub files: Vec<String>,
    /// The command line of the graph builder. `None` when the profile has no `[builder]`.
    pub builder: Option<String>,
    /// The managed folders, from the root of the repository.
    pub managed: Vec<String>,
    /// The lists of the top level that a `not_in` or `in` test names, joined across the files.
    pub lists: BTreeMap<String, Vec<String>>,
    /// The component sides that the kinds declare.
    pub sides: BTreeSet<String>,
    /// In the order of `files`, and within one file as declared.
    pub kinds: Vec<Kind>,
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

    /// Whether a file stands in a managed folder, where a broken rule stops the merge.
    pub fn manages(&self, path: &str) -> bool {
        self.managed.iter().any(|folder| covers(folder, path))
    }
}

#[derive(Debug)]
pub struct Kind {
    pub name: String,
    pub role: String,
    pub path_patterns: Vec<String>,
    /// Whether `match` also, or only, asks something of the code.
    pub matched_by_code: bool,
    /// The interfaces through which start-up finds the units without naming them.
    pub discovered_through: Vec<String>,
    /// The component side of a link end that comes from a unit of this kind.
    pub side: Option<String>,
    /// Whether a unit is reached through the type argument of its interface, and not through it.
    pub reached_through_type_argument: bool,
    /// Whether the kind's apparatus decides what a test observes, so reviews watch it.
    pub measuring: bool,
    /// Whether the units of this kind are the database schema.
    pub schema: bool,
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

#[derive(Debug)]
pub struct Selector {
    pub kind: Option<String>,
    pub role: Option<String>,
    pub path: Option<String>,
}

/// Where the guides of a rule stand. All empty means the whole area of the structure profile.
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
    /// The structure profile or the concern file that holds the entry.
    pub file: String,
    /// The line of `guarded_by`, or of the entry when it has none.
    pub line: u64,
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

#[derive(Debug)]
pub struct Reads {
    pub files: String,
    pub by: String,
    /// The structure profile or the concern file that holds the entry.
    pub file: String,
    pub line: u64,
}

/// The TOML type that the value of a key has.
#[derive(Clone, Copy)]
enum Shape {
    Text,
    /// One text or a list of texts.
    Texts,
    /// One text or a list of values of any type.
    Values,
    Integer,
    Number,
    Flag,
    /// The reader of the key checks its value.
    CheckedApart,
}

impl Shape {
    fn fits(self, value: &Value) -> bool {
        match self {
            Shape::Text => value.is_str(),
            Shape::Texts => match value {
                Value::String(_) => true,
                Value::Array(items) => items.iter().all(Value::is_str),
                _ => false,
            },
            Shape::Values => value.is_str() || value.is_array(),
            Shape::Integer => value.is_integer(),
            Shape::Number => value.is_integer() || value.is_float(),
            Shape::Flag => value.is_bool(),
            Shape::CheckedApart => true,
        }
    }

    fn words(self) -> &'static str {
        match self {
            Shape::Text => "text",
            Shape::Texts => "text or a list of text",
            Shape::Values => "text or a list",
            Shape::Integer => "a whole number",
            Shape::Number => "a number",
            Shape::Flag => "true or false",
            Shape::CheckedApart => "of its own type",
        }
    }
}

/// Where each kind name, rule id and fact name of one structure profile stands.
#[derive(Default)]
struct Declared {
    kinds: BTreeMap<String, String>,
    rules: BTreeMap<String, String>,
    facts: BTreeMap<String, String>,
    /// The keys of the `columns` of each declared fact, also of those with a faulty value form.
    fact_columns: BTreeMap<String, BTreeSet<String>>,
    /// The `managed` folders, which only the structure profile holds.
    managed: Vec<String>,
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

pub fn leaves_repository(written: &str) -> bool {
    written.starts_with('/') || written.split('/').any(|part| part == "..")
}

pub fn from_root(written: &str) -> String {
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
        builder: None,
        managed: Vec::new(),
        lists: BTreeMap::new(),
        sides: BTreeSet::new(),
        kinds: Vec::new(),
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
    refuse_unknown_facts_and_columns(&profile, &declared, errors);
    refuse_applies_to_of_nothing(&profile, &declared, errors);
    refuse_guards_of_no_rule(&profile, errors);
    profile
}

/// A wrong id would leave the finder unguarded, and it would never narrow. Judged after every file
/// of the profile is read, because a finder may name a rule of a later file.
fn refuse_guards_of_no_rule(profile: &StructureProfile, errors: &mut Vec<ReadingError>) {
    for need in &profile.needs {
        for id in &need.guarded_by {
            if !profile.rules.iter().any(|rule| rule.id == *id) {
                errors.push(ReadingError::new(
                    KIND,
                    &need.file,
                    need.line,
                    format!("the `[[need]]` entry `{}` names the rule `{id}` in `guarded_by`, and the structure profile has no such rule. Declare it with [[rule]] or correct its id", need.name),
                ));
            }
        }
    }
}

/// A rule that applies to nothing of the area has its guides in a group that no agent reads. Judged
/// after every file of the profile is read, because a rule may name a kind of a later file.
fn refuse_applies_to_of_nothing(
    profile: &StructureProfile,
    declared: &Declared,
    errors: &mut Vec<ReadingError>,
) {
    for rule in &profile.rules {
        let mut refuse = |message: String| {
            errors.push(ReadingError::new(KIND, &rule.file, rule.line, message));
        };
        let applies_to = &rule.applies_to;
        for kind in applies_to
            .kinds
            .iter()
            .filter(|kind| !declared.kinds.contains_key(*kind))
        {
            refuse(format!(
                "the rule `{}` names the kind `{kind}` in `applies_to`, and the structure profile has no such kind. Declare it with [[kind]] or correct its name",
                rule.id
            ));
        }
        for role in applies_to
            .roles
            .iter()
            .filter(|role| !ROLES.contains(&role.as_str()))
        {
            refuse(format!(
                "the rule `{}` names the role `{role}` in `applies_to`, and the roles are {}",
                rule.id,
                ROLES.join(", ")
            ));
        }
        for folder in applies_to
            .folders
            .iter()
            .filter(|folder| !is_managed(folder, &declared.managed))
        {
            refuse(format!(
                "the rule `{}` names the folder `{folder}` in `applies_to`, and it is not a managed folder. Name a folder of `managed` or one inside it, or add the folder to `managed`",
                rule.id
            ));
        }
    }
}

/// A folder inside a managed folder is managed. It need not exist, because a rule may guide the
/// first file of a folder.
fn is_managed(folder: &str, managed: &[String]) -> bool {
    if leaves_repository(folder) {
        return false;
    }
    let folder = from_root(folder);
    managed
        .iter()
        .any(|managed| covers(&from_root(managed), &folder))
}

/// Judged after every file of the profile is read, because a rule may name a fact that a later
/// file declares.
fn refuse_unknown_facts_and_columns(
    profile: &StructureProfile,
    declared: &Declared,
    errors: &mut Vec<ReadingError>,
) {
    for rule in &profile.rules {
        let Some(Verdict {
            form:
                Form::Fact {
                    name,
                    conditions,
                    column,
                    ..
                },
            ..
        }) = &rule.verdict
        else {
            continue;
        };
        let mut refuse = |message: String| {
            errors.push(ReadingError::new(KIND, &rule.file, rule.line, message));
        };
        let Some(columns) = columns_of_fact(name, declared) else {
            let built_in = BUILT_IN_FACTS.map(|(fact, _)| fact);
            refuse(format!(
                "the rule `{}` is over the fact `{name}`, which the structure profile does not declare and the core does not build in. Declare it with [[fact]] or correct its name; the built-in facts are {}",
                rule.id,
                quoted(&built_in)
            ));
            continue;
        };
        let named: BTreeSet<&str> = conditions
            .iter()
            .flat_map(|table| table.keys())
            .chain(column)
            .map(String::as_str)
            .collect();
        for absent in named.into_iter().filter(|name| !columns.contains(name)) {
            refuse(format!(
                "the rule `{}` names the column `{absent}`, which the fact `{name}` does not have. Its columns are {}",
                rule.id,
                quoted(&columns)
            ));
        }
    }
}

/// `None` for a fact that is neither built in nor declared.
fn columns_of_fact<'a>(name: &str, declared: &'a Declared) -> Option<Vec<&'a str>> {
    if let Some((_, columns)) = BUILT_IN_FACTS.iter().find(|(fact, _)| *fact == name) {
        return Some(columns.to_vec());
    }
    let written = declared.fact_columns.get(name)?;
    let mut columns: Vec<&str> = written.iter().map(String::as_str).collect();
    columns.extend(
        DECLARED_FACT_COLUMNS
            .into_iter()
            .filter(|column| !written.contains(*column)),
    );
    Some(columns)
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

        let link_kinds = self.link_kinds(table);
        let extension_points = self.texts(table, Place::Top, "extension_points", false);
        for (name, list) in [
            ("link_kinds", link_kinds),
            ("extension_points", extension_points),
        ] {
            profile
                .lists
                .entry(name.to_string())
                .or_default()
                .extend(list);
        }
        for (index, entry) in self.entries(table, "kind") {
            self.structure_kind(entry, index, profile, declared, path);
        }
        for (index, entry) in self.entries(table, "rule") {
            self.structure_rule(entry, index, profile, declared, path);
        }
        for (index, entry) in self.entries(table, "need") {
            profile.needs.push(self.need_finder(entry, index, path));
        }
        for (index, entry) in self.entries(table, "fact") {
            profile
                .facts
                .push(self.declared_fact(entry, index, declared, path));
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
        declared.managed = self.texts(table, Place::Top, "managed", false);
        profile.managed = declared
            .managed
            .iter()
            .map(|folder| from_root(folder))
            .collect();
        profile.builder = self.builder(table);
        self.texts(table, Place::Top, "include", false)
    }

    fn link_kinds(&mut self, table: &Table) -> Vec<String> {
        let kinds = self.texts(table, Place::Top, "link_kinds", false);
        for kind in &kinds {
            if CORE_LINK_KINDS.contains(&kind.as_str()) {
                let message = format!("`link_kinds` lists `{kind}`, a link kind that Azimuth itself has. Remove it from the list");
                self.error(Place::Top, Some("link_kinds"), message);
            }
        }
        kinds
    }

    /// The command of the graph builder that the profile names.
    fn builder(&mut self, table: &Table) -> Option<String> {
        match table.get("builder") {
            None => None,
            Some(Value::Table(builder)) => {
                Some(self.text(builder, Place::Table("builder"), "command"))
            }
            Some(_) => {
                self.error(
                    Place::Top,
                    Some("builder"),
                    "`builder` must be a table, written [builder]".to_string(),
                );
                None
            }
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
        let side = self.optional_text(table, place, "side");
        profile.sides.extend(side.clone());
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
        match table.get("schema") {
            None | Some(Value::Boolean(false)) => {}
            Some(Value::Boolean(true)) => {
                if !role.is_empty() && role != SCHEMA_ROLE {
                    let message = format!("the kind `{name}` has `schema = true` and the role `{role}`. Only a kind of the role {SCHEMA_ROLE} may declare the database schema");
                    self.error(place, Some("schema"), message);
                }
            }
            Some(_) => self.error(
                place,
                Some("schema"),
                format!("`schema` of the kind `{name}` must be true or false"),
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
        let matched = table.get("match").and_then(Value::as_table);
        profile.kinds.push(Kind {
            name: name.clone(),
            role,
            path_patterns: texts_of(matched.and_then(|matched| matched.get("path"))),
            matched_by_code: matched.is_some_and(|matched| matched.keys().any(|key| key != "path")),
            discovered_through: texts_of(table.get("discovered_through")),
            side,
            reached_through_type_argument: table.contains_key("reached_with"),
            measuring: flag_of(table, "measuring"),
            schema: flag_of(table, "schema"),
        });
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
            for key in ["author_guide", "reviewer_guide"] {
                self.check_shape(table, place, key, Shape::Text);
            }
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
            applies_to: self.applies_to(table, place),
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
            let described = format!("`{key}` of {}", self.describe(place));
            self.check_keys(verdict, place, Some(key), &described, &VERDICT_TABLE_KEYS);
            match (verdict.get("reference"), verdict.contains_key("fact")) {
                (Some(_), true) => {
                    let message = format!("`{key}` of the rule `{id}` holds `reference` and `fact`, and a verdict has one form; keep one");
                    self.error(place, Some(key), message);
                    return None;
                }
                (Some(reference), false) => {
                    self.refuse_fact_form_keys(verdict, place, key, id);
                    return self.reference_form(reference, place, key);
                }
                (None, true) => {
                    let form = self.fact_form(verdict, place, key);
                    // A `fact` that is no text is reported for its type, and names no fact.
                    return verdict["fact"].is_str().then_some(form);
                }
                (None, false) => {}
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

    fn refuse_fact_form_keys(&mut self, verdict: &Table, place: Place, key: &str, id: &str) {
        for fact_key in FACT_FORM_KEYS {
            if verdict.contains_key(fact_key) {
                let message = format!("`{key}` of the rule `{id}` holds `reference` and `{fact_key}`, and `{fact_key}` is a key of the `fact` form; remove it");
                self.error(place, Some(key), message);
            }
        }
    }

    fn reference_form(&mut self, value: &Value, place: Place, line_key: &str) -> Option<Form> {
        let described = format!("`reference` of {}", self.describe(place));
        let Some(reference) = value.as_table() else {
            let message = format!("{described} must be a table with `from` and `to`");
            self.error(place, Some(line_key), message);
            return None;
        };
        self.check_keys(
            reference,
            place,
            Some(line_key),
            &described,
            &REFERENCE_KEYS,
        );
        Some(Form::Reference {
            from: self.selectors(reference, "from", place, line_key),
            to: self.selectors(reference, "to", place, line_key),
        })
    }

    fn selectors(
        &mut self,
        reference: &Table,
        end: &str,
        place: Place,
        line_key: &str,
    ) -> Vec<Selector> {
        let described = format!("`{end}` of {}", self.describe(place));
        let Some(written) = reference.get(end) else {
            let message = format!("`reference` of {} has no `{end}`", self.describe(place));
            self.error(place, Some(line_key), message);
            return Vec::new();
        };
        if !is_table_or_tables(written) {
            let message =
                format!("{described} must be a selection of units or a list of selections");
            self.error(place, Some(line_key), message);
        }
        let tables = tables_of(Some(written));
        for table in &tables {
            self.check_keys(table, place, Some(line_key), &described, &SELECTOR_KEYS);
        }
        tables
            .iter()
            .map(|table| Selector {
                kind: text_of(table, "kind"),
                role: text_of(table, "role"),
                path: text_of(table, "path"),
            })
            .collect()
    }

    fn fact_form(&mut self, verdict: &Table, place: Place, key: &str) -> Form {
        if key == "allowed" {
            for required in ["column", "values"] {
                if !verdict.contains_key(required) {
                    let message = format!(
                        "`allowed` over a fact in {} has no `{required}`",
                        self.describe(place)
                    );
                    self.error(place, Some(key), message);
                }
            }
        }
        if let Some(written) = verdict.get("where") {
            if !is_table_or_tables(written) {
                let message = format!(
                    "`where` in {} must be a list of tables that test columns",
                    self.describe(place)
                );
                self.error(place, Some(key), message);
            }
        }
        let conditions = tables_of(verdict.get("where"));
        for (column, test) in conditions.iter().flatten() {
            if let Some(test) = test.as_table() {
                let described = format!(
                    "the test of `{column}` in `where` of {}",
                    self.describe(place)
                );
                self.check_keys(test, place, Some(key), &described, &COLUMN_TEST_KEYS);
                self.refuse_second_test(test, place, key, &described);
            }
        }
        Form::Fact {
            name: text_of(verdict, "fact").unwrap_or_default(),
            in_roles: texts_of(verdict.get("in_roles")),
            conditions,
            column: text_of(verdict, "column"),
            values: texts_of(verdict.get("values")),
        }
    }

    fn refuse_second_test(&mut self, test: &Table, place: Place, line_key: &str, described: &str) {
        let written: Vec<&str> = COLUMN_TEST_KEYS
            .iter()
            .map(|(key, _)| *key)
            .filter(|key| test.contains_key(*key))
            .collect();
        let is_range = written.contains(&"above") && written.contains(&"below");
        if written.len() - usize::from(is_range) > 1 {
            let message = format!(
                "{described} has {}, and a column has one test in one table; keep one",
                quoted(&written)
            );
            self.error(place, Some(line_key), message);
        }
    }

    fn applies_to(&mut self, rule: &Table, place: Place) -> AppliesTo {
        let described = format!("`applies_to` of {}", self.describe(place));
        match rule.get("applies_to") {
            None => AppliesTo::default(),
            Some(Value::Table(table)) => {
                self.check_keys(
                    table,
                    place,
                    Some("applies_to"),
                    &described,
                    &APPLIES_TO_KEYS,
                );
                AppliesTo {
                    kinds: texts_of(table.get("kind")),
                    roles: texts_of(table.get("role")),
                    folders: texts_of(table.get("folder")),
                }
            }
            Some(_) => {
                let message = format!("{described} must be a table");
                self.error(place, Some("applies_to"), message);
                AppliesTo::default()
            }
        }
    }

    fn need_finder(&mut self, table: &Table, index: usize, path: &str) -> Need {
        let place = Place::Entry("need", index);
        self.check_entry(table, place, &NEED_KEYS);
        let name = self.text(table, place, "name");
        self.refuse_unlisted(table, place, "address", "an address", &ADDRESSES);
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
            file: path.to_string(),
            line: self.line_of(place, Some("guarded_by")),
        }
    }

    fn declared_fact(
        &mut self,
        table: &Table,
        index: usize,
        declared: &mut Declared,
        path: &str,
    ) -> Fact {
        let place = Place::Entry("fact", index);
        self.check_entry(table, place, &FACT_KEYS);
        let name = self.text(table, place, "name");
        if BUILT_IN_FACTS.iter().any(|(fact, _)| *fact == name) {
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
        if !name.is_empty() {
            let written = table.get("columns").and_then(Value::as_table);
            declared
                .fact_columns
                .entry(name.clone())
                .or_default()
                .extend(
                    written
                        .into_iter()
                        .flat_map(|columns| columns.keys().cloned()),
                );
            if let Some(first) = declared.facts.insert(name.clone(), path.to_string()) {
                let message = format!("two facts of one structure profile have the name `{name}`, in {first} and in {path}. A name is unique; rename one");
                self.error(place, Some("name"), message);
            }
        }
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
            let forms: Vec<&str> = item
                .keys()
                .map(String::as_str)
                .filter(|form| SELECTION_FORMS.contains(form))
                .collect();
            if forms.len() > 1 {
                let message = format!(
                    "a selection in `select` of {} holds {}, and a selection has one form; write one selection for each",
                    self.describe(place),
                    quoted(&forms)
                );
                self.error(place, Some("select"), message);
            }
            for (form, body) in item {
                selections.extend(self.selection(place, form, body));
            }
        }
        selections
    }

    fn selection(&mut self, place: Place, form: &str, body: &Value) -> Option<Selection> {
        let Some(keys) = selection_keys(form) else {
            let message = format!(
                "`select` in {} has the selection form `{form}`, and the forms of a selection are {}",
                self.describe(place),
                quoted(&SELECTION_FORMS)
            );
            self.error(place, Some("select"), message);
            return None;
        };
        let described = format!("`{form}` in `select` of {}", self.describe(place));
        let Some(body) = body.as_table() else {
            let message = format!("{described} must be a table");
            self.error(place, Some("select"), message);
            return None;
        };
        self.check_keys(body, place, Some("select"), &described, keys.known);
        if let Some(key) = keys.required.filter(|key| !body.contains_key(*key)) {
            let message = format!("{described} has no `{key}`");
            self.error(place, Some("select"), message);
        }
        selection_of(form, body)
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
                        Err(fault) => {
                            let described =
                                format!("the column `{column}` in {}", self.describe(place));
                            let message = match fault {
                                ValueFault::Unlisted(written) => format!(
                                    "{described} has the value form `{written}`, and the value forms are {}, `argument_form:<n>`, `argument_text:<n>`, `type_argument:<n>`, `first_of`, `call_on` and `declared_at`",
                                    quoted(&PLAIN_VALUE_FORMS)
                                ),
                                ValueFault::WrongType(key, shape) => {
                                    format!("`{key}` of {described} must be {shape}")
                                }
                                ValueFault::SecondForm(forms) => format!(
                                    "{described} has {}, and a column has one value form; keep one",
                                    quoted(&forms)
                                ),
                                ValueFault::NoCallOn => {
                                    format!("{described} has `reads` and no `call_on`")
                                }
                                ValueFault::UnknownKeys(keys, known) => {
                                    for key in keys {
                                        self.unknown_key(
                                            place, "columns", &key, &described, known,
                                        );
                                    }
                                    continue;
                                }
                            };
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
        self.check_entry(table, place, &RESOURCE_KEYS);
        let kind = self.text(table, place, "kind");
        let edge = self.text(table, place, "edge");
        if !edge.is_empty() {
            self.refuse_unlisted(table, place, "edge", "an edge", &EDGES);
        }
        let over_code = table.contains_key("select");
        let over_files = table.contains_key("files");
        if over_code == over_files {
            let held = if over_code {
                "both `select` and `files`"
            } else {
                "neither `select` nor `files`"
            };
            let message = format!(
                "{} has {held}. A resource finder has exactly one of them",
                self.describe(place)
            );
            self.error(place, None, message);
        }
        let select = self.selections(table, place);
        let name = if over_code {
            Some(self.text(table, place, "name"))
        } else {
            self.check_shape(table, place, "name", Shape::Text);
            None
        };
        let keys = if over_files {
            Some(self.text(table, place, "keys"))
        } else {
            self.check_shape(table, place, "keys", Shape::Text);
            None
        };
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
        self.check_entry(table, place, &READS_KEYS);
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

    fn check_entry(&mut self, table: &Table, place: Place, keys: &[(&str, Shape)]) {
        let described = self.describe(place);
        self.check_keys(table, place, None, &described, keys);
    }

    /// Refuses the keys of a table that are not among `keys`, and a value of another type than its
    /// key takes. `line_key` is the key of the entry that holds a nested table, on whose line the
    /// errors stand.
    fn check_keys(
        &mut self,
        table: &Table,
        place: Place,
        line_key: Option<&str>,
        described: &str,
        keys: &[(&str, Shape)],
    ) {
        for (key, value) in table {
            let line = line_key.unwrap_or(key);
            match keys.iter().find(|(known, _)| known == key) {
                Some((_, shape)) => {
                    if !shape.fits(value) {
                        let message = format!("`{key}` in {described} must be {}", shape.words());
                        self.error(place, Some(line), message);
                    }
                }
                None => {
                    let known: Vec<&str> = keys.iter().map(|(known, _)| *known).collect();
                    self.unknown_key(place, line, key, described, &known);
                }
            }
        }
    }

    fn check_shape(&mut self, table: &Table, place: Place, key: &str, shape: Shape) {
        if table.get(key).is_some_and(|value| !shape.fits(value)) {
            let message = format!(
                "`{key}` in {} must be {}",
                self.describe(place),
                shape.words()
            );
            self.error(place, Some(key), message);
        }
    }

    /// Leaves a value that is no text to the check of its type.
    fn refuse_unlisted(
        &mut self,
        table: &Table,
        place: Place,
        key: &str,
        noun: &str,
        listed: &[&str],
    ) {
        let Some(written) = table.get(key).and_then(Value::as_str) else {
            return;
        };
        if !listed.contains(&written) {
            let message = format!(
                "`{key}` in {} is `{written}`, and {noun} is one of {}",
                self.describe(place),
                quoted(listed)
            );
            self.error(place, Some(key), message);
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

fn is_table_or_tables(value: &Value) -> bool {
    match value {
        Value::Table(_) => true,
        Value::Array(items) => items.iter().all(Value::is_table),
        _ => false,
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

struct SelectionKeys {
    known: &'static [(&'static str, Shape)],
    required: Option<&'static str>,
}

/// `None` for a form that a selection does not have.
fn selection_keys(form: &str) -> Option<SelectionKeys> {
    let (known, required): (&'static [_], _) = match form {
        "call" => (
            &[
                ("receiver", Shape::Texts),
                ("receiver_not", Shape::Texts),
                ("method", Shape::Texts),
            ],
            None,
        ),
        "creation" => (&[("type", Shape::Texts)], Some("type")),
        "declaration" => (&[("implements", Shape::Texts)], Some("implements")),
        "argument" => (
            &[
                ("type", Shape::Texts),
                ("callee_outside_repository", Shape::Flag),
            ],
            Some("type"),
        ),
        "statements" => (
            &[("in_method", Shape::Text), ("in_role", Shape::Text)],
            Some("in_method"),
        ),
        "members" => (
            &[
                ("of_type_named", Shape::Text),
                ("nested_in_kind", Shape::Text),
            ],
            Some("of_type_named"),
        ),
        _ => return None,
    };
    Some(SelectionKeys { known, required })
}

fn selection_of(form: &str, body: &Table) -> Option<Selection> {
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

/// Why what stands in the place of a value form is none.
enum ValueFault {
    Unlisted(String),
    /// A key of a value form, and the type its value has.
    WrongType(&'static str, &'static str),
    NoCallOn,
    /// The keys of the two or more value forms of one table.
    SecondForm(Vec<&'static str>),
    /// The keys that the value form of the table does not take, and those it takes.
    UnknownKeys(Vec<String>, &'static [&'static str]),
}

fn value_form(value: &Value) -> Result<ValueForm, ValueFault> {
    let table = match value {
        Value::String(word) if is_named_value_form(word) => {
            return Ok(ValueForm::Named(word.clone()))
        }
        Value::String(word) => return Err(ValueFault::Unlisted(word.clone())),
        Value::Table(table) => table,
        other => return Err(ValueFault::Unlisted(other.to_string())),
    };
    let forms: Vec<&str> = VALUE_FORM_TABLE_KEYS
        .into_iter()
        .filter(|key| table.contains_key(*key))
        .collect();
    if forms.len() > 1 {
        return Err(ValueFault::SecondForm(forms));
    }
    if let Some(&form) = forms.first() {
        let known: &'static [&'static str] = match form {
            "call_on" => &["call_on", "reads"],
            "first_of" => &["first_of"],
            _ => &["declared_at"],
        };
        let unknown: Vec<String> = table
            .keys()
            .filter(|key| !known.contains(&key.as_str()))
            .cloned()
            .collect();
        if !unknown.is_empty() {
            return Err(ValueFault::UnknownKeys(unknown, known));
        }
    }
    if let Some(choices) = table.get("first_of") {
        let choices = choices
            .as_array()
            .ok_or(ValueFault::WrongType("first_of", "a list of value forms"))?;
        return choices
            .iter()
            .map(value_form)
            .collect::<Result<_, _>>()
            .map(ValueForm::FirstOf);
    }
    if let Some(on) = table.get("call_on") {
        let on = on
            .as_str()
            .ok_or(ValueFault::WrongType("call_on", Shape::Text.words()))?;
        let reads = table.get("reads");
        if reads.is_some_and(|reads| !Shape::Texts.fits(reads)) {
            return Err(ValueFault::WrongType("reads", Shape::Texts.words()));
        }
        return Ok(ValueForm::CallOn {
            on: on.to_string(),
            reads: texts_of(reads),
        });
    }
    if let Some(column) = table.get("declared_at") {
        return column
            .as_str()
            .map(|column| ValueForm::DeclaredAt(column.to_string()))
            .ok_or(ValueFault::WrongType("declared_at", Shape::Text.words()));
    }
    if table.contains_key("reads") {
        return Err(ValueFault::NoCallOn);
    }
    Err(ValueFault::Unlisted(
        table.keys().cloned().collect::<Vec<_>>().join(", "),
    ))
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
