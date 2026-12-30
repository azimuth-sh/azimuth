//! The line forms of `realization.md`: a shared part, then an entry per Requirement. A heading
//! other than a Requirement's, a choice with its reason and any other line are prose.

use super::markdown::{self, StructureWord};
use super::{FolderKind, Model, ModelFolder};

#[derive(Debug)]
pub struct Realization {
    pub home: Home,
    pub file: String,
    /// The lines before the first Requirement heading.
    pub shared: Vec<RealizationLine>,
    pub entries: Vec<Entry>,
}

/// The folder a `realization.md` stands in. A pattern is named by the path of its folder.
#[derive(Debug, Clone, PartialEq)]
pub enum Home {
    Folder(ModelFolder),
    Pattern(String),
}

#[derive(Debug)]
pub struct Entry {
    /// As the heading writes it, which may name no Requirement; lint compares them.
    pub requirement: String,
    pub line: u64,
    pub lines: Vec<RealizationLine>,
    /// Every line below the heading as written, prose and choices with their reasons included.
    pub text: Vec<String>,
}

#[derive(Debug)]
pub struct RealizationLine {
    pub word: LineWord,
    pub value: String,
    pub line: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LineWord {
    Unit,
    Kind,
    Link,
    Resource,
    Mechanism,
    Search,
}

impl LineWord {
    fn read(word: &str) -> Option<LineWord> {
        match word {
            "Unit" => Some(LineWord::Unit),
            "Kind" => Some(LineWord::Kind),
            "Link" => Some(LineWord::Link),
            "Resource" => Some(LineWord::Resource),
            "Mechanism" => Some(LineWord::Mechanism),
            "Search" => Some(LineWord::Search),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            LineWord::Unit => "Unit",
            LineWord::Kind => "Kind",
            LineWord::Link => "Link",
            LineWord::Resource => "Resource",
            LineWord::Mechanism => "Mechanism",
            LineWord::Search => "Search",
        }
    }

    /// Only these name owned code. The others name what the code relies on or what is watched.
    fn is_root(self) -> bool {
        matches!(self, LineWord::Unit | LineWord::Kind)
    }
}

/// A declaration of another model file, which has no meaning in this one.
pub(super) struct MisplacedLine<'t> {
    pub word: &'t str,
    /// The heading it stands under, `None` in the shared part.
    pub requirement: Option<String>,
    pub line: u64,
}

pub(super) fn parse<'t>(text: &'t str, home: Home, file: &str) -> (Realization, Vec<MisplacedLine<'t>>) {
    let mut realization = Realization { home, file: file.to_string(), shared: Vec::new(), entries: Vec::new() };
    let mut misplaced = Vec::new();
    // The indentation of the open choice: the lines indented further hold its reason, whatever
    // word starts them. Only `Reason:` is reported there too: a choice gives its reason in its own
    // words, and the field belongs to a Requirement.
    let mut choice: Option<usize> = None;
    for (index, raw) in text.lines().enumerate() {
        let line = index as u64 + 1;
        let indent = raw.len() - raw.trim_start().len();
        let in_choice = choice.is_some_and(|opened| indent > opened || raw.trim().is_empty());
        if in_choice || markdown::structure_heading(raw).is_none_or(|(word, _)| word != StructureWord::Requirement) {
            if let Some(entry) = realization.entries.last_mut() {
                entry.text.push(raw.to_string());
            }
        }
        if in_choice {
            if let Some((word @ "Reason", _)) = markdown::leading_word(raw) {
                let requirement = realization.entries.last().map(|entry| entry.requirement.clone());
                misplaced.push(MisplacedLine { word, requirement, line });
            }
            continue;
        }
        choice = raw.trim_start().starts_with("- Choice:").then_some(indent);
        if let Some((StructureWord::Requirement, id)) = markdown::structure_heading(raw) {
            realization.entries.push(Entry { requirement: id.to_string(), line, lines: Vec::new(), text: Vec::new() });
            continue;
        }
        let Some((word, value)) = markdown::leading_word(raw) else {
            continue;
        };
        if matches!(word, "Reason" | "Checks" | "Review" | "Reuse" | "Suite" | "Focus" | "Context" | "Pattern" | "Fill") {
            let requirement = realization.entries.last().map(|entry| entry.requirement.clone());
            misplaced.push(MisplacedLine { word, requirement, line });
        } else if let Some(word) = LineWord::read(word) {
            let read = RealizationLine { word, value: value.trim_matches([' ', '\t']).to_string(), line };
            match realization.entries.last_mut() {
                Some(entry) => entry.lines.push(read),
                None => realization.shared.push(read),
            }
        }
    }
    (realization, misplaced)
}

impl Model {
    /// Whether the `realization.md` of the Requirement's own folder names where its code starts.
    /// The shared part of a mechanism does so for each of its Requirements.
    pub fn has_root(&self, home: &Home, requirement: &str) -> bool {
        let shared_counts = matches!(home, Home::Folder(folder) if folder.kind == FolderKind::Mechanism);
        self.realizations.iter().filter(|realization| realization.home == *home).any(|realization| {
            let shared = realization.shared.iter().filter(|_| shared_counts);
            let entries = realization.entries.iter().filter(|entry| entry.requirement == requirement);
            shared.chain(entries.flat_map(|entry| &entry.lines)).any(|line| line.word.is_root())
        })
    }
}
