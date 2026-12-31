//! What a review watches of the code of one repository: the owned code that the roots reach and the
//! apparatus that the tests of the Checks reach.

use std::collections::BTreeSet;

use super::{Cause, CodeParts, GLOBAL_ROLE, SETUP_ROLE};
use crate::markers::Marker;
use crate::project::Suite;
use crate::verdicts::{place_in_another_area, APPARATUS_ROLE, OPERATION_ROLE};

/// Owned code stops at these roles unless a root names the unit.
const STOPPING_ROLES: [&str; 3] = [GLOBAL_ROLE, "shared", OPERATION_ROLE];

pub struct UnitFacts<'a> {
    pub area: &'a str,
    pub kind: &'a str,
    pub role: &'a str,
    pub name: &'a str,
    pub files: &'a [&'a str],
}

impl<'a> CodeParts<'a> {
    pub fn unit(&self, unit: usize) -> UnitFacts<'_> {
        let held = &self.units.all[unit];
        UnitFacts {
            area: &self.graphs[self.area_of(unit)].area,
            kind: held.kind,
            role: held.role,
            name: held.name,
            files: &held.files,
        }
    }

    /// The units of one area that pass the test. An area with no graph has none.
    pub fn units_where(&self, area: &str, wanted: impl Fn(&UnitFacts) -> bool) -> Vec<usize> {
        (0..self.units.all.len())
            .filter(|&unit| {
                let facts = self.unit(unit);
                facts.area == area && wanted(&facts)
            })
            .collect()
    }

    /// The units that the roots name, those that they reach by reference, and the setup groups that
    /// register them or list them as a start task.
    pub fn owned(&self, roots: &BTreeSet<usize>) -> BTreeSet<usize> {
        let mut owned: BTreeSet<usize> = roots.iter().copied().filter(|&unit| self.units.all[unit].role != GLOBAL_ROLE).collect();
        let mut open: Vec<usize> = owned.iter().copied().collect();
        while let Some(from) = open.pop() {
            for to in self.referenced_by(from) {
                if !STOPPING_ROLES.contains(&self.units.all[to].role) && owned.insert(to) {
                    open.push(to);
                }
            }
        }
        let joined = self.owning_setups(&owned);
        owned.extend(joined);
        owned
    }

    /// What one unit references, through a link never.
    fn referenced_by(&self, unit: usize) -> impl Iterator<Item = usize> + '_ {
        self.leaving[unit]
            .iter()
            .map(|&position| &self.steps[position])
            .filter(|step| !matches!(step.cause, Cause::Link { .. }))
            .map(|step| step.to)
    }

    /// A start task is a setup that another setup references, so a group is a setup that none
    /// references, with its start tasks. What a start task calls does not bring the group in.
    fn owning_setups(&self, owned: &BTreeSet<usize>) -> BTreeSet<usize> {
        let is_setup = |unit: usize| self.units.all[unit].role == SETUP_ROLE;
        let setups: Vec<usize> = (0..self.units.all.len()).filter(|&unit| is_setup(unit)).collect();
        let start_tasks: BTreeSet<usize> = setups
            .iter()
            .flat_map(|&setup| self.referenced_by(setup).filter(move |&to| to != setup && is_setup(to)))
            .collect();
        let mut joined = BTreeSet::new();
        for &setup in setups.iter().filter(|setup| !start_tasks.contains(setup)) {
            let mut group = BTreeSet::from([setup]);
            let mut open = vec![setup];
            while let Some(from) = open.pop() {
                for to in self.referenced_by(from).filter(|&to| is_setup(to)) {
                    if group.insert(to) {
                        open.push(to);
                    }
                }
            }
            let registers = self
                .referenced_by(setup)
                .any(|used| !is_setup(used) && self.units.all[used].role != GLOBAL_ROLE && owned.contains(&used));
            let lists = group.iter().any(|task| *task != setup && owned.contains(task));
            if registers || lists {
                joined.extend(group);
            }
        }
        joined
    }

    /// Everything that the tests of the markers run, with what the suite loads. A marker that
    /// enrolls no test adds nothing.
    pub fn reached_by_tests(&self, suite: &Suite, markers: &[&Marker]) -> BTreeSet<usize> {
        let enrolling: Vec<&Marker> = markers.iter().copied().filter(|marker| !self.enrolled_by(marker).is_empty()).collect();
        let Some(selected) = self.selected(&enrolling).filter(|selected| !selected.is_empty()) else {
            return BTreeSet::new();
        };
        let loaded = (0..self.units.all.len()).filter(|&unit| self.units.all[unit].files.iter().any(|file| suite.loads_file(file)));
        self.closure(suite, selected.keys().copied().chain(loaded).collect(), &selected, false)
    }

    /// Whether the unit is apparatus whose kind declares that it decides what a test observes.
    pub fn is_measuring(&self, unit: usize) -> bool {
        let held = &self.units.all[unit];
        let profile = self.units.areas[self.area_of(unit)].0;
        held.role == APPARATUS_ROLE && profile.kinds.iter().any(|kind| kind.name == held.kind && kind.measuring)
    }

    /// The files of other areas that the units reference. Where the builder of such an area failed,
    /// nothing names the unit there.
    pub fn referenced_files(&self, units: &BTreeSet<usize>) -> BTreeSet<&'a str> {
        units
            .iter()
            .flat_map(|&unit| {
                let name = self.units.all[unit].name;
                self.graphs[self.area_of(unit)]
                    .entries("references")
                    .iter()
                    .filter(move |reference| reference["from"] == name)
                    .filter_map(|reference| place_in_another_area(reference).map(|(file, _)| file))
            })
            .collect()
    }
}
