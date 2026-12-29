//! The keys of the structure profile and its concern files that the builder reads. The core checks
//! their form; the builder refuses what only it can know it does not read.

use std::collections::BTreeSet;

use serde_json::{json, Value};
use toml::{Table, Value as Toml};

use crate::Options;

const BUILDER_KEYS: [&str; 3] = ["command", "workspace", "routes"];
const KIND_KEYS: [&str; 9] = [
    "name",
    "role",
    "match",
    "unit_name",
    "side",
    "measuring",
    "schema",
    "discovered_through",
    "reached_with",
];
const MATCH_KEYS: [&str; 4] = ["path", "implements", "fn_attribute", "cfg_test"];
const NEED_KEYS: [&str; 15] = [
    "name",
    "kind",
    "guarded_by",
    "receiver",
    "function",
    "base",
    "host",
    "methods",
    "from_side",
    "component",
    "verb",
    "address",
    "route_argument",
    "verb_argument",
    "verb_call",
];
const SELECTIONS: [&str; 3] = ["call", "creation", "declaration"];
const VALUE_FORMS: [&str; 5] = [
    "callee_name",
    "callee",
    "argument_form",
    "argument_text",
    "type_argument",
];

pub struct Kind {
    pub name: String,
    pub role: String,
    pub unit_name: String,
    pub paths: Vec<String>,
    pub implements: Vec<String>,
    pub fn_attributes: Vec<String>,
    pub cfg_test: bool,
    pub reached_with: bool,
    pub discovered_through: Vec<String>,
    pub side: Option<String>,
}

impl Kind {
    /// Whether the kind claims modules, rather than files or types.
    pub fn of_modules(&self) -> bool {
        self.cfg_test || !self.fn_attributes.is_empty()
    }

    pub fn of_types(&self) -> bool {
        !self.of_modules() && !self.implements.is_empty()
    }
}

pub struct Need {
    pub name: String,
    pub kind: String,
    pub receiver: Option<String>,
    pub function: Option<String>,
    pub base: Option<String>,
    pub host: Option<String>,
    pub methods: Vec<String>,
    pub from_side: Option<String>,
    pub component: Option<String>,
    pub verb: Option<String>,
    pub address: Option<String>,
    pub route_argument: usize,
    pub verb_argument: Option<usize>,
    pub verb_call: Option<String>,
}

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
}

pub struct Fact {
    pub name: String,
    pub select: Vec<Selection>,
    /// Each column with its value forms, of which the first that gives a value counts.
    pub columns: Vec<(String, Vec<String>)>,
}

const RESOURCE_KEYS: [&str; 7] = [
    "kind",
    "edge",
    "select",
    "name",
    "files",
    "keys",
    "separators",
];

pub struct Resource {
    pub kind: String,
    pub edge: String,
    pub found_in: FoundIn,
    /// The separators that make two spellings one name. The first one writes it.
    pub separators: Vec<String>,
}

pub enum FoundIn {
    /// The calls, creations or declarations whose value forms give the name.
    Code {
        select: Vec<Selection>,
        name: Vec<String>,
    },
    /// The keys of the files that a pattern matches.
    Files(String),
}

#[derive(Default)]
pub struct Profile {
    pub kinds: Vec<Kind>,
    pub facts: Vec<Fact>,
    pub needs: Vec<Need>,
    pub resources: Vec<Resource>,
    /// Whether the routes of axum are read as offers.
    pub axum: bool,
    pub workspace: String,
    pub errors: Vec<Value>,
}

impl Profile {
    pub fn read(options: &Options) -> Result<Profile, String> {
        let mut profile = Profile::default();
        for (at, path) in options.profiles.iter().enumerate() {
            let text = std::fs::read_to_string(options.root.join(path))
                .map_err(|error| format!("the file `{path}` cannot be read: {error}"))?;
            let table: Table = toml::from_str(&text)
                .map_err(|error| format!("the file `{path}` is no TOML: {error}"))?;
            let source = Source { path, text: &text };
            if at == 0 {
                profile.read_builder(&table, &source);
            }
            for kind in tables(&table, "kind") {
                profile.read_kind(kind, &source);
            }
            for need in tables(&table, "need") {
                profile.read_need(need, &source);
            }
            for fact in tables(&table, "fact") {
                profile.read_fact(fact, &source);
            }
            for resource in tables(&table, "resource") {
                profile.read_resource(resource, &source);
            }
        }
        Ok(profile)
    }

    fn error(&mut self, source: &Source, word: &str, message: String) {
        self.errors
            .push(json!({ "file": source.path, "line": source.line_of(word), "message": message }));
    }

    fn refuse(&mut self, table: &Table, known: &[&str], name: &str, source: &Source) {
        let read: Vec<String> = known.iter().map(|key| format!("`{key}`")).collect();
        for key in table.keys().filter(|key| !known.contains(&key.as_str())) {
            self.error(
                source,
                key,
                format!(
                    "unknown key `{key}` in `{name}`. The Rust graph builder reads {}",
                    read.join(", ")
                ),
            );
        }
    }

    fn read_builder(&mut self, table: &Table, source: &Source) {
        let empty = Table::new();
        let builder = table
            .get("builder")
            .and_then(Toml::as_table)
            .unwrap_or(&empty);
        self.refuse(builder, &BUILDER_KEYS, "[builder]", source);
        match builder.get("workspace").and_then(Toml::as_str) {
            Some(workspace) => self.workspace = workspace.to_string(),
            None => self.error(
                source,
                "[builder]",
                "`[builder]` has no `workspace`, which the Rust graph builder needs".to_string(),
            ),
        }
        self.axum = builder.get("routes").and_then(Toml::as_str) == Some("axum");
        if builder
            .get("routes")
            .is_some_and(|routes| routes.as_str() != Some("axum"))
        {
            self.error(source, "routes", "`routes` is `\"axum\"`".to_string());
        }
    }

    fn read_kind(&mut self, entry: &Table, source: &Source) {
        self.refuse(entry, &KIND_KEYS, "[[kind]]", source);
        let empty = Table::new();
        let found = entry
            .get("match")
            .and_then(Toml::as_table)
            .unwrap_or(&empty);
        self.refuse(found, &MATCH_KEYS, "match", source);
        self.kinds.push(Kind {
            name: text(entry, "name"),
            role: text(entry, "role"),
            unit_name: text(entry, "unit_name"),
            paths: texts(found.get("path")),
            implements: texts(found.get("implements")),
            fn_attributes: texts(found.get("fn_attribute")),
            cfg_test: found.get("cfg_test").and_then(Toml::as_bool) == Some(true),
            reached_with: entry.contains_key("reached_with"),
            discovered_through: texts(entry.get("discovered_through")),
            side: optional(entry, "side"),
        });
    }

    fn read_need(&mut self, entry: &Table, source: &Source) {
        self.refuse(entry, &NEED_KEYS, "[[need]]", source);
        let position = |key: &str| {
            entry
                .get(key)
                .and_then(Toml::as_integer)
                .and_then(|at| usize::try_from(at).ok())
        };
        self.needs.push(Need {
            name: text(entry, "name"),
            kind: optional(entry, "kind").unwrap_or_else(|| "route".to_string()),
            receiver: optional(entry, "receiver"),
            function: optional(entry, "function"),
            base: optional(entry, "base"),
            host: optional(entry, "host"),
            methods: texts(entry.get("methods")),
            from_side: optional(entry, "from_side"),
            component: optional(entry, "component"),
            verb: optional(entry, "verb"),
            address: optional(entry, "address"),
            route_argument: position("route_argument").unwrap_or(0),
            verb_argument: position("verb_argument"),
            verb_call: optional(entry, "verb_call"),
        });
    }

    fn read_fact(&mut self, entry: &Table, source: &Source) {
        let select = self.read_selections(entry, source);
        let mut columns = Vec::new();
        let mut unread = BTreeSet::new();
        for (name, value) in entry
            .get("columns")
            .and_then(Toml::as_table)
            .into_iter()
            .flatten()
        {
            columns.push((name.clone(), value_forms(value, &mut unread)));
        }
        self.refuse_value_forms(unread, source);
        self.facts.push(Fact {
            name: text(entry, "name"),
            select,
            columns,
        });
    }

    fn read_resource(&mut self, entry: &Table, source: &Source) {
        self.refuse(entry, &RESOURCE_KEYS, "[[resource]]", source);
        if let Some(keys) = optional(entry, "keys").filter(|keys| keys != "json") {
            self.error(
                source,
                &keys,
                format!("unknown value `{keys}` of `keys` in `[[resource]]`. The Rust graph builder reads `json`"),
            );
        }
        let found_in = match optional(entry, "files") {
            Some(files) => FoundIn::Files(files),
            None => {
                let mut unread = BTreeSet::new();
                let name = entry
                    .get("name")
                    .map(|value| value_forms(value, &mut unread))
                    .unwrap_or_default();
                self.refuse_value_forms(unread, source);
                FoundIn::Code {
                    select: self.read_selections(entry, source),
                    name,
                }
            }
        };
        self.resources.push(Resource {
            kind: text(entry, "kind"),
            edge: text(entry, "edge"),
            found_in,
            separators: texts(entry.get("separators")),
        });
    }

    fn read_selections(&mut self, entry: &Table, source: &Source) -> Vec<Selection> {
        let mut select = Vec::new();
        let empty = Table::new();
        for selection in entry
            .get("select")
            .and_then(Toml::as_array)
            .into_iter()
            .flatten()
            .filter_map(Toml::as_table)
        {
            for (form, value) in selection {
                let body = value.as_table().unwrap_or(&empty);
                select.push(match form.as_str() {
                    "call" => Selection::Call {
                        receiver: texts(body.get("receiver")),
                        receiver_not: texts(body.get("receiver_not")),
                        method: texts(body.get("method")),
                    },
                    "creation" => Selection::Creation {
                        types: texts(body.get("type")),
                    },
                    "declaration" => Selection::Declaration {
                        implements: texts(body.get("implements")),
                    },
                    _ => {
                        let read = SELECTIONS.join("`, `");
                        self.error(
                            source,
                            form,
                            format!("the selection `{form}` is not read by the Rust graph builder, which reads `{read}`"),
                        );
                        continue;
                    }
                });
            }
        }
        select
    }

    fn refuse_value_forms(&mut self, unread: BTreeSet<String>, source: &Source) {
        for form in unread {
            self.error(
                source,
                &form,
                format!("the value form `{form}` is not read by the Rust graph builder"),
            );
        }
    }
}

/// The value forms of a column or a name, and into `unread` what of them the builder does not read.
fn value_forms(value: &Toml, unread: &mut BTreeSet<String>) -> Vec<String> {
    let forms = match value.as_table() {
        Some(table) => {
            unread.extend(table.keys().filter(|key| *key != "first_of").cloned());
            texts(table.get("first_of"))
        }
        None => texts(Some(value)),
    };
    unread.extend(
        forms
            .iter()
            .map(|form| form.split(':').next().unwrap_or(form))
            .filter(|form| !VALUE_FORMS.contains(form))
            .map(str::to_string),
    );
    forms
}

struct Source<'a> {
    path: &'a str,
    text: &'a str,
}

impl Source<'_> {
    fn line_of(&self, word: &str) -> usize {
        self.text
            .lines()
            .position(|line| line.contains(word))
            .map_or(1, |at| at + 1)
    }
}

pub fn tables<'a>(table: &'a Table, key: &str) -> impl Iterator<Item = &'a Table> {
    table
        .get(key)
        .and_then(Toml::as_array)
        .into_iter()
        .flatten()
        .filter_map(Toml::as_table)
}

pub fn texts(value: Option<&Toml>) -> Vec<String> {
    match value {
        Some(Toml::String(one)) => vec![one.clone()],
        Some(Toml::Array(many)) => many
            .iter()
            .filter_map(Toml::as_str)
            .map(str::to_string)
            .collect(),
        _ => Vec::new(),
    }
}

fn text(table: &Table, key: &str) -> String {
    optional(table, key).unwrap_or_default()
}

fn optional(table: &Table, key: &str) -> Option<String> {
    table.get(key).and_then(Toml::as_str).map(str::to_string)
}
