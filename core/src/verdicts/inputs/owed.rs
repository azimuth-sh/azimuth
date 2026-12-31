//! Why a changed file owes a Check.

use super::{CodeParts, Inputs, APPARATUS_ROLE, GLOBAL_ROLE, TEST_ROLE};
use crate::state::Why;

/// A reason with the area and the name of each unit that gives it.
pub type Reason = (Why, Vec<(String, String)>);

impl CodeParts<'_> {
    /// The area and the name of each unit that holds the file.
    pub fn units_holding(&self, path: &str) -> Vec<(String, String)> {
        self.named_units(&self.positions_holding(path))
    }

    fn positions_holding(&self, path: &str) -> Vec<usize> {
        (0..self.units.all.len())
            .filter(|&unit| self.units.all[unit].files.contains(&path))
            .collect()
    }

    fn named_units(&self, units: &[usize]) -> Vec<(String, String)> {
        units
            .iter()
            .map(|&unit| {
                let area = self.graphs[self.area_of(unit)].area.clone();
                (area, self.units.all[unit].name.to_string())
            })
            .collect()
    }

    fn is_outside_managed(&self, unit: usize, path: &str) -> bool {
        !self.units.areas[self.area_of(unit)].0.manages(path)
    }

    fn is_of_failed_area(&self, path: &str) -> bool {
        self.area_holding(path)
            .is_some_and(|area| self.failed_areas.iter().any(|failed| failed == area))
    }

    fn is_schema(&self, unit: usize) -> bool {
        let (profile, _) = self.units.areas[self.area_of(unit)];
        profile
            .kinds
            .iter()
            .any(|kind| kind.schema && kind.name == self.units.all[unit].kind)
    }
}

impl Inputs<'_, '_> {
    /// Why an edit of this input owes the Check.
    pub fn why(&self, path: &str) -> Vec<Reason> {
        let parts = self.parts;
        let holding = parts.positions_holding(path);
        let of_all = |why| vec![(why, parts.named_units(&holding))];
        if self.suite.loads_file(path) {
            return of_all(Why::Loaded);
        }
        if holding
            .iter()
            .any(|&unit| parts.is_outside_managed(unit, path))
        {
            return of_all(Why::Fallback);
        }
        let of_part: Vec<Reason> = holding
            .iter()
            .filter(|unit| self.part.contains(unit))
            .map(|&unit| (self.why_of_unit(unit), parts.named_units(&[unit])))
            .collect();
        if !of_part.is_empty() {
            return of_part;
        }
        let referenced = if self.global_files.contains(path) {
            Some(Why::Global)
        } else {
            self.files.contains(path).then_some(Why::Reached)
        };
        if let Some(why) = referenced {
            let mut reasons = of_all(why);
            // The file has no graph, so it takes the fallback beside the reason of the unit that
            // references it.
            if parts.is_of_failed_area(path) {
                reasons.extend(of_all(Why::Fallback));
            }
            return reasons;
        }
        // The suite's adapter loads the file that pins it.
        if self.pin.as_deref() == Some(path) {
            return of_all(Why::Loaded);
        }
        if parts
            .readers(path)
            .iter()
            .any(|reader| self.part.contains(reader))
        {
            return of_all(Why::ReadBy);
        }
        of_all(Why::Fallback)
    }

    fn why_of_unit(&self, unit: usize) -> Why {
        let role = self.parts.units.all[unit].role;
        let is_global =
            role == GLOBAL_ROLE || self.unit_parts[&unit].contains(crate::fingerprint::GLOBAL);
        if self.parts.is_schema(unit) {
            Why::Schema
        } else if is_global {
            Why::Global
        } else if self.joined.contains(&unit) {
            Why::Setup
        } else if [TEST_ROLE, APPARATUS_ROLE].contains(&role) {
            Why::Test
        } else {
            Why::Reached
        }
    }
}
