//! The line ranges of the sections of a model file, which a review watches as raw text.

use super::markdown::{self, StructureWord};

/// The first and the last line of a section, counted from 1.
#[derive(Clone, Copy, Debug)]
pub struct Lines {
    pub first: u64,
    pub last: u64,
}

/// The lines `first` to `last` without the blank ones at both ends, or `None` when all are blank.
pub fn trimmed_section(text: &str, first: u64, last: u64) -> Option<Lines> {
    let mut written = (1u64..)
        .zip(text.lines())
        .filter(|(line, content)| (first..=last).contains(line) && !content.trim().is_empty())
        .map(|(line, _)| line);
    let first = written.next()?;
    Some(Lines { first, last: written.last().unwrap_or(first) })
}

/// The lines of each heading that `starts` picks, up to the next heading that `ends` picks.
fn headed(text: &str, starts: impl Fn(u64, StructureWord, &str) -> bool, ends: impl Fn(StructureWord) -> bool) -> Vec<Lines> {
    let headings: Vec<(u64, StructureWord, &str)> = (1u64..)
        .zip(text.lines())
        .filter_map(|(line, content)| markdown::structure_heading(content).map(|(word, id)| (line, word, id)))
        .collect();
    headings
        .iter()
        .enumerate()
        .filter(|(_, &(line, word, id))| starts(line, word, id))
        .filter_map(|(at, &(line, ..))| {
            let next = headings[at + 1..].iter().find(|(_, word, _)| ends(*word));
            trimmed_section(text, line, next.map_or(u64::MAX, |(next, ..)| next - 1))
        })
        .collect()
}

/// The Requirement's heading in an `intent.md` or a `verification.md`, with all below it.
pub fn requirement_sections(text: &str, id: &str) -> Vec<Lines> {
    headed(
        text,
        |_, word, named| word == StructureWord::Requirement && named == id,
        |word| word == StructureWord::Requirement,
    )
}

/// The Scenarios of a pattern's one Requirement.
pub fn scenarios_section(text: &str) -> Option<Lines> {
    let first = (1u64..)
        .zip(text.lines())
        .find(|(_, content)| markdown::structure_heading(content).is_some_and(|(word, _)| word == StructureWord::Scenario))?
        .0;
    trimmed_section(text, first, u64::MAX)
}

/// The claim under the Scenario heading that stands on `line`.
pub fn claim_section(text: &str, line: u64) -> Option<Lines> {
    headed(text, |at, _, _| at == line, |_| true).into_iter().next()
}
