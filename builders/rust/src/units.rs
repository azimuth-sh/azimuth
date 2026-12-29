//! The units: which code of the area each kind claims.

use std::collections::{BTreeMap, BTreeSet};

use crate::cargo::{Mounts, Package};
use crate::index::{Index, Position, Symbol};
use crate::paths::{self, Captures};
use crate::profile::Kind;
use crate::source::{holds, Attribute, Range, Sources};

pub struct Unit {
    pub kind: usize,
    pub name: String,
    /// The first and last line of the unit in each of its files.
    pub files: BTreeMap<String, (usize, usize)>,
}

impl Unit {
    pub fn add(&mut self, file: &str, first: usize, last: usize) {
        let lines = self.files.entry(file.to_string()).or_insert((first, last));
        lines.0 = lines.0.min(first);
        lines.1 = lines.1.max(last);
    }
}

#[derive(Default)]
pub struct Units {
    pub all: Vec<Unit>,
    pub unclaimed: BTreeSet<String>,
    modules: BTreeMap<String, Vec<(Range, usize)>>,
    types: BTreeMap<String, Vec<(Range, usize)>>,
    files: BTreeMap<String, usize>,
}

impl Units {
    /// The unit whose files hold a file that the parser does not read.
    pub fn of_file(&self, file: &str) -> Option<usize> {
        self.files.get(file).copied().or_else(|| {
            self.all
                .iter()
                .position(|unit| unit.files.contains_key(file))
        })
    }

    /// The unit that holds the code at a place of a file of the area.
    pub fn holding(&self, file: &str, at: Position) -> Option<usize> {
        let inside = |claimed: &BTreeMap<String, Vec<(Range, usize)>>| {
            claimed
                .get(file)?
                .iter()
                .find(|(range, _)| holds(range, at))
                .map(|(_, unit)| *unit)
        };
        inside(&self.modules)
            .or_else(|| inside(&self.types))
            .or_else(|| self.files.get(file).copied())
    }

    fn unit(&mut self, kind: usize, name: String) -> usize {
        let found = self
            .all
            .iter()
            .position(|unit| unit.kind == kind && unit.name == name);
        found.unwrap_or_else(|| {
            self.all.push(Unit {
                kind,
                name,
                files: BTreeMap::new(),
            });
            self.all.len() - 1
        })
    }
}

/// What the claiming of units reads.
pub struct Code<'a> {
    pub kinds: &'a [Kind],
    pub packages: &'a [Package],
    pub sources: &'a Sources,
    pub index: &'a Index,
    pub mounts: &'a Mounts,
}

impl Code<'_> {
    /// The path of an item with its crate, such as `api::payouts::Approval`.
    pub fn path_of(&self, symbol: &Symbol) -> String {
        let mut path = vec![self.crate_of(symbol)];
        path.extend(symbol.path.iter().map(|(name, _)| name.clone()));
        path.join("::")
    }

    pub fn crate_of(&self, symbol: &Symbol) -> String {
        self.package_of(symbol)
            .map_or_else(|| symbol.package.replace('-', "_"), Package::crate_name)
    }

    /// The package of the repository that declares the symbol.
    pub fn package_of(&self, symbol: &Symbol) -> Option<&Package> {
        self.packages
            .iter()
            .find(|package| package.name == symbol.package && package.version == symbol.version)
    }

    /// The path of the item that the name at a place stands for.
    pub fn path_at(&self, file: &str, at: Position) -> Option<String> {
        let symbol = self.index.symbol_at(file, at)?;
        Some(self.path_of(self.index.symbol(symbol)?))
    }

    fn matches_path(kind: &Kind, file: &str) -> Option<Captures> {
        if kind.paths.is_empty() {
            return Some(Captures::new());
        }
        kind.paths
            .iter()
            .find_map(|pattern| paths::matches(pattern, file))
    }

    fn matches_attribute(&self, kind: &Kind, file: &str, attribute: &Attribute) -> bool {
        kind.fn_attributes.iter().any(|wanted| {
            if *wanted == attribute.written {
                return true;
            }
            let Some(symbol) = self
                .index
                .symbol_at(file, attribute.at)
                .and_then(|symbol| self.index.symbol(symbol))
            else {
                return false;
            };
            let segments: Vec<&str> = wanted.split("::").collect();
            let builtin = matches!(symbol.package.as_str(), "core" | "std");
            segments.last() == Some(&symbol.name())
                && (self.path_of(symbol) == *wanted
                    || (segments.len() == 1 && builtin)
                    || (segments.len() > 1
                        && segments[0]
                            == symbol.package.replace('-', "_").trim_end_matches("_macros")))
        })
    }

    /// The type argument of an implemented trait in the lines of a unit.
    pub fn reached_with<'s>(&'s self, units: &Units, unit: usize) -> Vec<(&'s str, Position)> {
        let kind = &self.kinds[units.all[unit].kind];
        let mut found = Vec::new();
        for (file, source) in &self.sources.files {
            for block in &source.impls {
                let Some(implemented) = &block.implemented else {
                    continue;
                };
                if units.holding(file, block.range.0) != Some(unit)
                    || (!kind.implements.is_empty()
                        && !self
                            .path_at(file, implemented.at)
                            .is_some_and(|path| kind.implements.contains(&path)))
                {
                    continue;
                }
                if let Some(argument) = implemented.arguments.first() {
                    found.push((file.as_str(), *argument));
                }
            }
        }
        found
    }

    pub fn claim(&self) -> Units {
        let mut units = Units::default();
        let area = || {
            self.sources
                .files
                .iter()
                .filter(|(file, _)| self.mounts.in_area(file))
        };
        for (file, source) in area() {
            for module in &source.modules {
                if units.modules.get(file).is_some_and(|claimed| {
                    claimed
                        .iter()
                        .any(|(range, _)| holds(range, module.range.0))
                }) {
                    continue;
                }
                let claimed = self.kinds.iter().enumerate().find_map(|(at, kind)| {
                    let captures = Self::matches_path(kind, file)?;
                    if kind.of_modules() {
                        let gated = !kind.cfg_test || module.cfg_test;
                        let holds_function = kind.fn_attributes.is_empty()
                            || module
                                .attributes
                                .iter()
                                .any(|attribute| self.matches_attribute(kind, file, attribute));
                        return (gated && holds_function).then_some((at, captures));
                    }
                    (module.is_file && !kind.of_types()).then_some((at, captures))
                });
                let Some((kind, captures)) = claimed else {
                    continue;
                };
                let name = name(&self.kinds[kind], file, &captures, &module.path, "");
                let unit = units.unit(kind, name);
                let lines = (
                    module.range.0 .0,
                    module.range.1 .0 - usize::from(module.range.1 .1 == 0),
                );
                units.all[unit].add(file, lines.0, lines.1);
                if self.kinds[kind].of_modules() {
                    units
                        .modules
                        .entry(file.clone())
                        .or_default()
                        .push((module.range, unit));
                } else {
                    units.files.insert(file.clone(), unit);
                }
            }
        }

        let mut claimed_types: BTreeMap<&str, usize> = BTreeMap::new();
        for (file, source) in area() {
            for declared in &source.types {
                let Some(symbol) = self.index.symbol_at(file, declared.name_at) else {
                    continue;
                };
                if units.modules.get(file).is_some_and(|claimed| {
                    claimed
                        .iter()
                        .any(|(range, _)| holds(range, declared.name_at))
                }) {
                    continue;
                }
                let claimed = self.kinds.iter().enumerate().find_map(|(at, kind)| {
                    let captures = Self::matches_path(kind, file)?;
                    if kind.of_types() {
                        return self
                            .implements(symbol, &kind.implements)
                            .then_some((at, Some(captures)));
                    }
                    // A kind of files that comes first keeps the type in its file.
                    (!kind.of_modules()).then_some((at, None))
                });
                let Some((kind, Some(captures))) = claimed else {
                    continue;
                };
                let Some(path) = self.index.symbol(symbol).map(|found| self.path_of(found)) else {
                    continue;
                };
                let module = path.rsplit_once("::").map_or("", |(module, _)| module);
                let argument = self.argument_of(symbol, &self.kinds[kind].implements);
                let name = name(&self.kinds[kind], file, &captures, module, &path)
                    .replace("{T}", &argument);
                let unit = units.unit(kind, name);
                units.all[unit].add(file, declared.range.0 .0, declared.range.1 .0);
                units
                    .types
                    .entry(file.clone())
                    .or_default()
                    .push((declared.range, unit));
                claimed_types.insert(symbol, unit);
            }
        }
        for (file, source) in area() {
            for block in &source.impls {
                let Some(unit) = block
                    .self_at
                    .and_then(|at| self.index.symbol_at(file, at))
                    .and_then(|symbol| claimed_types.get(symbol).copied())
                else {
                    continue;
                };
                units.all[unit].add(file, block.range.0 .0, block.range.1 .0);
                units
                    .types
                    .entry(file.clone())
                    .or_default()
                    .push((block.range, unit));
            }
        }

        for (file, source) in area() {
            for (at, included, lines) in &source.includes {
                if let Some(unit) = units.holding(file, *at) {
                    units.all[unit].add(included, 1, *lines);
                }
            }
        }

        let claimed: BTreeSet<&String> = units
            .all
            .iter()
            .flat_map(|unit| unit.files.keys())
            .collect();
        units.unclaimed = area()
            .map(|(file, _)| file)
            .filter(|file| !claimed.contains(file))
            .cloned()
            .collect();
        units
    }

    /// A file that no target compiles, which only a kind that matches by path alone can claim.
    pub fn claim_file(&self, units: &mut Units, file: &str, lines: usize) {
        let claimed = self.kinds.iter().enumerate().find_map(|(at, kind)| {
            let by_path = !kind.of_modules() && !kind.of_types();
            by_path
                .then(|| Some((at, Self::matches_path(kind, file)?)))
                .flatten()
        });
        if let Some((kind, captures)) = claimed {
            let name = name(&self.kinds[kind], file, &captures, "", "");
            let unit = units.unit(kind, name);
            units.all[unit].add(file, 1, lines);
            units.files.insert(file.to_string(), unit);
        } else if !units.all.iter().any(|unit| unit.files.contains_key(file)) {
            units.unclaimed.insert(file.to_string());
        }
    }

    /// The name of the type argument of the first of the traits that the type implements.
    fn argument_of(&self, symbol: &str, traits: &[String]) -> String {
        self.sources
            .files
            .iter()
            .flat_map(|(file, source)| source.impls.iter().map(move |block| (file, block)))
            .filter(|(file, block)| {
                block.self_at.and_then(|at| self.index.symbol_at(file, at)) == Some(symbol)
            })
            .filter_map(|(file, block)| {
                let named = block.implemented.as_ref()?;
                traits
                    .contains(&self.path_at(file, named.at)?)
                    .then_some((file, *named.arguments.first()?))
            })
            .find_map(|(file, at)| {
                let found = self.index.symbol(self.index.symbol_at(file, at)?)?;
                Some(found.name().to_string())
            })
            .unwrap_or_default()
    }

    /// Whether an `impl` of one of the traits names the type.
    fn implements(&self, symbol: &str, traits: &[String]) -> bool {
        self.sources.files.iter().any(|(file, source)| {
            source.impls.iter().any(|block| {
                block.self_at.and_then(|at| self.index.symbol_at(file, at)) == Some(symbol)
                    && block
                        .implemented
                        .as_ref()
                        .and_then(|named| self.path_at(file, named.at))
                        .is_some_and(|path| traits.contains(&path))
            })
        })
    }
}

fn name(kind: &Kind, file: &str, captures: &Captures, module: &str, item: &str) -> String {
    let mut name = kind
        .unit_name
        .replace("{file}", file)
        .replace("{module}", module)
        .replace("{type}", item);
    for (part, value) in captures {
        name = name.replace(&format!("{{{part}}}"), value);
    }
    name
}
