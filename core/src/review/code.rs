//! The parts of a review that the structure profiles and the graph builders give: owned code,
//! the units of resources, measuring apparatus, the rows of fact searches and the rules over all
//! of these.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

use super::{Reading, Watched};
use crate::commands::structure::areas_of;
use crate::graph::{self, Fault, Graph, OfRepository};
use crate::lint::written_unit;
use crate::markers::Marker;
use crate::model::{LineWord, RealizationLine, Requirement, Search};
use crate::project::normalize_folder;
use crate::repository::{covers, RepositoryFile};
use crate::structure::StructureProfile;
use crate::survey;
use crate::verdicts::{Area, CodeParts, UnitFacts};

/// The files of each unit, by its area and name.
pub type Units = BTreeMap<(String, String), BTreeSet<String>>;

#[derive(Debug)]
pub struct Guided {
    pub id: String,
    pub says: String,
    pub reviewer_guide: String,
}

/// The graphs of each repository that a command has read, so that no builder is started twice.
#[derive(Default)]
pub struct Builds<'g> {
    given: BTreeMap<String, &'g graph::Read>,
    made: BTreeMap<String, graph::Read>,
}

impl<'g> Builds<'g> {
    pub fn give(&mut self, repository: &str, read: &'g graph::Read) {
        self.given.insert(repository.to_string(), read);
    }

    fn read(&self, repository: &str) -> Option<&graph::Read> {
        self.given.get(repository).copied().or_else(|| self.made.get(repository))
    }

    /// What the builders that this value started did wrong.
    pub fn faults(&self) -> impl Iterator<Item = &String> {
        self.made.values().flat_map(|read| &read.faults)
    }
}

/// One repository whose builders this review asks.
struct Asked<'w> {
    repository: String,
    file: &'w RepositoryFile,
    profiles: &'w [StructureProfile],
    read: &'w graph::Read,
}

/// What the lines of the entry ask of the code.
#[derive(Default)]
struct Wanted<'l> {
    /// The kind and name of each `Unit:` line, with its area.
    units: Vec<(&'l str, &'l str, &'l str)>,
    /// The kind of each `Kind:` line, with its area.
    kinds: Vec<(&'l str, &'l str)>,
    /// The kind, name and area of each `Resource:` line.
    resources: Vec<(&'l str, &'l str, &'l str)>,
    facts: BTreeSet<String>,
}

impl<'l> Wanted<'l> {
    fn of(lines: &[&'l RealizationLine]) -> Self {
        let mut wanted = Wanted::default();
        for line in lines {
            match line.word {
                LineWord::Unit => wanted.units.extend(written_unit(&line.value)),
                LineWord::Kind => wanted.kinds.extend(line.value.rsplit_once(", in ").map(|(kind, area)| (kind.trim(), area.trim()))),
                LineWord::Resource => wanted.resources.extend(written_unit(&line.value)),
                LineWord::Search => {
                    if let Ok(Search::Fact(name)) = Search::read(&line.value) {
                        wanted.facts.insert(name);
                    }
                }
                LineWord::Mechanism | LineWord::Link => {}
            }
        }
        wanted
    }

    fn code_areas(&self) -> impl Iterator<Item = &'l str> + '_ {
        self.units.iter().map(|&(_, _, area)| area).chain(self.kinds.iter().map(|&(_, area)| area))
    }
}

impl<'w> Reading<'w> {
    /// Fills the parts that take the code, and gives the rows of each fact that a line searches.
    /// The builders of a repository are started only where the review needs them.
    pub(super) fn code_parts(
        &mut self,
        requirement: &Requirement,
        lines: &[&RealizationLine],
        markers: &BTreeMap<String, Vec<Marker>>,
        watched: &mut Watched,
        builds: &mut Builds,
    ) -> Result<BTreeMap<String, Vec<Value>>, Fault> {
        let workspace = self.workspace;
        let wanted = Wanted::of(lines);
        let mut checkout_profiles = BTreeMap::new();
        for checkout in &workspace.checkouts {
            checkout_profiles.insert(checkout.repository.as_str(), survey::checkout_profiles(checkout)?);
        }
        let named = self.named_areas(requirement, lines);
        let needed = self.needed(&wanted, &named, markers, &checkout_profiles).map_err(Fault::Builder)?;

        for repository in &needed {
            if builds.read(repository).is_some() {
                continue;
            }
            if *repository == workspace.repository.name {
                let read = graph::read_each(&OfRepository::here(workspace))?;
                builds.made.insert(repository.clone(), read);
            } else if let Some(checkout) = workspace.checkouts.iter().find(|checkout| checkout.repository == *repository) {
                let (read, _) = survey::read_checkout(workspace, checkout)?;
                builds.made.insert(repository.clone(), read);
            }
        }
        let mut asked = Vec::new();
        for repository in &needed {
            let Some(read) = builds.read(repository) else {
                continue;
            };
            if *repository == workspace.repository.name {
                asked.push(Asked { repository: repository.clone(), file: &workspace.repository, profiles: &workspace.structure_profiles, read });
            } else if let Some(checkout) = workspace.checkouts.iter().find(|checkout| checkout.repository == *repository) {
                asked.push(Asked { repository: repository.clone(), file: &checkout.file, profiles: &checkout_profiles[repository.as_str()], read });
            }
        }

        let mut facts: BTreeMap<String, Vec<Value>> = BTreeMap::new();
        for asked in &asked {
            self.of_repository(requirement, &wanted, markers.get(&asked.repository).map_or(&[][..], Vec::as_slice), asked, watched, &mut facts)?;
        }
        if let Some(repository) = self.unread.clone() {
            return Err(Fault::Builder(self.not_read(&repository)));
        }
        for rows in facts.values_mut() {
            rows.sort_by_cached_key(Value::to_string);
        }
        Ok(facts)
    }

    /// The areas of every component that a suite of a Check starts. A setup, an implementation or
    /// the unit that offers a route can stand in any of them, and a failed builder hides it.
    fn started_areas(&self, requirement: &Requirement) -> BTreeSet<&'w str> {
        let workspace = self.workspace;
        let project = &workspace.project;
        workspace
            .model
            .checks
            .iter()
            .filter(|check| check.requirement == requirement.id)
            .filter_map(|check| check.suite.as_ref().and_then(|declared| project.suite(&declared.name)))
            .flat_map(|suite| &suite.starts)
            .filter_map(|started| project.component(started))
            .flat_map(|component| component.areas.iter().map(String::as_str))
            .collect()
    }

    /// The areas that the lines of the entry name, and those that the tests start.
    pub(super) fn named_areas(&self, requirement: &Requirement, lines: &[&RealizationLine]) -> BTreeSet<&'w str> {
        let project = &self.workspace.project;
        let wanted = Wanted::of(lines);
        let resource_areas = project.areas.iter().filter(|area| {
            wanted.resources.iter().any(|&(kind, _, lives)| area.name == lives || area.resources.get(kind).is_some_and(|mapped| mapped == lives))
        });
        wanted
            .code_areas()
            .filter_map(|name| project.area(name))
            .chain(resource_areas)
            .map(|area| area.name.as_str())
            .chain(self.started_areas(requirement))
            .collect()
    }

    /// The repositories whose builders can find something that the review watches.
    fn needed(
        &mut self,
        wanted: &Wanted,
        named: &BTreeSet<&str>,
        markers: &BTreeMap<String, Vec<Marker>>,
        checkout_profiles: &BTreeMap<&str, Vec<StructureProfile>>,
    ) -> Result<BTreeSet<String>, String> {
        let workspace = self.workspace;
        let project = &workspace.project;
        let mut needed = BTreeSet::new();

        for area in named.iter().filter_map(|name| project.area(name)) {
            if !self.is_read_here(&area.repository) {
                self.not_read(&area.repository);
                continue;
            }
            if self.read(&area.repository)?.mounts.area(&area.name).is_some_and(|mounted| mounted.profile.is_some()) {
                needed.insert(area.repository.clone());
            }
        }

        let profiles_of = |repository: &str| {
            if repository == workspace.repository.name {
                workspace.structure_profiles.as_slice()
            } else {
                checkout_profiles.get(repository).map_or(&[][..], Vec::as_slice)
            }
        };
        if !wanted.facts.is_empty() {
            // A row that a repository not read here would give is missed by no one else.
            for repository in &project.repositories {
                if !self.is_read_here(&repository.name) {
                    self.not_read(&repository.name);
                    continue;
                }
                let declares = |profile: &StructureProfile| profile.facts.iter().any(|fact| wanted.facts.contains(&fact.name));
                if profiles_of(&repository.name).iter().any(declares) {
                    needed.insert(repository.name.clone());
                }
            }
        }
        for repository in markers.keys() {
            if profiles_of(repository).iter().any(|profile| profile.kinds.iter().any(|kind| kind.measuring)) {
                needed.insert(repository.clone());
            }
        }
        Ok(needed)
    }

    fn of_repository(
        &mut self,
        requirement: &Requirement,
        wanted: &Wanted,
        markers: &[Marker],
        asked: &Asked,
        watched: &mut Watched,
        facts: &mut BTreeMap<String, Vec<Value>>,
    ) -> Result<(), Fault> {
        let project = &self.workspace.project;
        let graphs: Vec<&Graph> = asked.read.graphs.iter().collect();
        let areas: Vec<Area> = areas_of(asked.profiles, &graphs);
        let parts = CodeParts::new(project, asked.file, asked.profiles, asked.read, &areas);

        let mut roots = BTreeSet::new();
        for &(kind, name, area) in &wanted.units {
            if kind == "file" || kind == "folder" {
                let path = normalize_folder(name);
                let named = |file: &str| if kind == "file" { file == path } else { file != path && covers(&path, file) };
                if project.area(area).is_some_and(|area| area.repository == asked.repository) {
                    roots.extend(parts.units_where(area, |unit| unit.files.iter().any(|file| named(file))));
                }
            } else {
                roots.extend(parts.units_where(area, |unit| unit.kind == kind && unit.name == name));
            }
        }
        for &(kind, area) in &wanted.kinds {
            roots.extend(parts.units_where(area, |unit| unit.kind == kind));
        }
        let owned = parts.owned(&roots);

        let mut resources = BTreeSet::new();
        for graph in &graphs {
            for (name, rows) in graph.facts() {
                if name == "resource" {
                    for row in rows {
                        let columns = &row["columns"];
                        let found = wanted.resources.iter().any(|&(kind, name, area)| {
                            columns["kind"] == kind && columns["name"] == name && columns["area"] == area
                        });
                        if let Some(unit) = row["unit"].as_str().filter(|_| found) {
                            resources.extend(parts.units_where(&graph.area, |held| held.name == unit));
                        }
                    }
                }
                if wanted.facts.contains(name) {
                    facts.entry(name.to_string()).or_default().extend(rows.iter().map(|row| {
                        let mut kept = json!({ "area": graph.area, "columns": row["columns"] });
                        if let Some(file) = row["file"].as_str() {
                            kept["file"] = json!(self.name_of(&asked.repository, file));
                        }
                        if !row["unit"].is_null() {
                            kept["unit"] = row["unit"].clone();
                        }
                        kept
                    }));
                }
            }
        }

        let mut reached = BTreeSet::new();
        for check in self.workspace.model.checks.iter().filter(|check| check.requirement == requirement.id) {
            let Some(suite) = check.suite.as_ref().and_then(|declared| project.suite(&declared.name)) else {
                continue;
            };
            let own: Vec<&Marker> = markers.iter().filter(|marker| marker.check == check.id && marker.suite == suite.name).collect();
            if !own.is_empty() {
                reached.extend(parts.reached_by_tests(suite, &own));
            }
        }
        let measuring: BTreeSet<usize> = reached.iter().copied().filter(|&unit| parts.is_measuring(unit)).collect();

        let crossed = parts.referenced_files(&owned.union(&reached).copied().collect());
        for (area, fault) in asked.read.failed_areas.iter().zip(&asked.read.faults) {
            if self.watches(requirement, wanted, asked, area, &crossed) {
                self.failed_area = Some(area.clone());
                return Err(Fault::Builder(fault.clone()));
            }
        }

        watched.areas.extend(
            project
                .areas
                .iter()
                .filter(|area| area.repository == asked.repository && self.watches(requirement, wanted, asked, &area.name, &crossed))
                .map(|area| area.name.clone()),
        );

        for (units, held) in [(&owned, &mut watched.owned_units), (&resources, &mut watched.resources), (&measuring, &mut watched.measuring)] {
            for &unit in units {
                let facts = parts.unit(unit);
                held.entry((facts.area.to_string(), facts.name.to_string()))
                    .or_default()
                    .extend(facts.files.iter().map(|file| self.name_of(&asked.repository, file)));
            }
        }
        let tests: BTreeSet<&str> = markers.iter().map(|marker| marker.file.as_str()).collect();
        let mut guided: BTreeSet<usize> = owned.iter().chain(&resources).chain(&measuring).copied().collect();
        for profile in asked.profiles {
            guided.extend(parts.units_where(&profile.area, |unit| unit.files.iter().any(|file| tests.contains(file))));
        }
        let guided: Vec<UnitFacts> = guided.iter().map(|&unit| parts.unit(unit)).collect();
        add_rules(asked.profiles, &guided, &mut watched.rules);
        Ok(())
    }

    /// Whether what a failed builder would report can be part of what the review watches.
    fn watches(&self, requirement: &Requirement, wanted: &Wanted, asked: &Asked, area: &str, crossed: &BTreeSet<&str>) -> bool {
        let project = &self.workspace.project;
        let holds_resources = |&(kind, _, lives): &(&str, &str, &str)| {
            area == lives || project.area(area).and_then(|area| area.resources.get(kind)).is_some_and(|mapped| mapped == lives)
        };
        let profile = asked.profiles.iter().find(|profile| profile.area == area);
        let declares_fact = profile.is_some_and(|profile| profile.facts.iter().any(|fact| wanted.facts.contains(&fact.name)));
        let measures = asked.profiles.iter().any(|profile| profile.kinds.iter().any(|kind| kind.measuring));
        let runs_the_tests = self.workspace.model.checks.iter().filter(|check| check.requirement == requirement.id).any(|check| {
            check.suite.as_ref().and_then(|declared| project.suite(&declared.name)).is_some_and(|suite| suite.area == area)
        });
        let referenced = asked
            .file
            .area(area)
            .is_some_and(|mounted| crossed.iter().any(|file| mounted.mounts.iter().any(|mount| covers(mount, file))));
        wanted.code_areas().any(|named| named == area)
            || wanted.resources.iter().any(holds_resources)
            || declares_fact
            || measures && runs_the_tests
            || referenced
            || self.started_areas(requirement).contains(area)
    }
}

/// Each rule with a `reviewer_guide` of the profile that reads a watched unit, which applies to
/// that unit.
fn add_rules(profiles: &[StructureProfile], units: &[UnitFacts], rules: &mut Vec<Guided>) {
    for profile in profiles {
        for rule in &profile.rules {
            let Some(reviewer_guide) = &rule.reviewer_guide else {
                continue;
            };
            let applies_to = &rule.applies_to;
            let everywhere = applies_to.kinds.is_empty() && applies_to.roles.is_empty() && applies_to.folders.is_empty();
            let applies = |unit: &UnitFacts| {
                everywhere
                    || applies_to.kinds.iter().any(|kind| kind == unit.kind)
                    || applies_to.roles.iter().any(|role| role == unit.role)
                    || applies_to.folders.iter().any(|folder| unit.files.iter().any(|file| covers(folder.trim_end_matches('/'), file)))
            };
            if units.iter().any(|unit| unit.area == profile.area && applies(unit)) && !rules.iter().any(|listed| listed.id == rule.id) {
                rules.push(Guided { id: rule.id.clone(), says: rule.says.clone(), reviewer_guide: reviewer_guide.clone() });
            }
        }
    }
}
