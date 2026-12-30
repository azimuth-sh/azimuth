//! Patterns: the marks of a term in a pattern's text, and the assembly of each use into one
//! Requirement. Nothing assembled is written anywhere: the reader builds it in memory, and every
//! command reads the result.

use std::collections::BTreeSet;

use super::markdown;
use super::{Fill, Model, Scenario};
use crate::reading::ReadingError;

/// A term marked in italics, with the byte range of the word and its asterisks.
pub struct Mark {
    pub word: String,
    pub start: usize,
    pub end: usize,
}

/// The marked words of one line. A mark has no space next to its asterisks, so `2 * 3 * 4` holds
/// none, and `**` is not one.
pub fn marks(line: &str) -> Vec<Mark> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(offset) = line[from..].find('*') {
        let start = from + offset;
        let rest = &line[start + 1..];
        if rest.starts_with('*') {
            from = start + 2;
            continue;
        }
        let Some(length) = rest.find('*') else {
            break;
        };
        let word = &rest[..length];
        if word.is_empty() || word.starts_with([' ', '\t']) || word.ends_with([' ', '\t']) {
            from = start + 1;
            continue;
        }
        found.push(Mark { word: word.to_string(), start, end: start + 1 + length + 1 });
        from = start + 1 + length + 1;
    }
    found
}

/// A block of a pattern's text with its asterisks gone, and the filling in parentheses after the
/// first marked use of each term that has one. A marked word that names no filled term is
/// written without its asterisks, as any other word.
pub fn fill_block(lines: &[String], fills: &[Fill]) -> Vec<String> {
    let mut filled: BTreeSet<&str> = BTreeSet::new();
    lines
        .iter()
        .map(|line| {
            let mut text = String::new();
            let mut at = 0;
            for mark in marks(line) {
                text.push_str(&line[at..mark.start]);
                text.push_str(&mark.word);
                if let Some(fill) = fills.iter().find(|fill| fill.term == mark.word) {
                    if filled.insert(&fill.term) {
                        text.push_str(&format!(" ({})", fill.value));
                    }
                }
                at = mark.end;
            }
            text.push_str(&line[at..]);
            text
        })
        .collect()
}

/// The lines of a block without its declarations and without the blank lines at its ends.
pub fn prose(lines: &[String]) -> Vec<String> {
    let kept: Vec<&String> = lines
        .iter()
        .filter(|line| !markdown::leading_word(line).is_some_and(|(word, _)| markdown::is_declaration_word_in_pattern(word)))
        .collect();
    let start = kept.iter().position(|line| !line.trim().is_empty()).unwrap_or(kept.len());
    let end = kept.iter().rposition(|line| !line.trim().is_empty()).map_or(start, |end| end + 1);
    kept[start..end].iter().map(|line| line.to_string()).collect()
}

/// The claim a Check writes under its Scenario, or a pattern writes under a Scenario heading:
/// lines without the spaces and tabs that start them, and without blank lines at its ends.
pub fn claim_text(lines: &[String]) -> String {
    let trimmed: Vec<&str> = lines.iter().map(|line| line.trim_start_matches([' ', '\t'])).collect();
    let start = trimmed.iter().position(|line| !line.is_empty()).unwrap_or(trimmed.len());
    let end = trimmed.iter().rposition(|line| !line.is_empty()).map_or(start, |end| end + 1);
    trimmed[start..end].join("\n")
}

/// Gives each use its pattern's statement and Scenarios, and each Check with no prose under one
/// of those Scenarios the pattern's claim. A use whose pattern is missing is left as written,
/// and lint names it.
pub fn assemble(model: &mut Model, errors: &mut Vec<ReadingError>) {
    for index in 0..model.requirements.len() {
        let Some(name) = model.requirements[index].pattern.as_ref().map(|line| line.name.clone()) else {
            continue;
        };
        let Some(pattern) = model.patterns.iter().find(|pattern| pattern.name == name) else {
            continue;
        };
        let (file, fills) = (model.requirements[index].file.clone(), model.requirements[index].fills.clone());
        let own: Vec<Scenario> = std::mem::take(&mut model.requirements[index].scenarios)
            .into_iter()
            .filter(|scenario| {
                let clash = pattern.requirement.has_scenario(&scenario.id);
                if clash {
                    let message = format!(
                        "the Scenario `{}` has the id of a Scenario of the pattern `{name}`. A use only adds Scenarios, so give its own another id; a use that needs one of the pattern's gone shows the pattern holds two promises",
                        scenario.id
                    );
                    errors.push(ReadingError::new("duplicate id", &file, scenario.line, message));
                }
                !clash
            })
            .collect();
        let fills = &fills;
        let statement = fill_block(&prose(&pattern.requirement.text), fills);
        let mut reasons = fill_block(&pattern.requirement.reasons, fills);
        let mut scenarios: Vec<Scenario> = pattern
            .requirement
            .scenarios
            .iter()
            .map(|scenario| Scenario {
                id: scenario.id.clone(),
                line: scenario.line,
                from_pattern: true,
                text: fill_block(&prose(&scenario.text), fills),
                context: Vec::new(),
            })
            .collect();
        scenarios.extend(own);

        let mut taken: Vec<(usize, String, String)> = Vec::new();
        for (position, check) in model.checks.iter().enumerate() {
            if check.requirement != model.requirements[index].id || !check.claim.is_empty() || !pattern.requirement.has_scenario(&check.scenario) {
                continue;
            }
            let claim = pattern.claims.iter().find(|claim| claim.scenario == check.scenario).map(|claim| claim.text()).filter(|text| !text.is_empty());
            match claim {
                Some(text) => taken.push((position, fill_block(&text.lines().map(str::to_string).collect::<Vec<_>>(), fills).join("\n"), pattern.name.clone())),
                None => {
                    let message = format!(
                        "the Check `{}` has no prose, and the pattern `{}` gives its Scenario `{}` no claim to take. Write the claim of the Check under its `Suite:` line, or give the Scenario a claim in the pattern's verification.md",
                        check.id, pattern.name, check.scenario
                    );
                    errors.push(ReadingError::new("claim", &check.file, check.line, message));
                }
            }
        }
        for (position, claim, pattern_name) in taken {
            model.checks[position].claim = claim;
            model.checks[position].pattern = Some(pattern_name);
        }
        model.requirements[index].statement = statement;
        reasons.append(&mut model.requirements[index].reasons);
        model.requirements[index].reasons = reasons;
        model.requirements[index].scenarios = scenarios;
    }
}
