//! The model: Requirements and Scenarios from `intent.md`, Checks from `verification.md`,
//! in capability folders at any depth under `azimuth/capabilities/` and in mechanism folders at
//! any depth under `azimuth/mechanisms/`, and roots from `realization.md` in all of these and in
//! patterns. `README.md` is prose.

mod condition;
mod keys;
mod markdown;
mod patterns;
mod reader;
mod realization;
mod search;
mod sections;

pub use condition::{read_reported, Condition, ContextLine, Literal};
pub use markdown::is_valid_id;
pub use patterns::{fill_block, marks, prose};
pub use reader::read;
pub use realization::{Home, LineWord, Realization, RealizationLine};
pub use search::{Scope, Search};
pub use sections::{claim_section, requirement_sections, scenarios_section, trimmed_section, Lines};

pub const CAPABILITIES_FOLDER: &str = "azimuth/capabilities";
pub const MECHANISMS_FOLDER: &str = "azimuth/mechanisms";
pub const PATTERNS_FOLDER: &str = "azimuth/patterns";
pub const KEY_FILE: &str = "azimuth/execution-context.toml";

/// The words that make a line a declaration when they start it, followed by a colon.
pub const DECLARATION_WORDS: [&str; 9] = [
    "Reason", "Context", "Checks", "Review", "Focus", "Reuse", "Suite", "Pattern", "Fill",
];

/// `Term` is one more in a pattern, where its lines stand above the first heading.
pub const PATTERN_DECLARATION_WORDS: [&str; 10] = [
    "Reason", "Context", "Checks", "Review", "Focus", "Reuse", "Suite", "Pattern", "Fill", "Term",
];

/// The declarations of required evidence. Only these are read above the first Requirement
/// heading of a `verification.md`.
pub const EVIDENCE_WORDS: [&str; 3] = ["Checks", "Review", "Focus"];

#[derive(Debug, Default)]
pub struct Model {
    pub keys: Vec<Key>,
    pub requirements: Vec<Requirement>,
    /// In the order of their folders' paths. A pattern's Requirement is not among `requirements`:
    /// totals and the reading commands count Requirements of capabilities and mechanisms.
    pub patterns: Vec<Pattern>,
    pub checks: Vec<Check>,
    pub realizations: Vec<Realization>,
    /// The path of every folder below `azimuth/mechanisms/`, which is how a `Mechanism:` line
    /// names one. A folder is a mechanism before it declares a Requirement.
    pub mechanisms: Vec<String>,
    /// Requirement and Scenario headings of `verification.md`, which must name ids of
    /// `intent.md`. Lint compares them.
    pub verification_headings: Vec<VerificationHeading>,
    /// Lines whose first word nearly spells a declaration word.
    pub slips: Vec<Slip>,
    /// `Reason:` lines that give no Requirement a reason, which lint names.
    pub stray_reasons: Vec<StrayReason>,
}

#[derive(Debug)]
pub struct Key {
    pub name: String,
    pub kind: KeyType,
    pub components: Vec<String>,
}

#[derive(Debug)]
pub enum KeyType {
    Boolean,
    OneOf(Vec<String>),
    Number,
}

#[derive(Debug)]
pub struct Requirement {
    pub id: String,
    /// Where the Requirement is declared. A pattern's Requirement has its own folder in
    /// `Pattern`, and nothing reads this one for it.
    pub folder: ModelFolder,
    pub file: String,
    pub line: u64,
    /// For a use, with its pattern's part in it.
    pub evidence: Evidence,
    /// The `Review:` line under the Requirement's own heading that asks for the most reviewers,
    /// which lint compares with a pattern's: `evidence` no longer tells the two apart.
    pub own_review: Option<ReviewLine>,
    /// The lines between the heading and the first Scenario, which `azimuth change diff` compares.
    pub text: Vec<String>,
    /// The texts of the `Reason:` lines; for a use, its pattern's first.
    pub reasons: Vec<String>,
    /// The `Context:` lines between the heading and the first Scenario.
    pub context: Vec<ContextLine>,
    /// The Scenarios of the pattern it uses, then its own.
    pub scenarios: Vec<Scenario>,
    /// The `Pattern:` line, which makes the Requirement a use.
    pub pattern: Option<PatternLine>,
    pub fills: Vec<Fill>,
    /// For a use whose pattern is read: the pattern's statement, each term followed by its filling.
    pub statement: Vec<String>,
}

/// The two kinds of folder that declare Requirements and Checks with the same files.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FolderKind {
    Capability,
    Mechanism,
}

impl FolderKind {
    pub fn root(self) -> &'static str {
        match self {
            FolderKind::Capability => CAPABILITIES_FOLDER,
            FolderKind::Mechanism => MECHANISMS_FOLDER,
        }
    }

    /// The field that holds the folder path in a document.
    pub fn field(self) -> &'static str {
        match self {
            FolderKind::Capability => "capability",
            FolderKind::Mechanism => "mechanism",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModelFolder {
    pub kind: FolderKind,
    /// Below the root of its kind, empty for the root itself.
    pub path: String,
}

impl ModelFolder {
    pub fn location(&self) -> String {
        if self.path.is_empty() {
            self.kind.root().to_string()
        } else {
            format!("{}/{}", self.kind.root(), self.path)
        }
    }

    pub fn child(&self, name: &str) -> ModelFolder {
        let path = if self.path.is_empty() { name.to_string() } else { format!("{}/{name}", self.path) };
        ModelFolder { kind: self.kind, path }
    }

    /// Whether `other` is this folder or is nested in it, which is how far a declaration at the
    /// top of this folder reaches.
    pub fn holds(&self, other: &ModelFolder) -> bool {
        self.kind == other.kind
            && (self.path.is_empty() || other.path.strip_prefix(&self.path).is_some_and(|rest| rest.is_empty() || rest.starts_with('/')))
    }
}

/// What the declarations of `verification.md` require of one Requirement, from every level.
#[derive(Debug, Default, PartialEq)]
pub struct Evidence {
    /// Whether each Scenario must have a Check.
    pub checks: bool,
    /// How many reviewers the required review asks for, `None` when no review is required.
    pub reviewers: Option<u64>,
    /// The questions of the `Focus:` lines, sorted so that the level a line stands at changes
    /// nothing.
    pub focus: Vec<String>,
}

impl Evidence {
    /// A pattern promises its rigor for every use, so a use never requires less than it.
    fn take_from_pattern(&mut self, pattern: &Evidence) {
        self.checks |= pattern.checks;
        self.reviewers = self.reviewers.max(pattern.reviewers);
    }
}

#[derive(Debug)]
pub struct ReviewLine {
    pub reviewers: u64,
    pub file: String,
    pub line: u64,
}

#[derive(Debug)]
pub struct PatternLine {
    pub name: String,
    pub line: u64,
}

#[derive(Debug, Clone)]
pub struct Fill {
    pub term: String,
    pub value: String,
    pub line: u64,
}

/// A folder of `azimuth/patterns/` with an `intent.md`.
#[derive(Debug)]
pub struct Pattern {
    pub name: String,
    pub folder: String,
    pub file: String,
    pub terms: Vec<Term>,
    /// The pattern's one Requirement as written, its terms marked and unfilled.
    pub requirement: Requirement,
    /// What `verification.md` says under each Scenario heading, in the file's order.
    pub claims: Vec<Claim>,
}

#[derive(Debug)]
pub struct Term {
    pub name: String,
    pub line: u64,
}

/// The lines under a Scenario heading of a pattern's `verification.md`.
#[derive(Debug)]
pub struct Claim {
    pub scenario: String,
    pub file: String,
    /// The line of the heading; line `line + 1 + i` holds `lines[i]`.
    pub line: u64,
    pub lines: Vec<String>,
}

impl Claim {
    pub fn text(&self) -> String {
        patterns::claim_text(&self.lines)
    }
}

#[derive(Debug)]
pub struct Scenario {
    pub id: String,
    pub line: u64,
    /// Whether the Scenario stands in the pattern the Requirement uses.
    pub from_pattern: bool,
    /// The lines below the heading, up to the next heading.
    pub text: Vec<String>,
    pub context: Vec<ContextLine>,
}

#[derive(Debug)]
pub struct Check {
    pub id: String,
    pub requirement: String,
    pub scenario: String,
    /// For a Check with no prose under a Scenario of a pattern, the pattern's claim with the
    /// fillings of the use.
    pub claim: String,
    /// The pattern whose claim the Check takes.
    pub pattern: Option<String>,
    pub reuse: Option<Reuse>,
    /// `None` only until the project file is compared with the model, which makes it a reading error.
    pub suite: Option<DeclaredSuite>,
    pub file: String,
    pub line: u64,
}

/// The suite a Check's `Suite:` line names, and the line it stands on.
#[derive(Debug, Clone)]
pub struct DeclaredSuite {
    pub name: String,
    pub line: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ReuseValue {
    Never,
}

impl ReuseValue {
    pub fn as_str(&self) -> &'static str {
        match self {
            ReuseValue::Never => "never",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Reuse {
    pub value: ReuseValue,
    pub reason: String,
}

#[derive(Debug)]
pub struct VerificationHeading {
    pub file: String,
    pub line: u64,
    pub requirement: String,
    pub scenario: Option<String>,
}

#[derive(Debug)]
pub struct StrayReason {
    pub file: String,
    pub line: u64,
    pub place: StrayPlace,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StrayPlace {
    /// Under a Scenario heading of an `intent.md`.
    Scenario,
    /// In a `verification.md` or a `realization.md`.
    OutsideIntent,
}

#[derive(Debug)]
pub struct Slip {
    pub file: String,
    pub line: u64,
    pub word: String,
    pub declaration: &'static str,
}

impl Model {
    pub fn requirement(&self, id: &str) -> Option<&Requirement> {
        self.requirements.iter().find(|requirement| requirement.id == id)
    }

    pub fn pattern(&self, name: &str) -> Option<&Pattern> {
        self.patterns.iter().find(|pattern| pattern.name == name)
    }

    pub fn pattern_of_requirement(&self, id: &str) -> Option<&Pattern> {
        self.patterns.iter().find(|pattern| pattern.requirement.id == id)
    }

    /// The pattern a use names. When two patterns share a name the first folder in path order is the one.
    pub fn pattern_used_by(&self, requirement: &Requirement) -> Option<&Pattern> {
        self.pattern(&requirement.pattern.as_ref()?.name)
    }

    pub fn uses_of<'m>(&'m self, pattern: &'m Pattern) -> impl Iterator<Item = &'m Requirement> + 'm {
        self.requirements.iter().filter(move |requirement| self.pattern_used_by(requirement).is_some_and(|used| std::ptr::eq(used, pattern)))
    }

    pub fn check(&self, id: &str) -> Option<&Check> {
        self.checks.iter().find(|check| check.id == id)
    }

    /// What the Check runs under: its Requirement's lines, then its Scenario's own. A Scenario
    /// that the Requirement does not declare adds nothing; lint names that heading.
    pub fn condition_of(&self, check: &Check) -> Condition {
        let mut condition = Condition::default();
        if let Some(requirement) = self.requirement(&check.requirement) {
            condition.extend(&requirement.context);
            if let Some(scenario) = requirement.scenarios.iter().find(|scenario| scenario.id == check.scenario) {
                condition.extend(&scenario.context);
            }
        }
        condition
    }

    pub fn checks_of<'m>(&'m self, requirement: &'m str, scenario: &'m str) -> impl Iterator<Item = &'m Check> + 'm {
        self.checks.iter().filter(move |check| check.requirement == requirement && check.scenario == scenario)
    }
}

impl Requirement {
    pub fn has_scenario(&self, id: &str) -> bool {
        self.scenarios.iter().any(|scenario| scenario.id == id)
    }
}
