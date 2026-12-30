//! Which units are reached. A step leads from one unit to another, and every source of steps adds to
//! one list, so what is reached is found in one way whatever leads there. A link leads from one area
//! into another, so the units of all areas are walked together.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value as Json;

use super::{
    holds, place_in_another_area, units, Area, Unit, CODE_ROLES, TEST_CODE_ROLES, TEST_ROLE,
};
use crate::graph::Graph;
use crate::links::Link;
use crate::project::{Component, Suite};
use crate::structure::StructureProfile;

/// The positions of two units: the one a step leaves and the one it reaches.
pub(super) type Step = (usize, usize);

/// The implementations that a call of one member of one interface may reach, by the position of the
/// interface.
pub(super) type Implementations<'g> = BTreeMap<(usize, &'g str), Vec<usize>>;

/// The units of all areas in one list, in the order of the areas.
pub(super) struct Units<'a, 'g> {
    pub(super) areas: &'a [Area<'g>],
    pub(super) all: Vec<Unit<'g>>,
    /// The position of the first unit of each area.
    pub(super) firsts: Vec<usize>,
    /// A unit name is unique only within its area.
    pub(super) named: Vec<BTreeMap<&'g str, usize>>,
}

impl<'a, 'g> Units<'a, 'g> {
    pub(super) fn new(areas: &'a [Area<'g>]) -> Self {
        let mut all = Vec::new();
        let mut firsts = Vec::new();
        let mut named = Vec::new();
        for &(_, graph) in areas {
            let first = all.len();
            let units = units(graph);
            named.push(
                units
                    .iter()
                    .enumerate()
                    .map(|(position, unit)| (unit.name, first + position))
                    .collect(),
            );
            firsts.push(first);
            all.extend(units);
        }
        Self {
            areas,
            all,
            firsts,
            named,
        }
    }

    pub(super) fn named(&self, area: usize, name: &Json) -> Option<usize> {
        self.named[area].get(name.as_str()?).copied()
    }

    /// The units of any area whose lines hold the place. A builder names a place of another area
    /// so, because it cannot name the units there.
    pub(super) fn holding(&self, file: &str, line: u64) -> Vec<usize> {
        let mut found = Vec::new();
        for (area, &(_, graph)) in self.areas.iter().enumerate() {
            found.extend(
                graph
                    .entries("units")
                    .iter()
                    .filter(|unit| holds(unit, file, line))
                    .filter_map(|unit| self.named(area, &unit["name"])),
            );
        }
        found
    }
}

/// Whether each unit of one area is reached, in the order of the units of its graph.
pub struct Reached {
    /// From where reach of code starts.
    pub code: Vec<bool>,
    /// From where reach of apparatus starts.
    pub apparatus: Vec<bool>,
}

/// What is reached in each area, in the order of the areas.
pub fn of_areas(areas: &[Area], links: &[Link], suites: &[&Suite]) -> Vec<Reached> {
    let units = Units::new(areas);
    let mut code_starts = Vec::new();
    let mut apparatus_starts = Vec::new();
    for (&(profile, graph), &first) in areas.iter().zip(&units.firsts) {
        for unit in &units.all[first..first + graph.entries("units").len()] {
            let loaded = unit
                .files
                .iter()
                .any(|file| suites.iter().any(|suite| suite.loads_file(file)));
            let discovered = profile
                .kinds
                .iter()
                .any(|kind| kind.name == unit.kind && !kind.discovered_through.is_empty());
            code_starts
                .push([TEST_ROLE, "global", "setup"].contains(&unit.role) || loaded || discovered);
            apparatus_starts.push(unit.role == TEST_ROLE || loaded);
        }
    }

    let mut steps = code_steps(&units);
    steps.extend(links.iter().filter_map(|link| {
        Some((
            units.named(link.from, &link.need["unit"])?,
            units.named(link.to, &link.offer["unit"])?,
        ))
    }));

    let code = reached(&steps, code_starts);
    let apparatus = reached(&steps, apparatus_starts);
    let ends = units.firsts.iter().skip(1).copied().chain([code.len()]);
    units
        .firsts
        .iter()
        .zip(ends)
        .map(|(&first, end)| Reached {
            code: code[first..end].to_vec(),
            apparatus: apparatus[first..end].to_vec(),
        })
        .collect()
}

/// The components that reach each unit of the library areas.
pub struct Reaching<'a> {
    /// By area, then by unit name, in the order of the components in the project file.
    areas: Vec<BTreeMap<&'a str, Vec<&'a str>>>,
}

impl<'a> Reaching<'a> {
    pub fn of(&self, area: usize, unit: &Json) -> Vec<&'a str> {
        unit.as_str()
            .and_then(|unit| self.areas[area].get(unit))
            .cloned()
            .unwrap_or_default()
    }
}

/// A component reaches a unit of a library area when a unit of one of its areas reaches it by
/// references, through units of any area.
pub fn components_reaching<'a>(areas: &[Area<'a>], components: &'a [Component]) -> Reaching<'a> {
    let units = Units::new(areas);
    let mut found = vec![BTreeMap::<&str, Vec<&str>>::new(); areas.len()];
    if areas.iter().all(|(_, graph)| graph.component.is_some()) {
        return Reaching { areas: found };
    }
    let steps = code_steps(&units);
    for component in components {
        let starts = areas
            .iter()
            .flat_map(|&(_, graph)| {
                let own = graph.component.as_deref() == Some(component.name.as_str());
                std::iter::repeat_n(own, graph.entries("units").len())
            })
            .collect();
        let reached = reached(&steps, starts);
        for (area, (&(_, graph), &first)) in areas.iter().zip(&units.firsts).enumerate() {
            if graph.component.is_some() {
                continue;
            }
            let held = first..first + graph.entries("units").len();
            for (unit, _) in units.all[held.clone()]
                .iter()
                .zip(&reached[held])
                .filter(|(_, &reached)| reached)
            {
                found[area]
                    .entry(unit.name)
                    .or_default()
                    .push(component.name.as_str());
            }
        }
    }
    Reaching { areas: found }
}

/// The steps that the code itself gives, with no link.
fn code_steps(units: &Units) -> Vec<Step> {
    let implementations = implementations(units);
    let mut steps = references(units, &implementations);
    steps.extend(type_arguments(units));
    steps
}

pub(super) fn implementations<'g>(units: &Units<'_, 'g>) -> Implementations<'g> {
    let mut implementations = Implementations::new();
    for (area, &(profile, graph)) in units.areas.iter().enumerate() {
        add_implementations(&mut implementations, units, area, profile, graph);
    }
    implementations
}

/// The implementations that the units of one area hold, of interfaces of any area.
fn add_implementations<'g>(
    implementations: &mut Implementations<'g>,
    units: &Units<'_, 'g>,
    area: usize,
    profile: &StructureProfile,
    graph: &'g Graph,
) {
    let discovery: BTreeSet<&str> = profile
        .kinds
        .iter()
        .flat_map(|kind| kind.discovered_through.iter().map(String::as_str))
        .collect();
    let reached_through_type_argument: BTreeSet<&str> = profile
        .kinds
        .iter()
        .filter(|kind| kind.reached_through_type_argument)
        .map(|kind| kind.name.as_str())
        .collect();

    for implementation in graph.entries("implementations") {
        let Some(target) = units.named(area, &implementation["unit"]) else {
            continue;
        };
        let found_at_start_up = implementation["interface_type"]
            .as_str()
            .is_some_and(|name| discovery.contains(name));
        if found_at_start_up || reached_through_type_argument.contains(units.all[target].kind) {
            continue;
        }
        let interfaces = match implementation["interface_file"]
            .as_str()
            .zip(implementation["interface_line"].as_u64())
        {
            Some((file, line)) => units.holding(file, line),
            None => units
                .named(area, &implementation["interface"])
                .into_iter()
                .collect(),
        };
        for interface in interfaces {
            let from_code_into_tests = CODE_ROLES.contains(&units.all[interface].role)
                && TEST_CODE_ROLES.contains(&units.all[target].role);
            if from_code_into_tests {
                continue;
            }
            for member in implementation["members"].as_array().into_iter().flatten() {
                if let Some(member) = member.as_str() {
                    implementations
                        .entry((interface, member))
                        .or_default()
                        .push(target);
                }
            }
        }
    }
}

/// Every reference reaches what it names, and one that calls a member also reaches the
/// implementations of that member.
fn references(units: &Units, implementations: &Implementations) -> Vec<Step> {
    let mut steps = Vec::new();
    for (area, &(_, graph)) in units.areas.iter().enumerate() {
        for reference in graph.entries("references") {
            let Some(from) = units.named(area, &reference["from"]) else {
                continue;
            };
            let named = match place_in_another_area(reference) {
                Some((file, line)) => units.holding(file, line),
                None => units.named(area, &reference["to"]).into_iter().collect(),
            };
            for to in named {
                steps.push((from, to));
                if let Some(member) = reference["member"].as_str() {
                    let targets = implementations.get(&(to, member)).into_iter().flatten();
                    steps.extend(targets.map(|&target| (from, target)));
                }
            }
        }
    }
    steps
}

/// A unit that names units under `reached_with` is reached from each of them.
pub(super) fn type_arguments(units: &Units) -> Vec<Step> {
    let mut steps = Vec::new();
    for (area, &(_, graph)) in units.areas.iter().enumerate() {
        for unit in graph.entries("units") {
            let Some(position) = units.named(area, &unit["name"]) else {
                continue;
            };
            for argument in unit["reached_with"].as_array().into_iter().flatten() {
                let named = match argument["file"].as_str().zip(argument["line"].as_u64()) {
                    Some((file, line)) => units.holding(file, line),
                    None => units.named(area, argument).into_iter().collect(),
                };
                steps.extend(named.into_iter().map(|argument| (argument, position)));
            }
        }
    }
    steps
}

/// Whether each unit is one where reach starts, or a step from a reached unit leads to it.
fn reached(steps: &[Step], starts: Vec<bool>) -> Vec<bool> {
    let mut leading = vec![Vec::new(); starts.len()];
    for &(from, to) in steps {
        leading[from].push(to);
    }
    let mut reached = starts;
    let mut open: Vec<usize> = (0..reached.len()).filter(|&unit| reached[unit]).collect();
    while let Some(from) = open.pop() {
        for &to in &leading[from] {
            if !reached[to] {
                reached[to] = true;
                open.push(to);
            }
        }
    }
    reached
}
