//! The links of the harness log that no need finder read from the test that reached them.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value as Json};

use super::{CodeParts, APPARATUS_ROLE, TEST_ROLE};
use crate::harness::{ServedLink, TestLinks};
use crate::links;
use crate::markers::Marker;
use crate::project::Suite;

/// A test of a graph, by the position of its unit and the file and first line it stands at.
pub type TestPlace = (usize, String, u64);

/// A link that a test reached and that no need finder read from it.
pub struct Unread {
    pub test: String,
    pub at: TestPlace,
    pub link: ServedLink,
}

/// The tests of the graphs that one Check's markers enroll and the links its latest result holds.
pub struct Logged<'m> {
    pub markers: Vec<&'m Marker>,
    pub log: Vec<TestLinks>,
}

fn place(unit: usize, test: &Json) -> TestPlace {
    (unit, test["file"].as_str().unwrap_or_default().to_string(), test["first_line"].as_u64().unwrap_or(1))
}

/// Whether one of the lines declares or calls a function of this name.
fn names_function(lines: &str, name: &str) -> bool {
    let is_word = |character: char| character.is_alphanumeric() || character == '_';
    lines.match_indices(name).any(|(at, _)| {
        !lines[..at].chars().next_back().is_some_and(is_word)
            && lines[at + name.len()..].trim_start().starts_with(['(', '<'])
    })
}

impl<'a> CodeParts<'a> {
    /// The unread links of the Checks of one suite. `read` gives the text of a file of the
    /// repository.
    pub fn unread_links(&self, suite: &'a Suite, logged: &[Logged], read: &dyn Fn(&str) -> Option<String>) -> Vec<Unread> {
        let mut found = BTreeMap::new();
        for check in logged {
            let enrolled: Vec<(usize, &'a Json)> = check.markers.iter().flat_map(|marker| self.enrolled_by(marker)).collect();
            for entry in &check.log {
                let tests = self.tests_named(&enrolled, &entry.test, read);
                let Some(&(unit, test)) = tests.first() else {
                    continue;
                };
                let needs = self.needs_of(suite, &tests);
                for link in &entry.links {
                    let offer = json!({ "kind": link.kind, "address": link.address });
                    let is_read = needs.iter().any(|(kind, address)| {
                        let need = json!({ "kind": kind.unwrap_or(&link.kind), "address": address });
                        links::meets(&need, &offer)
                    });
                    if !is_read {
                        let unread = Unread { test: entry.test.clone(), at: place(unit, test), link: link.clone() };
                        found.insert((unread.at.clone(), link.clone()), unread);
                    }
                }
            }
        }
        found.into_values().collect()
    }

    /// Whether the markers enroll one of the tests at these places.
    pub fn enrolls_any(&self, markers: &[&Marker], places: &BTreeSet<TestPlace>) -> bool {
        markers
            .iter()
            .flat_map(|marker| self.enrolled_by(marker))
            .any(|(unit, test)| places.contains(&place(unit, test)))
    }

    /// The tests that a test name of an adapter's report stands for. A graph names no test, so the
    /// name is matched with the unit or with the function that the test's lines hold. Where neither
    /// tells, all the enrolled tests stand for it.
    fn tests_named(&self, enrolled: &[(usize, &'a Json)], name: &str, read: &dyn Fn(&str) -> Option<String>) -> Vec<(usize, &'a Json)> {
        let unit_name = |unit: usize| self.units.all[unit].name;
        let of_unit: Vec<_> = enrolled.iter().copied().filter(|&(unit, _)| unit_name(unit) == name).collect();
        if !of_unit.is_empty() {
            return of_unit;
        }
        let mut segments = name.rsplit(['.', ':', '+']).filter(|segment| !segment.is_empty());
        let function = segments.next().unwrap_or(name);
        let holder = segments.next();
        let mut named: Vec<_> = enrolled
            .iter()
            .copied()
            .filter(|(_, test)| {
                let (Some(file), Some(first), Some(last)) = (test["file"].as_str(), test["first_line"].as_u64(), test["last_line"].as_u64()) else {
                    return false;
                };
                let lines: Vec<String> = read(file)
                    .unwrap_or_default()
                    .lines()
                    .skip(first.saturating_sub(1) as usize)
                    .take((last + 1).saturating_sub(first) as usize)
                    .map(str::to_string)
                    .collect();
                names_function(&lines.join("\n"), function)
            })
            .collect();
        let held = |unit: usize| holder.is_some_and(|holder| unit_name(unit).rsplit('.').next() == Some(holder));
        if named.iter().any(|&(unit, _)| held(unit)) {
            named.retain(|&(unit, _)| held(unit));
        }
        if named.is_empty() {
            return enrolled.to_vec();
        }
        named
    }

    /// The needs that the finders read from these tests and from the apparatus they reach, each
    /// with its link kind where the graph says it.
    fn needs_of(&self, suite: &'a Suite, tests: &[(usize, &'a Json)]) -> Vec<(Option<&'a str>, &'a str)> {
        let mut by_unit: BTreeMap<usize, Vec<&'a Json>> = BTreeMap::new();
        for &(unit, test) in tests {
            by_unit.entry(unit).or_default().push(test);
        }
        let selected: BTreeMap<_, _> = by_unit.iter().map(|(&unit, tests)| (unit, self.selection(unit, tests))).collect();
        let reached = self.closure(suite, selected.keys().copied().collect(), &selected, false);
        let mut needs = Vec::new();
        for unit in reached {
            let of_unit = |need: &&'a Json| need["unit"] == self.units.all[unit].name;
            let graph = self.graphs[self.area_of(unit)];
            let held: Vec<&'a Json> = match selected.get(&unit) {
                Some(test) => {
                    let listed = |address: &str| test.needs.iter().any(|need| need["address"] == address);
                    needs.extend(test.addresses.iter().filter(|address| !listed(address)).map(|&address| (None, address)));
                    test.needs.clone()
                }
                None if [TEST_ROLE, APPARATUS_ROLE].contains(&self.units.all[unit].role) => {
                    graph.entries("needs").iter().filter(of_unit).collect()
                }
                None => continue,
            };
            needs.extend(held.iter().filter_map(|need| Some((need["kind"].as_str(), need["address"].as_str()?))));
        }
        needs
    }

    /// Whether the test stands in a managed folder.
    pub fn is_managed(&self, at: &TestPlace) -> bool {
        let (profile, _) = self.units.areas[self.area_of(at.0)];
        profile.manages(&at.1)
    }
}
