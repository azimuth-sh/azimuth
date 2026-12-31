//! The code part of each Check: which files of its repository can change its result. It is read
//! from the facts of the graph builders. A Check whose tests the core cannot follow has every file
//! as its input.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value as Json;

use super::reach::{implementations, type_arguments, Implementations, Units};
use super::{
    components_reaching, link_rows, place_in_another_area, reach_of_areas, rule, Area, Reaching,
    APPARATUS_ROLE, TEST_ROLE,
};
use crate::fingerprint;
use crate::graph::{Graph, Read};
use crate::links::{self, Link};
use crate::markers::Marker;
use crate::state::Why;
use crate::project::{Project, Suite, PROJECT_FILE};
use crate::repository::{covers, RepositoryFile};
use crate::structure::{Level, Reads, StructureProfile};

mod harness;
mod owed;
mod review;

pub use harness::{Logged, TestPlace};
pub use review::UnitFacts;

const GLOBAL_ROLE: &str = "global";
const SETUP_ROLE: &str = "setup";
const OTHER_ROLE: &str = "other";
/// The area that holds the model files, whose changes are no change of code.
const MODEL_AREA: &str = "model";

/// What leads from one unit to another.
#[derive(Clone, Copy)]
enum Cause<'g> {
    /// A reference of the builder's document, also to the implementations it may run.
    Reference { entry: &'g Json, registers: bool },
    Link { need: &'g Json },
    TypeArgument,
}

struct Step<'g> {
    from: usize,
    to: usize,
    cause: Cause<'g>,
}

/// The units of one test unit that the tests of a Check run.
#[derive(Default)]
struct Selected<'g> {
    references: Vec<&'g Json>,
    needs: Vec<&'g Json>,
    /// The addresses of the selected needs, also of those that the unit's list does not hold.
    addresses: BTreeSet<&'g str>,
    unread: bool,
}

pub struct CodeParts<'a> {
    project: &'a Project,
    /// The repository whose graphs these are, with its structure profiles.
    repository: &'a RepositoryFile,
    profiles: &'a [StructureProfile],
    units: Units<'a, 'a>,
    graphs: Vec<&'a Graph>,
    failed_areas: &'a [String],
    /// The units of tests, and of the apparatus that a test reaches or a suite loads. They take no
    /// fallback outside managed folders.
    test_code: BTreeSet<usize>,
    steps: Vec<Step<'a>>,
    /// The position in `steps` of the steps that leave each unit.
    leaving: Vec<Vec<usize>>,
    links: Vec<Link<'a>>,
    /// The components that reach each library area that has a graph.
    reaching: BTreeMap<&'a str, BTreeSet<&'a str>>,
    /// The need finders of each graph that narrow.
    narrowing: Vec<BTreeSet<&'a str>>,
}

/// The inputs of one Check.
pub struct Inputs<'p, 'a> {
    parts: &'p CodeParts<'a>,
    suite: &'a Suite,
    /// The positions of the units of the code part.
    part: BTreeSet<usize>,
    /// The files of those units and the files they reference that no graph covers.
    files: BTreeSet<&'a str>,
    /// The parts that each unit of the code part stands in.
    unit_parts: BTreeMap<usize, BTreeSet<&'static str>>,
    /// The setups that join the code part, with their start tasks.
    joined: BTreeSet<usize>,
    /// The files of `files` that global code holds or uses.
    global_files: BTreeSet<&'a str>,
    /// The file that pins the suite's adapter.
    pin: Option<String>,
}

impl<'a> CodeParts<'a> {
    pub fn new(
        project: &'a Project,
        repository: &'a RepositoryFile,
        profiles: &'a [StructureProfile],
        read: &'a Read,
        areas: &'a [Area<'a>],
    ) -> Self {
        let units = Units::new(areas);
        let graphs: Vec<&Graph> = areas.iter().map(|&(_, graph)| graph).collect();
        let links = links::between(&graphs);
        let steps = steps(&units, &links);
        let mut leaving = vec![Vec::new(); units.all.len()];
        for (position, step) in steps.iter().enumerate() {
            leaving[step.from].push(position);
        }
        let mut reaching = BTreeMap::<&str, BTreeSet<&str>>::new();
        let found = components_reaching(areas, &project.components);
        for (position, &graph) in graphs.iter().enumerate() {
            if graph.component.is_none() {
                let components = reaching.entry(graph.area.as_str()).or_default();
                for unit in graph.entries("units") {
                    components.extend(found.of(position, &unit["name"]));
                }
            }
        }
        let narrowing = narrowing_finders(areas, &links, &found);
        let suites: Vec<&Suite> = project.suites_of(&repository.name).collect();
        let reached = reach_of_areas(areas, &links, &suites);
        let test_code = (reached.iter().flat_map(|area| &area.apparatus))
            .enumerate()
            .filter(|&(unit, &reached)| match units.all[unit].role {
                TEST_ROLE => true,
                APPARATUS_ROLE => reached,
                _ => false,
            })
            .map(|(unit, _)| unit)
            .collect();
        Self {
            project,
            repository,
            profiles,
            units,
            graphs,
            failed_areas: &read.failed_areas,
            steps,
            leaving,
            links,
            reaching,
            narrowing,
            test_code,
        }
    }

    /// The inputs of a Check of a suite that a graph builder reads, or why the core cannot tell
    /// what its tests reach. `markers` are the Check's markers in the suite.
    pub fn of_check(&self, suite: &'a Suite, markers: &[&Marker], pin: Option<String>) -> Result<Inputs<'_, 'a>, BTreeSet<Why>> {
        let Some(selected) = self.selected(markers).filter(|_| !markers.is_empty()) else {
            return Err(BTreeSet::from([Why::UnreadTest]));
        };
        let loaded = (0..self.units.all.len())
            .filter(|&unit| self.units.all[unit].files.iter().any(|file| suite.loads_file(file)));
        let tested = self.closure(
            suite,
            selected.keys().copied().chain(loaded).collect(),
            &selected,
            false,
        );
        let tested = self.widened(suite, tested, &selected);
        let mut causes = self.cannot_tell(suite, &tested, &selected);
        if selected.values().any(|test| test.unread) {
            causes.insert(Why::UnreadRoute);
        }
        if !causes.is_empty() {
            return Err(causes);
        }
        let global = self.closure(suite, self.global_units(suite), &BTreeMap::new(), true);
        let mut part: BTreeSet<usize> = tested.union(&global).copied().collect();
        let joined = self.joining_setups(&part);
        part.extend(&joined);
        let files = self.files_of(&part, &selected);
        let global_files = self.files_of(&global, &selected);
        let unit_parts = part
            .iter()
            .map(|&unit| {
                let mut names = BTreeSet::new();
                if global.contains(&unit) {
                    names.insert(fingerprint::GLOBAL);
                }
                if tested.contains(&unit) || joined.contains(&unit) {
                    names.insert(part_of_role(self.units.all[unit].role));
                }
                (unit, names)
            })
            .collect();
        Ok(Inputs {
            parts: self,
            suite,
            part,
            files,
            unit_parts,
            joined,
            global_files,
            pin,
        })
    }

    /// Where the tests use a finder that does not narrow, a call that the finder missed may reach
    /// any unit of the component that its calls reach.
    fn widened(
        &self,
        suite: &Suite,
        mut tested: BTreeSet<usize>,
        selected: &BTreeMap<usize, Selected>,
    ) -> BTreeSet<usize> {
        loop {
            let far: BTreeSet<&str> = tested
                .iter()
                .flat_map(|&unit| self.unguarded_addresses(unit, selected.get(&unit)))
                .filter(|address| self.is_built_and_started(suite, address))
                .filter_map(|address| Some(address.split_once(": ")?.0))
                .collect();
            let added: Vec<usize> = (0..self.units.all.len())
                .filter(|unit| {
                    !tested.contains(unit)
                        && self.units.all[*unit].role != TEST_ROLE
                        && self.graphs[self.area_of(*unit)]
                            .component
                            .as_deref()
                            .is_some_and(|component| far.contains(component))
                })
                .collect();
            if added.is_empty() {
                return tested;
            }
            let starts = tested.into_iter().chain(added).collect();
            tested = self.closure(suite, starts, selected, false);
        }
    }

    /// The addresses of the needs of a unit whose finder does not narrow. Of a test unit, only the
    /// needs of the selected tests count.
    fn unguarded_addresses(&self, unit: usize, test: Option<&Selected<'a>>) -> Vec<&'a str> {
        let area = self.area_of(unit);
        let name = self.units.all[unit].name;
        let needs: Vec<&'a Json> = match test {
            Some(test) => test.needs.clone(),
            None => self.graphs[area]
                .entries("needs")
                .iter()
                .filter(|need| need["unit"] == name)
                .collect(),
        };
        needs
            .into_iter()
            .filter(|need| {
                need["finder"]
                    .as_str()
                    .is_some_and(|finder| !self.narrowing[area].contains(finder))
            })
            .filter_map(|need| need["address"].as_str())
            .collect()
    }

    /// Whether a graph builder reads the suite: its area's builder did not fail, and a graph
    /// holds a test under the suite's folder.
    pub fn reads(&self, suite: &Suite) -> bool {
        !self.failed_areas.contains(&suite.area)
            && self.graphs.iter().any(|graph| {
                graph
                    .entries("tests")
                    .iter()
                    .any(|test| test["file"].as_str().is_some_and(|file| suite.contains(file)))
            })
    }

    /// How many tests the markers of one Check enroll.
    pub fn count_tests(&self, markers: &[&Marker]) -> usize {
        markers
            .iter()
            .flat_map(|marker| self.enrolled_by(marker))
            .map(|(_, test)| std::ptr::from_ref(test))
            .collect::<BTreeSet<_>>()
            .len()
    }

    fn enrolled_by(&self, marker: &Marker) -> Vec<(usize, &'a Json)> {
        let mut found = Vec::new();
        for (area, &graph) in self.graphs.iter().enumerate() {
            for test in graph.entries("tests") {
                if holds_lines(test, &marker.file, marker.line) {
                    found.extend(self.units.named(area, &test["unit"]).map(|unit| (unit, test)));
                }
            }
        }
        if found.is_empty() {
            for unit in self.units.holding(&marker.file, marker.line) {
                found.extend(self.tests_of(unit).map(|test| (unit, test)));
            }
        }
        found
    }

    /// The tests that the markers enroll, by their unit. `None` when one marker enrolls no test.
    fn selected(&self, markers: &[&Marker]) -> Option<BTreeMap<usize, Selected<'a>>> {
        let mut enrolled: BTreeMap<usize, Vec<&'a Json>> = BTreeMap::new();
        for marker in markers {
            let found = self.enrolled_by(marker);
            if found.is_empty() {
                return None;
            }
            for (unit, test) in found {
                enrolled.entry(unit).or_default().push(test);
            }
        }
        Some(
            enrolled
                .into_iter()
                .map(|(unit, tests)| (unit, self.selection(unit, &tests)))
                .collect(),
        )
    }

    fn area_of(&self, unit: usize) -> usize {
        self.units.firsts.partition_point(|&first| first <= unit) - 1
    }

    /// Whether planning treats the unit's file as one in a managed folder.
    fn is_planned_as_managed(&self, unit: usize, path: &str) -> bool {
        self.test_code.contains(&unit) || self.units.areas[self.area_of(unit)].0.manages(path)
    }

    fn entry_of(&self, unit: usize) -> &'a Json {
        let area = self.area_of(unit);
        &self.graphs[area].entries("units")[unit - self.units.firsts[area]]
    }

    fn tests_of(&self, unit: usize) -> impl Iterator<Item = &'a Json> + '_ {
        let name = self.units.all[unit].name;
        self.graphs[self.area_of(unit)]
            .entries("tests")
            .iter()
            .filter(move |test| test["unit"] == name)
    }

    /// What the enrolled tests of one unit use: their own lists, and what the unit references
    /// outside its tests.
    fn selection(&self, unit: usize, enrolled: &[&'a Json]) -> Selected<'a> {
        let area = self.area_of(unit);
        let graph = self.graphs[area];
        let name = self.units.all[unit].name;
        let all: Vec<&Json> = self.tests_of(unit).collect();
        let outside = |entry: &Json| {
            !all.iter().any(|test| {
                holds_lines(
                    test,
                    entry["file"].as_str().unwrap_or_default(),
                    entry["line"].as_u64().unwrap_or_default(),
                )
            })
        };
        let listed = |test: &Json, list: &str, wanted: &dyn Fn(&Json) -> bool| {
            test[list].as_array().is_some_and(|held| held.iter().any(wanted))
        };

        let mut selected = Selected::default();
        for reference in graph.entries("references").iter().filter(|entry| entry["from"] == name) {
            let same = |held: &Json| {
                ["to", "to_file", "to_line", "member"]
                    .iter()
                    .all(|key| held[*key] == reference[*key])
            };
            // A reference that no test lists, or that stands outside every test, belongs to all.
            let own = enrolled.iter().any(|test| listed(test, "references", &same));
            if own || outside(reference) || !all.iter().any(|test| listed(test, "references", &same)) {
                selected.references.push(reference);
            }
        }
        for need in graph.entries("needs").iter().filter(|entry| entry["unit"] == name) {
            let same = |held: &Json| *held == need["address"];
            let own = enrolled.iter().any(|test| listed(test, "needs", &same));
            if own || outside(need) || !all.iter().any(|test| listed(test, "needs", &same)) {
                selected.needs.push(need);
                selected.addresses.extend(need["address"].as_str());
            }
        }
        selected.addresses.extend(
            enrolled
                .iter()
                .flat_map(|test| test["needs"].as_array().into_iter().flatten())
                .filter_map(Json::as_str),
        );
        selected.unread = enrolled
            .iter()
            .any(|test| test["unread"].as_array().is_some_and(|held| !held.is_empty()))
            || graph
                .entries("unread")
                .iter()
                .any(|entry| entry["unit"] == name && outside(entry));
        selected
    }

    /// What is reached from the starts, on the components that the suite starts. The closure from
    /// global code follows no registration and enters no setup.
    fn closure(
        &self,
        suite: &Suite,
        starts: Vec<usize>,
        selected: &BTreeMap<usize, Selected>,
        from_global: bool,
    ) -> BTreeSet<usize> {
        let mut reached: BTreeSet<usize> = starts.iter().copied().collect();
        let mut open = starts;
        // A setup that code references is in the part, and what it uses is not, unless a test or
        // apparatus runs it.
        let mut run_by_tests = BTreeSet::new();
        while let Some(from) = open.pop() {
            let role = self.units.all[from].role;
            if role == SETUP_ROLE && !run_by_tests.contains(&from) {
                continue;
            }
            for &position in &self.leaving[from] {
                let step = &self.steps[position];
                if !self.follows(suite, step, selected.get(&from), from_global) {
                    continue;
                }
                let target = self.units.all[step.to].role;
                if from_global && target == SETUP_ROLE {
                    continue;
                }
                let runs_setup = target == SETUP_ROLE
                    && [TEST_ROLE, APPARATUS_ROLE].contains(&role)
                    && run_by_tests.insert(step.to);
                if reached.insert(step.to) || runs_setup {
                    open.push(step.to);
                }
            }
        }
        reached
    }

    fn follows(
        &self,
        suite: &Suite,
        step: &Step,
        test: Option<&Selected>,
        from_global: bool,
    ) -> bool {
        match step.cause {
            Cause::Reference { entry, registers } => {
                !(from_global && registers)
                    && test.is_none_or(|test| {
                        test.references.iter().any(|held| std::ptr::eq(*held, entry))
                    })
            }
            Cause::Link { need } => {
                self.is_started(suite, self.graphs[self.area_of(step.to)])
                    && test
                        .is_none_or(|test| test.needs.iter().any(|held| std::ptr::eq(*held, need)))
            }
            Cause::TypeArgument => true,
        }
    }

    fn is_started(&self, suite: &Suite, graph: &Graph) -> bool {
        graph
            .component
            .as_ref()
            .is_some_and(|component| suite.starts.contains(component))
    }

    /// The global units of the started components and of the library areas they reach.
    fn global_units(&self, suite: &Suite) -> Vec<usize> {
        (0..self.units.all.len())
            .filter(|&unit| {
                if self.units.all[unit].role != GLOBAL_ROLE {
                    return false;
                }
                let graph = self.graphs[self.area_of(unit)];
                match graph.component {
                    Some(_) => self.is_started(suite, graph),
                    None => self.reaches_library(suite, &graph.area),
                }
            })
            .collect()
    }

    /// Whether a component that the suite starts reaches the library area. Nothing is known of what
    /// a component with a failed builder reaches, nor of a library whose builder failed.
    fn reaches_library(&self, suite: &Suite, area: &str) -> bool {
        if self.failed_areas.iter().any(|failed| failed == area) {
            return true;
        }
        let reaching = self.reaching.get(area);
        suite.starts.iter().any(|started| {
            reaching.is_some_and(|components| components.contains(started.as_str()))
                || self.project
                    .component(started)
                    .is_some_and(|component| {
                        component.areas.iter().any(|area| self.failed_areas.contains(area))
                    })
        })
    }

    /// Why the calls of the code that a test reaches cannot all be followed.
    fn cannot_tell(
        &self,
        suite: &Suite,
        tested: &BTreeSet<usize>,
        selected: &BTreeMap<usize, Selected>,
    ) -> BTreeSet<Why> {
        let mut causes = BTreeSet::new();
        // A component whose builder failed offers nothing that the core can see.
        let unmet = |address: &str| {
            let failed = address
                .split_once(": ")
                .and_then(|(name, _)| self.project.component(name))
                .is_some_and(|component| {
                    component.areas.iter().any(|area| self.failed_areas.contains(area))
                });
            if failed {
                Why::BuilderFailed
            } else {
                Why::NoOffer
            }
        };
        for &unit in tested {
            let area = self.area_of(unit);
            let graph = self.graphs[area];
            let name = self.units.all[unit].name;
            if let Some(test) = selected.get(&unit) {
                causes.extend(
                    test.addresses
                        .iter()
                        .filter(|address| {
                            self.is_built_and_started(suite, address)
                                && !self.links.iter().any(|link| {
                                    link.from == area
                                        && link.need["unit"] == name
                                        && link.need["address"] == **address
                                })
                        })
                        .map(|address| unmet(address)),
                );
                continue;
            }
            if graph.entries("unread").iter().any(|entry| entry["unit"] == name) {
                causes.insert(Why::UnreadRoute);
            }
            causes.extend(
                graph
                    .entries("needs")
                    .iter()
                    .filter(|need| {
                        need["unit"] == name
                            && !self.links.iter().any(|link| std::ptr::eq(link.need, *need))
                    })
                    .filter_map(|need| need["address"].as_str())
                    .filter(|address| self.is_built_and_started(suite, address))
                    .map(unmet),
            );
        }
        causes
    }

    /// Whether the address names a component that the suite starts and this repository builds. A
    /// need on any other reaches a stand-in or another repository's code.
    fn is_built_and_started(&self, suite: &Suite, address: &str) -> bool {
        let Some((name, _)) = address.split_once(": ") else {
            return false;
        };
        suite.starts.iter().any(|started| started == name)
            && self.project.component(name).is_some_and(|component| {
                component
                    .areas
                    .iter()
                    .any(|area| self.repository.area(area).is_some())
            })
    }

    /// The setups that use a unit of the code part, directly or through a start task, each with its
    /// start tasks.
    fn joining_setups(&self, part: &BTreeSet<usize>) -> BTreeSet<usize> {
        let references = |unit: usize| {
            self.leaving[unit]
                .iter()
                .map(|&position| &self.steps[position])
                .filter(|step| matches!(step.cause, Cause::Reference { .. }))
                .map(|step| step.to)
        };
        let is_setup = |unit: usize| self.units.all[unit].role == SETUP_ROLE;
        let mut joined = BTreeSet::new();
        for setup in (0..self.units.all.len()).filter(|&unit| is_setup(unit)) {
            let mut group = BTreeSet::from([setup]);
            let mut open = vec![setup];
            while let Some(from) = open.pop() {
                for to in references(from).filter(|&to| is_setup(to)) {
                    if group.insert(to) {
                        open.push(to);
                    }
                }
            }
            let uses_part = group.iter().flat_map(|&member| references(member)).any(|used| {
                !is_setup(used) && self.units.all[used].role != GLOBAL_ROLE && part.contains(&used)
            });
            if uses_part {
                joined.extend(group);
            }
        }
        joined
    }

    /// The files of the units of the part, and those they use that no unit of a graph holds: an
    /// edit of such a file counts as an edit of the unit.
    fn files_of(
        &self,
        part: &BTreeSet<usize>,
        selected: &BTreeMap<usize, Selected<'a>>,
    ) -> BTreeSet<&'a str> {
        let mut files = BTreeSet::new();
        let uncovered = |file: Option<&'a str>, line: Option<u64>, files: &mut BTreeSet<_>| {
            if let Some((file, line)) = file.zip(line) {
                if self.units.holding(file, line).is_empty() {
                    files.insert(file);
                }
            }
        };
        for &unit in part {
            let area = self.area_of(unit);
            let graph = self.graphs[area];
            let name = self.units.all[unit].name;
            files.extend(self.units.all[unit].files.iter().copied());
            for reference in graph.entries("references") {
                let is_selected = selected.get(&unit).is_none_or(|test| {
                    test.references.iter().any(|held| std::ptr::eq(*held, reference))
                });
                if reference["from"] == name && is_selected {
                    if let Some((file, line)) = place_in_another_area(reference) {
                        uncovered(Some(file), Some(line), &mut files);
                    }
                }
            }
            for implementation in graph.entries("implementations") {
                if implementation["unit"] == name {
                    uncovered(
                        implementation["interface_file"].as_str(),
                        implementation["interface_line"].as_u64(),
                        &mut files,
                    );
                }
            }
            for argument in self.entry_of(unit)["reached_with"].as_array().into_iter().flatten() {
                uncovered(argument["file"].as_str(), argument["line"].as_u64(), &mut files);
            }
        }
        files
    }

    /// The area of the repository whose mounts hold the path.
    fn area_holding(&self, path: &str) -> Option<&'a str> {
        self.repository
            .areas
            .iter()
            .find(|area| area.mounts.iter().any(|mount| covers(mount, path)))
            .map(|area| area.name.as_str())
    }

    /// Whether a suite uses an area, as far as the files that are not units go.
    fn uses(&self, suite: &Suite, area: &str) -> bool {
        if suite.area == area {
            return true;
        }
        let mut listing = self.project
            .components
            .iter()
            .filter(|component| component.areas.iter().any(|held| held == area))
            .peekable();
        if listing.peek().is_some() {
            return listing.any(|component| suite.starts.contains(&component.name));
        }
        let library = self.repository
            .area(area)
            .is_some_and(|mounted| mounted.profile.is_some());
        // Until a builder reports the areas that a suite's wiring runs, every suite uses an area
        // that builds no component and is no library.
        !library || self.reaches_library(suite, area)
    }

    /// Whether the suite counts the file for its floor. A file that some suite loads is owed
    /// through `loads` alone.
    pub fn counted_by_floor(&self, suite: &Suite, path: &str) -> bool {
        let repository = &self.repository.name;
        path != PROJECT_FILE
            && !self.project
                .suites_of(repository)
                .any(|loading| loading.loads_file(path))
            && self
                .area_holding(path)
                .is_some_and(|area| area != MODEL_AREA && self.uses(suite, area))
    }

    /// Whether the path is owed only through the code part: a unit of a code kind holds it, in a
    /// managed folder.
    fn owed_as_a_unit(&self, path: &str, all_managed: bool) -> bool {
        let mut held = false;
        for (position, &(_, graph)) in self.units.areas.iter().enumerate() {
            let listed = |list: &str| {
                graph
                    .entries(list)
                    .iter()
                    .any(|entry| entry.as_str().or(entry["file"].as_str()) == Some(path))
            };
            if listed("unclaimed") || listed("unreadable") {
                return false;
            }
            let first = self.units.firsts[position];
            for index in first..first + graph.entries("units").len() {
                let unit = &self.units.all[index];
                if unit.files.contains(&path) {
                    if unit.role == OTHER_ROLE
                        || !(all_managed || self.is_planned_as_managed(index, path))
                    {
                        return false;
                    }
                    held = true;
                }
            }
        }
        held
    }

    /// The units that the `[[reads]]` entries matching the path name.
    fn readers(&self, path: &str) -> Vec<usize> {
        let mut readers = Vec::new();
        for profile in self.profiles {
            let matching = profile
                .reads
                .iter()
                .filter(|reads: &&Reads| super::glob(&reads.files, path));
            for reads in matching {
                for (position, &graph) in self.graphs.iter().enumerate() {
                    if graph.area == profile.area {
                        readers.extend(
                            self.units.named[position].get(reads.by.as_str()).copied(),
                        );
                    }
                }
            }
        }
        readers
    }
}

impl Inputs<'_, '_> {
    /// Whether an edit of the file at this path from the root changes an input of the Check.
    pub fn holds(&self, path: &str) -> bool {
        self.holds_where(path, false)
    }

    /// Whether the file would be an input if every folder were managed.
    pub fn holds_if_managed(&self, path: &str) -> bool {
        self.holds_where(path, true)
    }

    fn holds_where(&self, path: &str, all_managed: bool) -> bool {
        let parts = self.parts;
        if self.suite.loads_file(path) || self.files.contains(path) || self.pin.as_deref() == Some(path) {
            return true;
        }
        // The suite's own entry is an input by its digest, so the file is one only as the pin.
        if path == PROJECT_FILE {
            return false;
        }
        let area = parts.area_holding(path);
        if area == Some(MODEL_AREA) {
            return false;
        }
        let repository = &parts.repository.name;
        let suites = || parts.project.suites_of(repository);
        if suites().any(|suite| suite.loads_file(path)) {
            return false;
        }
        let readers = parts.readers(path);
        if !readers.is_empty() {
            if readers.iter().any(|reader| self.part.contains(reader)) {
                return true;
            }
            let managed = all_managed || readers.iter().all(|&reader| {
                let mut files = parts.units.all[reader].files.iter();
                files.all(|file| parts.is_planned_as_managed(reader, file))
            });
            if managed {
                return false;
            }
        }
        if parts.owed_as_a_unit(path, all_managed) {
            return false;
        }
        match area {
            None => true,
            Some(area) => {
                parts.uses(self.suite, area) || !suites().any(|suite| parts.uses(suite, area))
            }
        }
    }

    /// The parts of the fingerprint that an input stands in. An input that no unit of the code
    /// part holds stands in `other`.
    pub fn parts_of(&self, path: &str) -> BTreeSet<&'static str> {
        let readers = self.parts.readers(path);
        let mut names: BTreeSet<&str> = self
            .unit_parts
            .iter()
            .filter(|(&unit, _)| readers.contains(&unit) || self.parts.units.all[unit].files.contains(&path))
            .flat_map(|(_, names)| names.iter().copied())
            .collect();
        // A file that is loaded or pins the adapter stands in `other` whatever unit holds it.
        if names.is_empty() || self.suite.loads_file(path) || self.pin.as_deref() == Some(path) {
            names.insert(fingerprint::OTHER);
        }
        names
    }
}

fn part_of_role(role: &str) -> &'static str {
    match role {
        TEST_ROLE | APPARATUS_ROLE => fingerprint::TESTS,
        super::OPERATION_ROLE => fingerprint::OPERATION,
        "shared" | "private" | SETUP_ROLE => fingerprint::HELPERS,
        GLOBAL_ROLE => fingerprint::GLOBAL,
        _ => fingerprint::OTHER,
    }
}

/// A finder narrows while it names guarding rules and each of them is enforced and reports nothing
/// on the code, also outside the managed folders.
fn narrowing_finders<'a>(
    areas: &'a [Area<'a>],
    links: &[Link],
    reaching: &Reaching,
) -> Vec<BTreeSet<&'a str>> {
    areas
        .iter()
        .enumerate()
        .map(|(position, &(profile, graph))| {
            let rows = link_rows(areas, links, reaching, position);
            let passes = |id: &String| {
                profile.rules.iter().any(|guard| {
                    guard.id == *id
                        && guard.level == Level::Enforced
                        && rule(profile, guard, graph, &rows).is_empty()
                })
            };
            profile
                .needs
                .iter()
                .filter(|need| !need.guarded_by.is_empty() && need.guarded_by.iter().all(passes))
                .map(|need| need.name.as_str())
                .collect()
        })
        .collect()
}

fn holds_lines(test: &Json, file: &str, line: u64) -> bool {
    test["file"] == file
        && test["first_line"]
            .as_u64()
            .zip(test["last_line"].as_u64())
            .is_some_and(|(first, last)| (first..=last).contains(&line))
}

/// The steps between units. A member of a unit that is counted by use leads to what that member
/// holds, and the property's own reference leads nowhere by itself.
fn steps<'g>(units: &Units<'_, 'g>, links: &[Link<'g>]) -> Vec<Step<'g>> {
    let implementations: Implementations = implementations(units);
    let named = |area: usize, reference: &'g Json| match place_in_another_area(reference) {
        Some((file, line)) => units.holding(file, line),
        None => units.named(area, &reference["to"]).into_iter().collect(),
    };

    let mut held_by_members: BTreeMap<(usize, &str), Vec<usize>> = BTreeMap::new();
    for (area, &(_, graph)) in units.areas.iter().enumerate() {
        for reference in graph.entries("references") {
            let (Some(from), Some(property)) = (
                units.named(area, &reference["from"]),
                reference["in_property"].as_str(),
            ) else {
                continue;
            };
            held_by_members
                .entry((from, property))
                .or_default()
                .extend(named(area, reference));
        }
    }

    let mut steps = Vec::new();
    for (area, &(_, graph)) in units.areas.iter().enumerate() {
        for reference in graph.entries("references") {
            if reference["in_property"].is_string() {
                continue;
            }
            let Some(from) = units.named(area, &reference["from"]) else {
                continue;
            };
            let cause = Cause::Reference {
                entry: reference,
                registers: reference["registers"] == true,
            };
            for to in named(area, reference) {
                steps.push(Step { from, to, cause });
                let Some(member) = reference["member"].as_str() else {
                    continue;
                };
                let targets = implementations.get(&(to, member)).into_iter().flatten().copied();
                for target in std::iter::once(to).chain(targets) {
                    if target != to {
                        steps.push(Step { from, to: target, cause });
                    }
                    let held = held_by_members.get(&(target, member)).into_iter().flatten();
                    steps.extend(held.map(|&held| Step { from, to: held, cause }));
                }
            }
        }
    }
    steps.extend(type_arguments(units).into_iter().map(|(from, to)| Step {
        from,
        to,
        cause: Cause::TypeArgument,
    }));
    steps.extend(links.iter().filter_map(|link| {
        Some(Step {
            from: units.named(link.from, &link.need["unit"])?,
            to: units.named(link.to, &link.offer["unit"])?,
            cause: Cause::Link { need: link.need },
        })
    }));
    steps
}
