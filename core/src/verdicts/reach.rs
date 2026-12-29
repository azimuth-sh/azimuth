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
use crate::project::Suite;
use crate::structure::StructureProfile;

/// The positions of two units: the one a step leaves and the one it reaches.
type Step = (usize, usize);

/// The implementations that a call of one member of one interface may reach.
type Implementations<'g> = BTreeMap<(&'g str, &'g str), Vec<usize>>;

/// Whether each unit of one area is reached, in the order of the units of its graph.
pub struct Reached {
    /// From where reach of code starts.
    pub code: Vec<bool>,
    /// From where reach of apparatus starts.
    pub apparatus: Vec<bool>,
}

/// What is reached in each area, in the order of the areas.
pub fn of_areas(areas: &[Area], links: &[Link], suites: &[&Suite]) -> Vec<Reached> {
    let mut steps = Vec::new();
    let mut code_starts = Vec::new();
    let mut apparatus_starts = Vec::new();
    // A unit name is unique only within its area.
    let mut positions = Vec::new();
    let mut firsts = Vec::new();
    let mut implementations = Vec::new();
    for &(profile, graph) in areas {
        let units = units(graph);
        let first = code_starts.len();
        let named = positions_of(&units);
        let implemented = implementations_of(profile, graph, &units, &named);
        steps.extend(
            steps_within(graph, &named, &implemented)
                .into_iter()
                .map(|(from, to)| (first + from, first + to)),
        );
        implementations.push(implemented);
        for unit in &units {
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
        firsts.push(first);
        positions.push(named);
    }
    let position = |area: usize, unit: &Json| {
        let position = positions[area].get(unit.as_str()?)?;
        Some(firsts[area] + position)
    };
    for (from_area, &(_, graph)) in areas.iter().enumerate() {
        for reference in graph.entries("references") {
            let (Some(from), Some((to_file, to_line))) = (
                position(from_area, &reference["from"]),
                place_in_another_area(reference),
            ) else {
                continue;
            };
            for (to_area, &(_, other)) in areas.iter().enumerate() {
                for unit in other.entries("units") {
                    if !holds(unit, to_file, to_line) {
                        continue;
                    }
                    steps.extend(position(to_area, &unit["name"]).map(|to| (from, to)));
                    let called = unit["name"].as_str().zip(reference["member"].as_str());
                    let targets = called.and_then(|called| implementations[to_area].get(&called));
                    steps.extend(
                        targets
                            .into_iter()
                            .flatten()
                            .map(|&target| (from, firsts[to_area] + target)),
                    );
                }
            }
        }
    }
    steps.extend(links.iter().filter_map(|link| {
        Some((
            position(link.from, &link.need["unit"])?,
            position(link.to, &link.offer["unit"])?,
        ))
    }));

    let code = reached(&steps, code_starts);
    let apparatus = reached(&steps, apparatus_starts);
    let ends = firsts.iter().skip(1).copied().chain([code.len()]);
    firsts
        .iter()
        .zip(ends)
        .map(|(&first, end)| Reached {
            code: code[first..end].to_vec(),
            apparatus: apparatus[first..end].to_vec(),
        })
        .collect()
}

fn positions_of<'g>(units: &[Unit<'g>]) -> BTreeMap<&'g str, usize> {
    units
        .iter()
        .enumerate()
        .map(|(position, unit)| (unit.name, position))
        .collect()
}

/// The steps between units of one area that its graph holds.
fn steps_within(
    graph: &Graph,
    positions: &BTreeMap<&str, usize>,
    implementations: &Implementations,
) -> Vec<Step> {
    let mut steps = references(graph, positions, implementations);
    steps.extend(type_arguments(graph, positions));
    steps
}

fn implementations_of<'g>(
    profile: &StructureProfile,
    graph: &'g Graph,
    units: &[Unit],
    positions: &BTreeMap<&str, usize>,
) -> Implementations<'g> {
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

    let mut implementations = Implementations::new();
    for implementation in graph.entries("implementations") {
        let (Some(interface), Some(&target)) = (
            implementation["interface"].as_str(),
            implementation["unit"]
                .as_str()
                .and_then(|unit| positions.get(unit)),
        ) else {
            continue;
        };
        let found_at_start_up = implementation["interface_type"]
            .as_str()
            .is_some_and(|name| discovery.contains(name));
        let from_code_into_tests = positions
            .get(interface)
            .is_some_and(|&position| CODE_ROLES.contains(&units[position].role))
            && TEST_CODE_ROLES.contains(&units[target].role);
        if found_at_start_up
            || from_code_into_tests
            || reached_through_type_argument.contains(units[target].kind)
        {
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
    implementations
}

/// Every reference reaches what it names, and one that calls a member also reaches the
/// implementations of that member.
fn references(
    graph: &Graph,
    positions: &BTreeMap<&str, usize>,
    implementations: &Implementations,
) -> Vec<Step> {
    let mut steps = Vec::new();
    for reference in graph.entries("references") {
        let (Some(&from), Some(to)) = (
            reference["from"]
                .as_str()
                .and_then(|from| positions.get(from)),
            reference["to"].as_str(),
        ) else {
            continue;
        };
        steps.extend(positions.get(to).map(|&to| (from, to)));
        if let Some(member) = reference["member"].as_str() {
            let targets = implementations.get(&(to, member)).into_iter().flatten();
            steps.extend(targets.map(|&target| (from, target)));
        }
    }
    steps
}

/// A unit that names units under `reached_with` is reached from each of them.
fn type_arguments(graph: &Graph, positions: &BTreeMap<&str, usize>) -> Vec<Step> {
    let mut steps = Vec::new();
    for (position, unit) in graph.entries("units").iter().enumerate() {
        let arguments = unit["reached_with"].as_array().into_iter().flatten();
        steps.extend(
            arguments
                .filter_map(Json::as_str)
                .filter_map(|argument| positions.get(argument))
                .map(|&argument| (argument, position)),
        );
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
