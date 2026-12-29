//! One pass over the code of an area, as one `graph-1` document.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use serde_json::{json, Map, Value};

use crate::cache::{self, Inputs};
use crate::calls::Calls;
use crate::cargo::{self, Cfg, Mounts};
use crate::index::{self, Part, Position};
use crate::needs::{self, Needs};
use crate::profile::Profile;
use crate::source::{self, holds, Range};
use crate::units::{Code, Unit, Units};
use crate::{facts, resources, routes, Options, VERSION};

pub fn document(options: &Options) -> Result<Value, String> {
    let builder = |rust_analyzer: Option<String>| {
        let mut builder = json!({ "name": "azimuth-graph-rust", "version": VERSION });
        if let Some(version) = rust_analyzer {
            builder["rust_analyzer"] = json!(version);
        }
        builder
    };
    let reason = match cache::stored(options) {
        Ok(document) => {
            eprintln!("stored document");
            return Ok(document);
        }
        Err(reason) => reason,
    };
    eprintln!("full pass: {reason}");
    let root = &options.root;
    let mut inputs = Inputs::default();
    for file in [
        "azimuth/repository.toml",
        "rust-toolchain.toml",
        "rust-toolchain",
        ".cargo/config.toml",
        ".cargo/config",
    ] {
        inputs.add(root, file);
    }
    for profile in &options.profiles {
        inputs.add(root, profile);
    }
    let profile = Profile::read(options)?;
    if !profile.errors.is_empty() {
        return Ok(
            json!({ "format": "graph-1", "builder": builder(None), "errors": profile.errors }),
        );
    }
    let manifest = root
        .join(&profile.workspace)
        .canonicalize()
        .map_err(|error| format!("the workspace `{}`: {error}", profile.workspace))?;
    let folder = manifest.parent().unwrap_or(root);
    let scratch = options.cache.clone().unwrap_or_else(std::env::temp_dir);
    let version = index::version(root)?;
    let mut lines = |file: &str| {
        std::fs::read_to_string(root.join(file))
            .map(|text| text.lines().map(str::to_string).collect())
            .unwrap_or_default()
    };
    let packages = cargo::packages(root, &manifest)?;
    // After cargo has written the lock file, and before anything reads the code.
    let folders = std::iter::once(folder)
        .filter_map(|folder| cargo::relative(root, folder))
        .chain(packages.iter().map(|package| {
            let folder = Path::new(&package.manifest).parent();
            folder.map_or_else(String::new, |folder| folder.to_string_lossy().into_owned())
        }))
        .collect();
    inputs.add_folders(root, folders);
    let sources = source::read(root, &packages, &Cfg::read(root)?);
    for (file, source) in &sources.files {
        inputs.add(root, file);
        for (_, included, _) in &source.includes {
            inputs.add(root, included);
        }
        for absent in &source.absent_includes {
            inputs.add(root, absent);
        }
    }
    let index = index::read(root, folder, &scratch, &mut lines)?;
    let mounts = Mounts::read(options)?;
    let code = Code {
        kinds: &profile.kinds,
        packages: &packages,
        sources: &sources,
        index: &index,
        mounts: &mounts,
    };
    let mut units = code.claim();
    let settings = resources::read_files(&code, &mut units, &profile.resources, &mut inputs);
    let graph = Graph::new(&code, &units);

    let mut unreadable: BTreeMap<String, String> = sources
        .files
        .iter()
        .filter(|(file, _)| mounts.in_area(file))
        .filter_map(|(file, source)| Some((file.clone(), source.failure.clone()?)))
        .collect();
    for (file, source) in sources
        .files
        .iter()
        .filter(|(file, _)| mounts.in_area(file))
    {
        if let Some(used) = source
            .macros
            .iter()
            .find(|used| source.reads(used.at) && index.symbol_at(file, used.name_at).is_none())
        {
            unreadable.entry(file.clone()).or_insert_with(|| {
                format!(
                    "rust-analyzer did not expand the macro at line {}",
                    used.at.0
                )
            });
        }
    }
    let mut calls = Calls::default();
    for file in sources.files.keys() {
        let parsed = std::fs::read_to_string(root.join(file))
            .ok()
            .and_then(|text| syn::parse_file(&text).ok());
        if let Some(parsed) = parsed {
            calls.read(&code, file, &parsed, profile.axum);
        }
    }
    let built = |file: &String, at: Position| {
        let source = sources.files.get(file);
        source.is_some_and(|source| source.reads(at))
    };
    calls.routes.retain(|route| built(&route.file, route.at));
    calls
        .includes
        .retain(|include| built(&include.file, include.at));
    let routes = routes::read(&graph, &calls);
    let needs = needs::read(&code, &units, &calls, &profile.needs);
    let references = graph.references(&routes.registering, &mut unreadable);
    let resources = resources::read(&code, &units, &profile.resources, settings.rows);
    unreadable.extend(settings.unreadable);
    let unread: Vec<Value> = needs
        .unread
        .iter()
        .map(|unread| unread.json.clone())
        .chain(routes.unread.iter().filter_map(|(file, at, reason)| {
            let unit = graph.holding(file, *at)?;
            Some(json!({ "unit": unit, "file": file, "line": at.0, "reason": reason }))
        }))
        .chain(resources.unread)
        .collect();
    let mut facts = facts::read(&code, &units, &profile.facts);
    if !profile.resources.is_empty() {
        facts["resource"] = Value::Array(resources.rows);
    }

    let document = json!({
        "format": "graph-1",
        "builder": builder(Some(version)),
        "units": graph.units(),
        "unclaimed": units.unclaimed,
        "unreadable": unreadable
            .into_iter()
            .map(|(file, reason)| json!({ "file": file, "reason": reason }))
            .collect::<Vec<_>>(),
        "references": references,
        "implementations": graph.implementations(),
        "needs": needs.needs.iter().map(|need| &need.json).collect::<Vec<_>>(),
        "offers": routes.offers,
        "unread": unread,
        "tests": graph.tests(&needs),
        "facts": facts,
    });
    cache::store(options, &inputs, &document)?;
    Ok(document)
}

/// Where a name leads.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum To {
    Unit(String),
    /// A place in a file of the repository outside the area.
    Place(String, usize),
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Target {
    to: To,
    member: Option<String>,
}

impl Target {
    fn json(&self) -> Map<String, Value> {
        let mut json = Map::new();
        match &self.to {
            To::Unit(name) => {
                json.insert("to".into(), json!(name));
            }
            To::Place(file, line) => {
                json.insert("to_file".into(), json!(file));
                json.insert("to_line".into(), json!(line));
            }
        }
        if let Some(member) = &self.member {
            json.insert("member".into(), json!(member));
        }
        json
    }
}

enum Resolved {
    Found {
        target: Target,
        unit: Option<usize>,
        declared: (String, Position),
    },
    /// Code outside the repository, a module, a local name or code that no unit holds.
    Nothing,
    /// Code of the repository whose place the index does not give.
    Unfound(String),
}

pub struct Graph<'a> {
    code: &'a Code<'a>,
    units: &'a Units,
    /// The definitions of types, by package and path.
    types: HashMap<(&'a str, Vec<&'a str>), &'a str>,
}

impl<'a> Graph<'a> {
    fn new(code: &'a Code<'a>, units: &'a Units) -> Graph<'a> {
        let types = code
            .index
            .definitions
            .keys()
            .filter_map(|text| {
                let symbol = code.index.symbol(text)?;
                let last = symbol.path.last()?;
                (last.1 == Part::Type).then(|| {
                    let path = symbol.path.iter().map(|(name, _)| name.as_str()).collect();
                    ((symbol.package.as_str(), path), text.as_str())
                })
            })
            .collect();
        Graph { code, units, types }
    }

    fn name(&self, unit: usize) -> &str {
        &self.units.all[unit].name
    }

    pub fn in_area(&self, file: &str) -> bool {
        self.code.mounts.in_area(file)
    }

    /// The unit that holds the code at a place.
    pub fn holding(&self, file: &str, at: Position) -> Option<&str> {
        self.units.holding(file, at).map(|unit| self.name(unit))
    }

    /// The unit of the area that declares what the name at a place stands for.
    pub fn declaring(&self, file: &str, at: Position) -> Option<&str> {
        let symbol = self.code.index.symbol_at(file, at)?;
        match self.resolve(file, symbol) {
            Resolved::Found { unit, .. } => unit.map(|unit| self.name(unit)),
            _ => None,
        }
    }

    /// The definition that the name in `from` means. A library and a binary of one package can
    /// declare the same path.
    fn definition(&self, from: &str, symbol: &str) -> Option<(String, Position)> {
        let sources = self.code.sources;
        let targets = sources.files.get(from).map(|file| &file.targets);
        self.code
            .index
            .definitions
            .get(symbol)?
            .iter()
            .filter(|(file, at)| sources.files.get(file).is_none_or(|found| found.reads(*at)))
            .min_by_key(|(file, _)| {
                let own = sources.files.get(file).map(|found| &found.targets);
                let shared = own
                    .zip(targets)
                    .is_some_and(|(own, targets)| own.iter().any(|one| targets.contains(one)));
                let library = own.is_some_and(|own| own.iter().any(|one| sources.libraries[*one]));
                (file != from, !shared, !library)
            })
            .cloned()
    }

    /// The type that holds a field, or a method that a derive of the type gives.
    fn owner_definition(&self, from: &str, symbol: &str) -> Option<(String, Position)> {
        let found = self.code.index.symbol(symbol)?;
        let owner = found.owner()?;
        let path: Vec<&str> = owner.iter().map(String::as_str).collect();
        let held = *self.types.get(&(found.package.as_str(), path))?;
        let declared = self.definition(from, held)?;
        if let Some(implemented) = found.implemented_trait() {
            let derived = self
                .code
                .sources
                .files
                .get(&declared.0)
                .is_some_and(|file| {
                    file.types
                        .iter()
                        .any(|one| one.name_at == declared.1 && one.derives.contains(&implemented))
                });
            derived.then_some(declared)
        } else {
            (!found.path.iter().any(|(name, _)| name == "impl")).then_some(declared)
        }
    }

    fn resolve(&self, from: &str, text: &str) -> Resolved {
        let Some(symbol) = self.code.index.symbol(text) else {
            return Resolved::Nothing;
        };
        // The header of the block names the type that `Self` stands for.
        if symbol.is_module() || symbol.is_impl() || self.code.package_of(symbol).is_none() {
            return Resolved::Nothing;
        }
        let Some(declared) = self
            .definition(from, text)
            .or_else(|| self.owner_definition(from, text))
        else {
            return Resolved::Unfound(self.code.path_of(symbol));
        };
        let member = symbol.member().map(str::to_string);
        if !self.code.mounts.in_area(&declared.0) {
            return Resolved::Found {
                target: Target {
                    to: To::Place(declared.0.clone(), declared.1 .0),
                    member,
                },
                unit: None,
                declared,
            };
        }
        match self.units.holding(&declared.0, declared.1) {
            Some(unit) => Resolved::Found {
                target: Target {
                    to: To::Unit(self.name(unit).to_string()),
                    member,
                },
                unit: Some(unit),
                declared,
            },
            None => Resolved::Nothing,
        }
    }

    fn units(&self) -> Vec<Value> {
        let mut order: Vec<usize> = (0..self.units.all.len()).collect();
        order.sort_by_key(|at| (self.units.all[*at].kind, self.name(*at)));
        order
            .into_iter()
            .map(|at| self.unit(at, &self.units.all[at]))
            .collect()
    }

    fn unit(&self, at: usize, unit: &Unit) -> Value {
        let kind = &self.code.kinds[unit.kind];
        let mut json = json!({
            "name": unit.name,
            "kind": kind.name,
            "role": kind.role,
            "files": unit
                .files
                .iter()
                .map(|(file, (first, last))| json!({ "file": file, "first_line": first, "last_line": last }))
                .collect::<Vec<_>>(),
        });
        if !kind.reached_with {
            return json;
        }
        let mut names = BTreeSet::new();
        let mut places = BTreeSet::new();
        for (file, argument) in self.code.reached_with(self.units, at) {
            let Some(symbol) = self.code.index.symbol_at(file, argument) else {
                continue;
            };
            match self.resolve(file, symbol) {
                Resolved::Found { target, .. } => match target.to {
                    To::Unit(name) => {
                        names.insert(name);
                    }
                    To::Place(file, line) => {
                        places.insert((file, line));
                    }
                },
                Resolved::Nothing | Resolved::Unfound(_) => {}
            }
        }
        let reached: Vec<Value> = names
            .into_iter()
            .map(Value::String)
            .chain(
                places
                    .into_iter()
                    .map(|(file, line)| json!({ "file": file, "line": line })),
            )
            .collect();
        if !reached.is_empty() {
            json["reached_with"] = Value::Array(reached);
        }
        json
    }

    fn references(
        &self,
        registering: &HashSet<(String, Position)>,
        unreadable: &mut BTreeMap<String, String>,
    ) -> Vec<Value> {
        let mut found: BTreeMap<(usize, Target, bool), (String, usize)> = BTreeMap::new();
        for (file, occurrences) in &self.code.index.files {
            let Some(source) = self.code.sources.files.get(file) else {
                continue;
            };
            if !self.code.mounts.in_area(file) {
                continue;
            }
            for occurrence in occurrences {
                if occurrence.definition || !source.reads(occurrence.at) {
                    continue;
                }
                match self.resolve(file, &occurrence.symbol) {
                    Resolved::Found { target, unit, .. } => {
                        let Some(from) = self.units.holding(file, occurrence.at) else {
                            continue;
                        };
                        if unit != Some(from) {
                            let registers = registering.contains(&(file.clone(), occurrence.at));
                            found
                                .entry((from, target, registers))
                                .or_insert((file.clone(), occurrence.at.0));
                        }
                    }
                    Resolved::Unfound(path) => {
                        unreadable.entry(file.clone()).or_insert_with(|| {
                            format!(
                                "rust-analyzer gives no place for `{path}`, named at line {}",
                                occurrence.at.0
                            )
                        });
                    }
                    Resolved::Nothing => {}
                }
            }
        }
        found
            .into_iter()
            .map(|((from, target, registers), (file, line))| {
                let mut json = target.json();
                if registers {
                    json.insert("registers".into(), json!(true));
                }
                json.insert("from".into(), json!(self.name(from)));
                json.insert("file".into(), json!(file));
                json.insert("line".into(), json!(line));
                Value::Object(json)
            })
            .collect()
    }

    fn implementations(&self) -> Vec<Value> {
        let discovered: BTreeSet<&String> = self
            .code
            .kinds
            .iter()
            .flat_map(|kind| &kind.discovered_through)
            .collect();
        let mut found: BTreeMap<(usize, String), (BTreeSet<String>, Value)> = BTreeMap::new();
        for (file, source) in &self.code.sources.files {
            if !self.code.mounts.in_area(file) {
                continue;
            }
            for block in &source.impls {
                let Some((named, text)) = block
                    .implemented
                    .as_ref()
                    .and_then(|named| Some((named, self.code.index.symbol_at(file, named.at)?)))
                else {
                    continue;
                };
                let (Some(symbol), Some(unit)) = (
                    self.code.index.symbol(text),
                    self.units.holding(file, block.range.0),
                ) else {
                    continue;
                };
                let interface_type = self.code.path_of(symbol);
                let mut entry = json!({
                    "unit": self.name(unit),
                    "interface_type": interface_type,
                    "file": file,
                    "line": named.at.0,
                });
                let mut members: BTreeSet<String> = block.members.iter().cloned().collect();
                match self.resolve(file, text) {
                    Resolved::Found {
                        target,
                        unit: face,
                        declared,
                    } => {
                        if face == Some(unit) {
                            continue;
                        }
                        match target.to {
                            To::Unit(name) => entry["interface"] = json!(name),
                            To::Place(place, line) => {
                                entry["interface_file"] = json!(place);
                                entry["interface_line"] = json!(line);
                            }
                        }
                        self.add_callers(&declared, text, &mut members);
                    }
                    _ if discovered.contains(&interface_type) => {}
                    _ => continue,
                }
                if members.is_empty() {
                    continue;
                }
                found
                    .entry((unit, interface_type))
                    .or_insert_with(|| (BTreeSet::new(), entry))
                    .0
                    .extend(members);
            }
        }
        found
            .into_values()
            .map(|(members, mut entry)| {
                entry["members"] = json!(members);
                entry
            })
            .collect()
    }

    /// A default method of the trait that calls a given one leads to the implementation too.
    fn add_callers(
        &self,
        declared: &(String, Position),
        of_trait: &str,
        members: &mut BTreeSet<String>,
    ) {
        let (file, at) = declared;
        let Some(source) = self.code.sources.files.get(file) else {
            return;
        };
        let Some(occurrences) = self.code.index.files.get(file) else {
            return;
        };
        loop {
            let grown: Vec<String> = source
                .trait_methods
                .iter()
                .filter(|method| method.trait_at == *at && !members.contains(&method.name))
                .filter(|method| {
                    method.body.is_some_and(|body| {
                        occurrences.iter().any(|occurrence| {
                            holds(&body, occurrence.at)
                                && occurrence
                                    .symbol
                                    .strip_prefix(of_trait)
                                    .and_then(|rest| rest.strip_suffix("()."))
                                    .is_some_and(|called| members.contains(called))
                        })
                    })
                })
                .map(|method| method.name.clone())
                .collect();
            if grown.is_empty() {
                return;
            }
            members.extend(grown);
        }
    }

    fn is_test(&self, file: &str, function: &source::Function) -> bool {
        function.attributes.iter().any(|attribute| {
            attribute.written.rsplit("::").next() == Some("test")
                || self
                    .code
                    .index
                    .symbol_at(file, attribute.at)
                    .and_then(|symbol| self.code.index.symbol(symbol))
                    .is_some_and(|symbol| symbol.name() == "test")
        })
    }

    fn tests(&self, needs: &Needs) -> Vec<Value> {
        let mut tests = Vec::new();
        for (file, source) in &self.code.sources.files {
            if !self.code.mounts.in_area(file) {
                continue;
            }
            for function in &source.functions {
                if !self.is_test(file, function) {
                    continue;
                }
                let Some(unit) = self.units.holding(file, function.name_at) else {
                    continue;
                };
                let (references, visited) = self.reached(file, function.range, unit);
                let (addresses, unread) = needs::within(needs, |file, at| {
                    visited
                        .iter()
                        .any(|(of, range)| of == file && holds(range, at))
                });
                tests.push(json!({
                    "unit": self.name(unit),
                    "file": file,
                    "first_line": function.range.0 .0,
                    "last_line": function.range.1 .0,
                    "references": references,
                    "needs": addresses,
                    "unread": unread,
                }));
            }
        }
        tests
    }

    /// What a test reaches, also through the functions of its unit that it calls, and the code
    /// that was read for it.
    fn reached(
        &self,
        file: &str,
        range: Range,
        own: usize,
    ) -> (Vec<Value>, BTreeSet<(String, Range)>) {
        let mut found = BTreeSet::new();
        let mut queue = vec![(file.to_string(), range)];
        let mut visited = BTreeSet::from([(file.to_string(), range)]);
        while let Some((file, range)) = queue.pop() {
            let (Some(source), Some(occurrences)) = (
                self.code.sources.files.get(&file),
                self.code.index.files.get(&file),
            ) else {
                continue;
            };
            for occurrence in occurrences {
                if occurrence.definition
                    || !holds(&range, occurrence.at)
                    || !source.reads(occurrence.at)
                {
                    continue;
                }
                let Resolved::Found {
                    target,
                    unit,
                    declared,
                } = self.resolve(&file, &occurrence.symbol)
                else {
                    continue;
                };
                if unit != Some(own) {
                    found.insert(target);
                    continue;
                }
                let called = self.code.sources.files.get(&declared.0).and_then(|file| {
                    file.functions
                        .iter()
                        .find(|function| function.name_at == declared.1)
                });
                if let Some(function) = called {
                    let next = (declared.0, function.range);
                    if visited.insert(next.clone()) {
                        queue.push(next);
                    }
                }
            }
        }
        let found = found
            .iter()
            .map(|target| Value::Object(target.json()))
            .collect();
        (found, visited)
    }
}
