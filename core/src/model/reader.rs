//! Reads the model files. Every command reads the model through this one reader, so a reading
//! error has the same words in every command.


use super::condition;
use super::markdown::{self, StructureWord};
use super::realization::{self, Home, LineWord, MisplacedLine};
use super::{
    Check, Claim, ContextLine, DeclaredSuite, Evidence, Fill, FolderKind, Model, ModelFolder,
    Pattern, PatternLine, Requirement, Reuse, ReuseValue, ReviewLine, Scenario, Slip, StrayPlace, StrayReason, Term,
    VerificationHeading, DECLARATION_WORDS, EVIDENCE_WORDS, PATTERNS_FOLDER,
    PATTERN_DECLARATION_WORDS, Search,
};
use crate::reading::ReadingError;
use crate::source::Source;

/// The model of the tree, and every reading error found in it. Reading goes on after an error,
/// so one run of a command names every place to fix.
pub fn read(source: &dyn Source) -> (Model, Vec<ReadingError>) {
    let mut reader = Reader::default();
    let (keys, errors) = super::keys::read(source);
    reader.model.keys = keys;
    reader.errors.extend(errors);
    let mut model_folders = Vec::new();
    for kind in [FolderKind::Capability, FolderKind::Mechanism] {
        collect_model_folders(source, ModelFolder { kind, path: String::new() }, &mut model_folders);
    }
    reader.model.mechanisms = model_folders
        .iter()
        .filter(|folder| folder.kind == FolderKind::Mechanism && !folder.path.is_empty())
        .map(|folder| folder.path.clone())
        .collect();
    for folder in &model_folders {
        let intent = format!("{}/intent.md", folder.location());
        if let Some(text) = source.read_text(&intent) {
            reader.intent(&text, &intent, folder, false);
        }
        reader.realization(source, &folder.location(), Home::Folder(folder.clone()));
    }
    let mut folders = Vec::new();
    collect_folders(source, PATTERNS_FOLDER, &mut folders);
    for folder in &folders {
        reader.pattern(source, folder);
    }
    for folder in &model_folders {
        let verification = format!("{}/verification.md", folder.location());
        if let Some(text) = source.read_text(&verification) {
            reader.verification(&text, &verification, folder);
        }
    }
    reader.require_evidence();
    super::patterns::assemble(&mut reader.model, &mut reader.errors);
    reader.refuse_duplicate_ids();
    (reader.model, reader.errors)
}

/// The folder and every folder below it, sorted by path so that every machine reads them in one
/// order.
fn collect_model_folders(source: &dyn Source, folder: ModelFolder, found: &mut Vec<ModelFolder>) {
    let Some(mut children) = source.folders(&folder.location()) else {
        return;
    };
    found.push(folder.clone());
    children.sort();
    for name in children {
        collect_model_folders(source, folder.child(&name), found);
    }
}

/// Every folder below `folder`, as a path, sorted so that every machine reads them in one order.
fn collect_folders(source: &dyn Source, folder: &str, folders: &mut Vec<String>) {
    let Some(mut children) = source.folders(folder) else {
        return;
    };
    children.sort();
    for child in children {
        let path = format!("{folder}/{child}");
        folders.push(path.clone());
        collect_folders(source, &path, folders);
    }
}

#[derive(Default)]
struct Reader {
    model: Model,
    errors: Vec<ReadingError>,
    /// Applied once every file is read, because a `Focus:` line may rest on a review declared in
    /// a file read later or at another level.
    declarations: Vec<Declared>,
}

/// One `Checks:`, `Review:` or `Focus:` line that stands where it has a meaning.
struct Declared {
    place: Place,
    declaration: Declaration,
    file: String,
    line: u64,
}

enum Place {
    /// The top of the `verification.md` of a capability or a mechanism.
    Folder(ModelFolder),
    /// Under a Requirement heading, by the Requirement's id.
    Requirement(String),
    /// Anywhere in a pattern's `verification.md`, by the pattern's folder: a pattern has one
    /// Requirement, so a mistyped heading must not lose the declaration.
    Pattern(String),
}

enum Declaration {
    Checks,
    Review(u64),
    Focus(String),
}

impl Declared {
    fn require_of(&self, evidence: &mut Evidence) {
        match &self.declaration {
            Declaration::Checks => evidence.checks = true,
            Declaration::Review(reviewers) => {
                evidence.reviewers = evidence.reviewers.max(Some(*reviewers))
            }
            Declaration::Focus(question) => evidence.focus.push(question.clone()),
        }
    }
}

/// A Check whose claim lines are still being read.
struct OpenCheck {
    check: Check,
    claim_lines: Vec<String>,
}

impl OpenCheck {
    fn close(mut self) -> Check {
        while self.claim_lines.last().is_some_and(|line| line.is_empty()) {
            self.claim_lines.pop();
        }
        let first = self.claim_lines.iter().position(|line| !line.is_empty()).unwrap_or(self.claim_lines.len());
        self.check.claim = self.claim_lines[first..].join("\n");
        self.check
    }
}

impl Reader {
    fn error(&mut self, kind: &'static str, file: &str, line: u64, message: String) {
        self.errors.push(ReadingError::new(kind, file, line, message));
    }

    /// Checks an id from a heading or a Check line. A wrong id is a reading error, and the reader
    /// goes on with it as written.
    fn id(&mut self, word: &str, id: &str, file: &str, line: u64) {
        if id.is_empty() {
            self.error("id", file, line, format!("the {word} line has no id. Write `{word}: <id>`, with an id of lowercase Latin letters, digits and hyphens"));
        } else if !markdown::is_valid_id(id) {
            self.error(
                "id",
                file,
                line,
                format!("the {word} id `{id}` may hold only lowercase Latin letters, digits and hyphens. Write it again in those characters"),
            );
        }
    }

    fn note_slip(&mut self, raw: &str, file: &str, line: u64, in_pattern: bool) {
        if let Some((word, _)) = markdown::leading_word(raw) {
            let known = if in_pattern { markdown::is_declaration_word_in_pattern(word) } else { markdown::is_declaration_word(word) };
            if !known {
                let words: &[&'static str] = if in_pattern {
                    &PATTERN_DECLARATION_WORDS
                } else {
                    &DECLARATION_WORDS
                };
                self.note_near(word, words, file, line);
            }
        }
    }

    fn note_near(&mut self, word: &str, words: &[&'static str], file: &str, line: u64) {
        if let Some(declaration) = markdown::near_declaration_word(word, words) {
            self.model.slips.push(Slip {
                file: file.to_string(),
                line,
                word: word.to_string(),
                declaration,
            });
        }
    }

    /// Above the first Requirement heading of a `verification.md` a line is prose unless it
    /// declares evidence. A near miss there would drop evidence from every Requirement below.
    fn above_the_first_requirement(&mut self, raw: &str, place: Place, file: &str, line: u64) {
        match markdown::leading_word(raw) {
            Some(("Reason", _)) => self.stray_reason(file, line, StrayPlace::OutsideIntent),
            Some(("Focus", _)) => self.misplaced(
                file,
                line,
                format!("`Focus:` has a meaning only under a Requirement, because a question belongs to one Requirement. Move the line under the heading of its Requirement in {file}"),
            ),
            Some((word @ ("Checks" | "Review"), value)) => self.declare(word, value, place, file, line),
            Some((word, _)) if !markdown::is_declaration_word(word) => self.note_near(word, &EVIDENCE_WORDS, file, line),
            _ => {}
        }
    }

    /// A `Checks:`, `Review:` or `Focus:` line where it has a meaning.
    fn declare(&mut self, word: &str, value: &str, place: Place, file: &str, line: u64) {
        let value = value.trim_matches([' ', '\t']);
        let declaration = match word {
            "Checks" if value == "required" => Declaration::Checks,
            "Checks" => {
                let message = "`Checks:` takes the one value `required`. Write `Checks: required`, or remove the line to require no Checks".to_string();
                self.error("declaration", file, line, message);
                return;
            }
            "Review" => match reviewers(value) {
                Some(reviewers) => Declaration::Review(reviewers),
                None => {
                    let message = "`Review:` takes `required`, or `required, <n> reviewers` with n of 2 or more. Write `Review: required`, or remove the line to require no review".to_string();
                    self.error("declaration", file, line, message);
                    return;
                }
            },
            _ => Declaration::Focus(value.to_string()),
        };
        self.declarations.push(Declared {
            place,
            declaration,
            file: file.to_string(),
            line,
        });
    }

    /// Gives each Requirement what its declarations require, from every level, and refuses a
    /// `Focus:` that no required review would answer.
    fn require_evidence(&mut self) {
        let declarations = std::mem::take(&mut self.declarations);
        let mut unanswered = Vec::new();
        // Patterns come first, because a use takes what its pattern requires.
        for pattern in &mut self.model.patterns {
            let own: Vec<&Declared> = declarations
                .iter()
                .filter(|declared| matches!(&declared.place, Place::Pattern(folder) if *folder == pattern.folder))
                .collect();
            let evidence = &mut pattern.requirement.evidence;
            for declared in &own {
                declared.require_of(evidence);
            }
            evidence.focus.sort();
            unanswered.extend(unanswered_focus(evidence, &own));
        }
        for requirement in &mut self.model.requirements {
            let own: Vec<&Declared> = declarations
                .iter()
                .filter(|declared| match &declared.place {
                    Place::Folder(folder) => folder.holds(&requirement.folder),
                    Place::Requirement(id) => *id == requirement.id,
                    Place::Pattern(_) => false,
                })
                .collect();
            for declared in &own {
                declared.require_of(&mut requirement.evidence);
            }
            requirement.own_review = own
                .iter()
                .filter(|declared| matches!(declared.place, Place::Requirement(_)))
                .filter_map(|declared| match declared.declaration {
                    Declaration::Review(reviewers) => Some(ReviewLine {
                        reviewers,
                        file: declared.file.clone(),
                        line: declared.line,
                    }),
                    _ => None,
                })
                .max_by_key(|review| review.reviewers);
            let used = requirement.pattern.as_ref().and_then(|used| {
                self.model.patterns.iter().find(|pattern| pattern.name == used.name)
            });
            if let Some(pattern) = used {
                requirement.evidence.take_from_pattern(&pattern.requirement.evidence);
            }
            requirement.evidence.focus.sort();
            unanswered.extend(unanswered_focus(&requirement.evidence, &own));
        }
        for (file, line) in unanswered {
            let message = "`Focus:` adds a question to a review, and no `Review: required` applies to this Requirement, so nothing would answer it. Add `Review: required` under the Requirement heading, or remove the line".to_string();
            self.misplaced(&file, line, message);
        }
    }

    /// Reads the Requirements of an `intent.md`, and for a pattern's the `Term:` lines above
    /// its first heading. Each Requirement goes to `model.requirements`, and a pattern takes its own
    /// back from there.
    fn intent(&mut self, text: &str, file: &str, folder: &ModelFolder, in_pattern: bool) -> Vec<Term> {
        let first = self.model.requirements.len();
        let mut terms = Vec::new();
        let mut current: Option<usize> = None;
        for (index, raw) in text.lines().enumerate() {
            let line = index as u64 + 1;
            if current.is_none() && in_pattern && markdown::structure_heading(raw).is_none() {
                if let Some(("Term", value)) = markdown::leading_word(raw) {
                    if let Some((name, _)) = self.name_and_text("Term", value, "<definition>", file, line) {
                        terms.push(Term { name, line });
                    }
                }
            }
            if let Some((word, id)) = markdown::structure_heading(raw) {
                match word {
                    StructureWord::Requirement => {
                        self.id("Requirement", id, file, line);
                        self.model.requirements.push(Requirement {
                            id: id.to_string(),
                            folder: folder.clone(),
                            file: file.to_string(),
                            line,
                            evidence: Evidence::default(),
                            own_review: None,
                            text: Vec::new(),
                            reasons: Vec::new(),
                            context: Vec::new(),
                            scenarios: Vec::new(),
                            pattern: None,
                            fills: Vec::new(),
                            statement: Vec::new(),
                        });
                        current = Some(self.model.requirements.len() - 1);
                    }
                    StructureWord::Scenario => {
                        self.id("Scenario", id, file, line);
                        let Some(requirement) = current else {
                            self.error("structure", file, line, scenario_without_requirement(id));
                            continue;
                        };
                        if let Some(first) = self.model.requirements[requirement].scenarios.iter().find(|scenario| scenario.id == id) {
                            let message = format!(
                                "the Scenario id `{id}` is declared twice in the Requirement `{}`, here and on line {}. A Scenario id is unique within its Requirement; rename one",
                                self.model.requirements[requirement].id, first.line
                            );
                            self.error("duplicate id", file, line, message);
                            continue;
                        }
                        self.model.requirements[requirement].scenarios.push(Scenario { id: id.to_string(), line, from_pattern: false, text: Vec::new(), context: Vec::new() });
                    }
                }
                continue;
            }
            // Text above the first Requirement is prose, whatever it looks like.
            let Some(requirement) = current else {
                continue;
            };
            let entry = &mut self.model.requirements[requirement];
            match entry.scenarios.last_mut() {
                Some(scenario) => scenario.text.push(raw.to_string()),
                None => entry.text.push(raw.to_string()),
            }
            match markdown::leading_word(raw) {
                Some((word @ ("Checks" | "Review" | "Focus"), _)) => {
                    let verification = sibling(file, "verification.md");
                    let id = &self.model.requirements[requirement].id;
                    let place = if word == "Focus" {
                        "under a Requirement whose review is required"
                    } else {
                        "above the first Requirement heading or under a Requirement"
                    };
                    let message = format!("`{word}:` has a meaning only in verification.md, {place}, so it does nothing in intent.md. Move the line under the Requirement `{id}` in {verification}");
                    self.misplaced(file, line, message);
                }
                Some(("Reuse", _)) => {
                    let verification = sibling(file, "verification.md");
                    self.misplaced(file, line, format!("`Reuse:` has a meaning only under a Check, so it does nothing in intent.md. Move the line under its Check in {verification}"));
                }
                Some(("Suite", _)) => {
                    let verification = sibling(file, "verification.md");
                    self.misplaced(file, line, format!("`Suite:` has a meaning only under a Check, so it does nothing in intent.md. Move the line under its Check in {verification}"));
                }
                Some(("Reason", value)) => self.reason_line(value, requirement, file, line),
                Some(("Context", value)) => self.context(value, requirement, file, line),
                Some(("Pattern", value)) => self.pattern_line(value, requirement, in_pattern, file, line),
                Some(("Fill", value)) => self.fill_line(value, requirement, file, line),
                Some(("Term", _)) if in_pattern => {
                    self.misplaced(
                        file,
                        line,
                        format!("`Term:` has a meaning only above the first heading of a pattern's intent.md, so it does nothing here. Move the line above the first heading of {file}"),
                    );
                }
                Some(_) => self.note_slip(raw, file, line, in_pattern),
                None => {}
            }
        }
        for requirement in first..self.model.requirements.len() {
            let entry = &self.model.requirements[requirement];
            if entry.pattern.is_none() {
                let fills: Vec<u64> = entry.fills.iter().map(|fill| fill.line).collect();
                for line in fills {
                    self.misplaced(
                        file,
                        line,
                        format!("`Fill:` has a meaning only under a Requirement that has a `Pattern:` line, so it does nothing here. Add `Pattern: <name>` under the Requirement heading in {file}, or remove the line"),
                    );
                }
            }
        }
        terms
    }

    fn reason_line(&mut self, value: &str, requirement: usize, file: &str, line: u64) {
        if !self.model.requirements[requirement].scenarios.is_empty() {
            self.stray_reason(file, line, StrayPlace::Scenario);
            return;
        }
        let reason = value.trim_matches([' ', '\t']);
        // A line with no text says nothing about why, so it leaves the Requirement without a reason.
        if !reason.is_empty() {
            self.model.requirements[requirement].reasons.push(reason.to_string());
        }
    }

    fn stray_reason(&mut self, file: &str, line: u64, place: StrayPlace) {
        self.model.stray_reasons.push(StrayReason { file: file.to_string(), line, place });
    }

    /// The term and the rest of a `Term:` or `Fill:` line, which reads `<word>. <text>`.
    fn name_and_text(&mut self, word: &str, value: &str, rest: &str, file: &str, line: u64) -> Option<(String, String)> {
        let written = format!("Write `{word}: <term>. {rest}`");
        let Some((name, text)) = value.split_once('.') else {
            self.error("declaration", file, line, format!("`{word}:` has no period after its term. {written}"));
            return None;
        };
        let (name, text) = (name.trim_matches([' ', '\t']), text.trim_matches([' ', '\t']));
        if name.is_empty() || text.is_empty() {
            self.error("declaration", file, line, format!("`{word}:` has no {}. {written}", if name.is_empty() { "term" } else { rest }));
            return None;
        }
        Some((name.to_string(), text.to_string()))
    }

    fn pattern_line(&mut self, value: &str, requirement: usize, in_pattern: bool, file: &str, line: u64) {
        if self.model.requirements[requirement].scenarios.last().is_some() {
            self.misplaced(
                file,
                line,
                format!("`Pattern:` has a meaning only under a Requirement in the intent.md of a capability or mechanism, so it does nothing under a Scenario. Move the line under the heading of the Requirement in {file}, above its first Scenario"),
            );
            return;
        }
        if in_pattern {
            self.misplaced(file, line, format!("`Pattern:` has a meaning only under a Requirement in the intent.md of a capability or mechanism, and a pattern is not a use. Remove the line from {file}"));
            return;
        }
        let name = value.trim_matches([' ', '\t']);
        if name.is_empty() {
            self.error("declaration", file, line, "`Pattern:` has no name. Write `Pattern: <name>`, with the name of a folder of azimuth/patterns/".to_string());
            return;
        }
        let entry = &self.model.requirements[requirement];
        if let Some(first) = &entry.pattern {
            let message = format!("the Requirement `{}` has a second `Pattern:` line, the first on line {}. A Requirement is a use of one pattern; remove one", entry.id, first.line);
            self.error("declaration", file, line, message);
            return;
        }
        self.model.requirements[requirement].pattern = Some(PatternLine { name: name.to_string(), line });
    }

    fn fill_line(&mut self, value: &str, requirement: usize, file: &str, line: u64) {
        if self.model.requirements[requirement].scenarios.last().is_some() {
            self.misplaced(
                file,
                line,
                format!("`Fill:` has a meaning only under a Requirement that has a `Pattern:` line, so it does nothing under a Scenario. Move the line under the heading of its Requirement in {file}, above the first Scenario"),
            );
            return;
        }
        let Some((term, value)) = self.name_and_text("Fill", value, "<what it is here>", file, line) else {
            return;
        };
        let entry = &self.model.requirements[requirement];
        if let Some(first) = entry.fills.iter().find(|fill| fill.term == term) {
            let message = format!("the Requirement `{}` fills the term `{term}` twice, here and on line {}. A term has one filling; remove one", entry.id, first.line);
            self.error("declaration", file, line, message);
            return;
        }
        self.model.requirements[requirement].fills.push(Fill { term, value, line });
    }

    /// A folder of `azimuth/patterns/`. Only an `intent.md` makes it a pattern; a
    /// `verification.md` or `realization.md` in a folder without one would be read by nobody.
    fn pattern(&mut self, source: &dyn Source, folder: &str) {
        let file = format!("{folder}/intent.md");
        let Some(text) = source.read_text(&file) else {
            for name in ["verification.md", "realization.md"] {
                let path = format!("{folder}/{name}");
                if source.read(&path).is_some() {
                    let message = format!("the folder holds {name} and no intent.md, so it is not a pattern and the file is read by nobody. Add the pattern's intent.md, or remove the file");
                    self.error("structure", &path, 1, message);
                }
            }
            return;
        };
        // Every Requirement read goes through one list, and a pattern's leaves it just below.
        let unused = ModelFolder { kind: FolderKind::Capability, path: String::new() };
        let terms = self.intent(&text, &file, &unused, true);
        let first = self.model.requirements.iter().position(|requirement| requirement.file == file);
        let requirements: Vec<Requirement> = match first {
            Some(first) => self.model.requirements.split_off(first),
            None => Vec::new(),
        };
        let mut requirements = requirements.into_iter();
        let Some(requirement) = requirements.next() else {
            self.error("structure", &file, 1, "the pattern's intent.md has no Requirement. A pattern is its terms and one Requirement with its Scenarios".to_string());
            return;
        };
        if let Some(second) = requirements.next() {
            let message = format!("the pattern's intent.md has a second Requirement, `{}`. A pattern is one Requirement; split the pattern in two folders", second.id);
            self.error("structure", &file, second.line, message);
        }
        let verification = format!("{folder}/verification.md");
        let claims = match source.read_text(&verification) {
            Some(text) => self.pattern_verification(&text, &verification, folder),
            None => Vec::new(),
        };
        self.realization(source, folder, Home::Pattern(folder.to_string()));
        let name = folder.rsplit('/').next().unwrap_or(folder).to_string();
        self.model.patterns.push(Pattern { name, folder: folder.to_string(), file, terms, requirement, claims });
    }

    fn realization(&mut self, source: &dyn Source, folder: &str, home: Home) {
        let file = format!("{folder}/realization.md");
        let Some(text) = source.read_text(&file) else {
            return;
        };
        let (realization, misplaced) = realization::parse(&text, home, &file);
        for entry in &realization.entries {
            self.id("Requirement", &entry.requirement, &file, entry.line);
        }
        let lines = realization.shared.iter().chain(realization.entries.iter().flat_map(|entry| &entry.lines));
        for line in lines.filter(|line| line.word == LineWord::Search) {
            if let Err(message) = Search::read(&line.value) {
                self.error("search", &file, line.line, message);
            }
        }
        let in_pattern = matches!(realization.home, Home::Pattern(_));
        for line in misplaced {
            if line.word == "Reason" {
                self.stray_reason(&file, line.line, StrayPlace::OutsideIntent);
                continue;
            }
            let message = misplaced_in_realization(&line, &file, in_pattern);
            self.misplaced(&file, line.line, message);
        }
        self.model.realizations.push(realization);
    }

    /// A pattern's `verification.md`: the headings again, the declarations of its Requirement, and
    /// a claim as plain prose under each Scenario heading. A Check belongs to a use, so none is
    /// declared here.
    fn pattern_verification(&mut self, text: &str, file: &str, folder: &str) -> Vec<Claim> {
        let mut claims: Vec<Claim> = Vec::new();
        let mut under_requirement = false;
        let mut open = false;
        for (index, raw) in text.lines().enumerate() {
            let line = index as u64 + 1;
            if let Some((word, id)) = markdown::structure_heading(raw) {
                match word {
                    StructureWord::Requirement => {
                        self.id("Requirement", id, file, line);
                        under_requirement = true;
                        open = false;
                    }
                    StructureWord::Scenario => {
                        self.id("Scenario", id, file, line);
                        if !under_requirement {
                            self.error("structure", file, line, scenario_without_requirement(id));
                            continue;
                        }
                        claims.push(Claim { scenario: id.to_string(), file: file.to_string(), line, lines: Vec::new() });
                        open = true;
                    }
                }
                continue;
            }
            if !under_requirement {
                self.above_the_first_requirement(
                    raw,
                    Place::Pattern(folder.to_string()),
                    file,
                    line,
                );
                continue;
            }
            if markdown::check_item(raw).is_some() {
                self.error("structure", file, line, "a pattern's verification.md declares no Check. Each use writes the Checks of its own, with their own ids and `Suite:` lines. Remove the line".to_string());
                continue;
            }
            match markdown::leading_word(raw) {
                Some(("Reason", _)) => {
                    self.stray_reason(file, line, StrayPlace::OutsideIntent);
                    continue;
                }
                Some(("Suite", _)) => {
                    self.error("structure", file, line, "a pattern's verification.md names no suite, because a pattern does not know the project's suites. Remove the line; each use's Check has its own `Suite:`".to_string());
                    continue;
                }
                Some((word @ ("Pattern" | "Fill"), _)) => {
                    self.misplaced(file, line, format!("`{word}:` has a meaning only under a Requirement in the intent.md of a capability or mechanism, so it does nothing in a pattern. Remove the line, or move it there, under the right Requirement"));
                    continue;
                }
                Some((word @ ("Checks" | "Review" | "Focus"), value)) => {
                    if open {
                        self.misplaced(file, line, under_a_scenario(word, file));
                    } else {
                        self.declare(word, value, Place::Pattern(folder.to_string()), file, line);
                    }
                    continue;
                }
                Some(("Context", _)) => {
                    let intent = sibling(file, "intent.md");
                    self.misplaced(file, line, context_message(&intent));
                    continue;
                }
                Some(("Reuse", _)) => {
                    self.misplaced(file, line, "`Reuse:` has a meaning only under a Check, and a pattern's verification.md declares none. Remove the line".to_string());
                    continue;
                }
                Some(_) => self.note_slip(raw, file, line, true),
                None => {}
            }
            if open {
                if let Some(claim) = claims.last_mut() {
                    claim.lines.push(raw.to_string());
                }
            }
        }
        claims
    }

    /// A `Context:` line under the Requirement or Scenario that is open. A line that cannot be read
    /// is dropped after its error, so the Check it belongs to is not read under a guessed condition.
    fn context(&mut self, value: &str, requirement: usize, file: &str, line: u64) {
        let (key, value) = match condition::parse(value) {
            Ok(assignment) => assignment,
            Err(message) => {
                self.error("condition", file, line, message);
                return;
            }
        };
        let entry = &mut self.model.requirements[requirement];
        let lines = match entry.scenarios.last_mut() {
            Some(scenario) => &mut scenario.context,
            None => &mut entry.context,
        };
        lines.push(ContextLine { line, key, value });
    }

    fn verification(&mut self, text: &str, file: &str, folder: &ModelFolder) {
        let mut requirement: Option<String> = None;
        let mut scenario: Option<String> = None;
        let mut open: Option<OpenCheck> = None;
        for (index, raw) in text.lines().enumerate() {
            let line = index as u64 + 1;
            if let Some((word, id)) = markdown::structure_heading(raw) {
                self.close(open.take());
                match word {
                    StructureWord::Requirement => {
                        self.id("Requirement", id, file, line);
                        requirement = Some(id.to_string());
                        scenario = None;
                        self.model.verification_headings.push(VerificationHeading {
                            file: file.to_string(),
                            line,
                            requirement: id.to_string(),
                            scenario: None,
                        });
                    }
                    StructureWord::Scenario => {
                        self.id("Scenario", id, file, line);
                        let Some(requirement) = &requirement else {
                            self.error("structure", file, line, scenario_without_requirement(id));
                            continue;
                        };
                        scenario = Some(id.to_string());
                        self.model.verification_headings.push(VerificationHeading {
                            file: file.to_string(),
                            line,
                            requirement: requirement.clone(),
                            scenario: Some(id.to_string()),
                        });
                    }
                }
                continue;
            }
            if let Some(id) = markdown::check_item(raw) {
                self.close(open.take());
                self.id("Check", id, file, line);
                let (Some(requirement), Some(scenario)) = (&requirement, &scenario) else {
                    let message = format!(
                        "the Check `{id}` stands under no Scenario heading. Declare a Check under the heading of its Scenario, which stands under the heading of its Requirement"
                    );
                    self.error("structure", file, line, message);
                    continue;
                };
                open = Some(OpenCheck {
                    check: Check {
                        id: id.to_string(),
                        requirement: requirement.clone(),
                        scenario: scenario.clone(),
                        claim: String::new(),
                        pattern: None,
                        reuse: None,
                        suite: None,
                        file: file.to_string(),
                        line,
                    },
                    claim_lines: Vec::new(),
                });
                continue;
            }
            if requirement.is_none() {
                self.above_the_first_requirement(
                    raw,
                    Place::Folder(folder.clone()),
                    file,
                    line,
                );
                continue;
            }
            let leading = markdown::leading_word(raw);
            if leading.is_some_and(|(word, _)| !markdown::is_declaration_word(word)) {
                self.note_slip(raw, file, line, false);
            }
            match leading {
                Some(("Reason", _)) => {
                    self.stray_reason(file, line, StrayPlace::OutsideIntent);
                    continue;
                }
                Some((word @ ("Pattern" | "Fill"), _)) => {
                    let intent = sibling(file, "intent.md");
                    let place = requirement.as_deref().map_or(String::new(), |id| format!(" `{id}`"));
                    let meaning = if word == "Pattern" { "under a Requirement" } else { "under a Requirement that has a `Pattern:` line" };
                    self.misplaced(
                        file,
                        line,
                        format!("`{word}:` has a meaning only {meaning} in intent.md, so it does nothing here. Move the line under the Requirement{place} in {intent}"),
                    );
                    continue;
                }
                Some((word @ ("Checks" | "Review" | "Focus"), value)) => {
                    if scenario.is_some() {
                        self.misplaced(file, line, under_a_scenario(word, file));
                    } else if let Some(id) = &requirement {
                        self.declare(word, value, Place::Requirement(id.clone()), file, line);
                    }
                    continue;
                }
                Some(("Context", _)) => {
                    let intent = sibling(file, "intent.md");
                    self.misplaced(file, line, context_message(&intent));
                    continue;
                }
                Some(("Reuse", _)) if open.is_none() => {
                    self.misplaced(
                        file,
                        line,
                        "`Reuse:` has a meaning only under a Check, and this line of verification.md stands under no Check. Move it below the `- Check:` line of the Check it limits".to_string(),
                    );
                    continue;
                }
                Some(("Suite", _)) if open.is_none() => {
                    self.misplaced(
                        file,
                        line,
                        "`Suite:` has a meaning only under a Check, and this line of verification.md stands under no Check. Move it below the `- Check:` line of the Check whose suite it names".to_string(),
                    );
                    continue;
                }
                _ => {}
            }
            let Some(check) = open.as_mut() else {
                continue;
            };
            match leading {
                Some(("Reuse", value)) => {
                    if let Some(reuse) = self.reuse(value, file, line) {
                        if check.check.reuse.is_some() {
                            let message = format!("the Check `{}` has a second `Reuse:` line. A Check has at most one; remove one", check.check.id);
                            self.errors.push(ReadingError::new("reuse", file, line, message));
                        }
                        check.check.reuse = Some(reuse);
                    }
                }
                Some(("Suite", value)) => {
                    let name = value.trim_matches([' ', '\t']);
                    if check.check.suite.is_some() {
                        let message = format!("the Check `{}` has a second `Suite:` line. A Check has exactly one; remove one", check.check.id);
                        self.errors.push(ReadingError::new("suite", file, line, message));
                    } else {
                        check.check.suite = Some(DeclaredSuite { name: name.to_string(), line });
                    }
                }
                Some((word, _)) if markdown::is_declaration_word(word) => {}
                _ => check.claim_lines.push(raw.trim_start_matches([' ', '\t']).to_string()),
            }
        }
        self.close(open.take());
    }

    /// A declaration that stands where it has no meaning. Each such line raises rigor or places
    /// evidence, so ignoring it would lower rigor or misplace evidence without a word.
    fn misplaced(&mut self, file: &str, line: u64, message: String) {
        self.error("misplaced declaration", file, line, message);
    }

    fn close(&mut self, open: Option<OpenCheck>) {
        if let Some(open) = open {
            self.model.checks.push(open.close());
        }
    }

    /// `Reuse: <value>, <reason>` on one line. The reason is the text after the first comma,
    /// without the spaces and tabs around it.
    fn reuse(&mut self, rest: &str, file: &str, line: u64) -> Option<Reuse> {
        let Some((value, reason)) = rest.split_once(',') else {
            self.error("reuse", file, line, "`Reuse:` has no comma. Write `Reuse: never, <reason>`, with the reason after the comma".to_string());
            return None;
        };
        let reason = reason.trim_matches([' ', '\t']);
        if reason.is_empty() {
            self.error("reuse", file, line, "`Reuse:` has no reason after its comma. Write why the result may not be reused, after the comma".to_string());
            return None;
        }
        let value = value.trim_matches([' ', '\t']);
        if value != ReuseValue::Never.as_str() {
            let message = format!("`Reuse:` has the value `{value}`, which this version does not know. The one value it knows is `never`");
            self.error("reuse", file, line, message);
            return None;
        }
        Some(Reuse { value: ReuseValue::Never, reason: reason.to_string() })
    }

    fn refuse_duplicate_ids(&mut self) {
        let mut errors = Vec::new();
        let declared: Vec<&Requirement> = self.model.requirements.iter().chain(self.model.patterns.iter().map(|pattern| &pattern.requirement)).collect();
        for (index, requirement) in declared.iter().enumerate() {
            if let Some(first) = declared[..index].iter().find(|first| first.id == requirement.id) {
                let message = format!(
                    "the Requirement id `{}` is declared twice, in {} line {} and in {} line {}. A Requirement id is unique in the whole project, in capabilities, mechanisms and patterns; rename one",
                    requirement.id, first.file, first.line, requirement.file, requirement.line
                );
                errors.push(ReadingError::new("duplicate id", &requirement.file, requirement.line, message));
            }
        }
        for (index, check) in self.model.checks.iter().enumerate() {
            if let Some(first) = self.model.checks[..index].iter().find(|first| first.id == check.id) {
                let message = format!(
                    "the Check id `{}` is declared twice, in {} line {} and in {} line {}. A Check id is unique in the whole project; rename one",
                    check.id, first.file, first.line, check.file, check.line
                );
                errors.push(ReadingError::new("duplicate id", &check.file, check.line, message));
            }
        }
        self.errors.extend(errors);
    }
}

/// Where each `Focus:` of these lines stands, when no required review would answer it.
fn unanswered_focus(evidence: &Evidence, lines: &[&Declared]) -> Vec<(String, u64)> {
    if evidence.reviewers.is_some() {
        return Vec::new();
    }
    lines
        .iter()
        .filter(|declared| matches!(declared.declaration, Declaration::Focus(_)))
        .map(|declared| (declared.file.clone(), declared.line))
        .collect()
}

fn scenario_without_requirement(id: &str) -> String {
    format!("the Scenario `{id}` has no Requirement heading above it. Put it under the heading of its Requirement")
}

/// The count of reviewers that the value of a `Review:` line asks for. One reviewer has one
/// spelling, `required`.
fn reviewers(value: &str) -> Option<u64> {
    let Some((required, count)) = value.split_once(',') else {
        return (value == "required").then_some(1);
    };
    let mut words = count.split_whitespace();
    let (number, noun) = (words.next()?, words.next()?);
    let written = required.trim_end() == "required"
        && noun == "reviewers"
        && words.next().is_none()
        && number.bytes().all(|byte| byte.is_ascii_digit());
    number.parse().ok().filter(|count| written && *count >= 2)
}

fn under_a_scenario(word: &str, file: &str) -> String {
    format!("`{word}:` has no meaning under a Scenario, because a declaration stands for a whole Requirement. Move the line under the heading of its Requirement in {file}, above its first Scenario")
}

/// A pattern declares no Check and is not a use, so the lines that need either have no other place
/// in its folder.
fn misplaced_in_realization(misplaced: &MisplacedLine, file: &str, in_pattern: bool) -> String {
    let word = misplaced.word;
    let under = |otherwise: &str| match &misplaced.requirement {
        Some(id) => format!("under the Requirement `{id}`"),
        None => otherwise.to_string(),
    };
    let verification = sibling(file, "verification.md");
    let intent = sibling(file, "intent.md");
    let (meaning, remedy) = match word {
        "Reuse" | "Suite" => (
            "under a Check in verification.md",
            if in_pattern {
                "Remove the line; each use writes its own under its Check".to_string()
            } else {
                format!("Move the line under its Check in {verification}")
            },
        ),
        "Focus" => (
            "in verification.md, under a Requirement whose review is required",
            format!("Move the line {} in {verification}", under("under its Requirement")),
        ),
        "Context" => (
            "under a Requirement or a Scenario in intent.md",
            format!("Move the line {} in {intent}", under("under its Requirement or Scenario")),
        ),
        "Pattern" | "Fill" => (
            if word == "Pattern" {
                "under a Requirement in the intent.md of a capability or mechanism"
            } else {
                "under a Requirement in intent.md that has a `Pattern:` line"
            },
            if in_pattern {
                "Remove the line, because a pattern is not a use".to_string()
            } else {
                format!("Move the line {} in {intent}", under("under its Requirement"))
            },
        ),
        _ => (
            "in verification.md, above the first Requirement heading or under a Requirement",
            format!("Move the line {} in {verification}", under("above the first Requirement heading or under a Requirement")),
        ),
    };
    format!("`{word}:` has a meaning only {meaning}, so it does nothing in realization.md. {remedy}")
}

/// Another model file of the same folder.
fn sibling(file: &str, name: &str) -> String {
    match file.rsplit_once('/') {
        Some((folder, _)) => format!("{folder}/{name}"),
        None => name.to_string(),
    }
}

fn context_message(intent: &str) -> String {
    format!("`Context:` has a meaning only under a Requirement or a Scenario in intent.md, so it does nothing here. Move the line under the heading of its Requirement or Scenario in {intent}")
}
