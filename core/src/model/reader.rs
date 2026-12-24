//! Reads the model files. Every command reads the model through this one reader, so a reading
//! error has the same words in every command.


use super::condition;
use super::markdown::{self, StructureWord};
use super::{
    Check, Claim, ContextLine, DeclaredSuite, Fill, Model, Pattern, PatternLine, Requirement, Reuse, ReuseValue, Scenario, Slip, Term, VerificationHeading, MODEL_FOLDER,
    PATTERNS_FOLDER,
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
    let mut capabilities = Vec::new();
    collect_capabilities(source, "", &mut capabilities);
    for capability in &capabilities {
        let folder = if capability.is_empty() { MODEL_FOLDER.to_string() } else { format!("{MODEL_FOLDER}/{capability}") };
        let specification = format!("{folder}/specification.md");
        if let Some(text) = source.read_text(&specification) {
            reader.specification(&text, &specification, capability, false);
        }
    }
    let mut folders = Vec::new();
    collect_folders(source, PATTERNS_FOLDER, &mut folders);
    for folder in &folders {
        reader.pattern(source, folder);
    }
    for capability in &capabilities {
        let folder = if capability.is_empty() { MODEL_FOLDER.to_string() } else { format!("{MODEL_FOLDER}/{capability}") };
        let verification = format!("{folder}/verification.md");
        if let Some(text) = source.read_text(&verification) {
            reader.verification(&text, &verification);
        }
    }
    super::patterns::assemble(&mut reader.model, &mut reader.errors);
    reader.refuse_duplicate_ids();
    (reader.model, reader.errors)
}

/// Capability folders below the model folder, the model folder itself first, sorted by path so that
/// every machine reads them in one order.
fn collect_capabilities(source: &dyn Source, capability: &str, capabilities: &mut Vec<String>) {
    let folder = if capability.is_empty() { MODEL_FOLDER.to_string() } else { format!("{MODEL_FOLDER}/{capability}") };
    let Some(mut children) = source.folders(&folder) else {
        return;
    };
    capabilities.push(capability.to_string());
    children.sort();
    for child in children {
        let path = if capability.is_empty() { child.clone() } else { format!("{capability}/{child}") };
        collect_capabilities(source, &path, capabilities);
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
                if let Some(declaration) = markdown::near_declaration_word(word, in_pattern) {
                    self.model.slips.push(Slip { file: file.to_string(), line, word: word.to_string(), declaration });
                }
            }
        }
    }

    /// Reads the Requirements of a `specification.md`, and for a pattern's the `Term:` lines above
    /// its first heading. Each Requirement goes to `model.requirements`, and a pattern takes its own
    /// back from there.
    fn specification(&mut self, text: &str, file: &str, capability: &str, in_pattern: bool) -> Vec<Term> {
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
                            capability: capability.to_string(),
                            file: file.to_string(),
                            line,
                            verification_review: false,
                            realization_review: false,
                            text: Vec::new(),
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
                Some(("Verification", value)) => {
                    if self.review(value, "Verification", file, line) {
                        self.model.requirements[requirement].verification_review = true;
                    }
                }
                Some(("Realization", value)) => {
                    if self.review(value, "Realization", file, line) {
                        self.model.requirements[requirement].realization_review = true;
                    }
                }
                Some(("Reuse", _)) => {
                    let verification = sibling(file, "verification.md");
                    self.misplaced(file, line, format!("`Reuse:` has a meaning only under a Check, so it does nothing in specification.md. Move the line under its Check in {verification}"));
                }
                Some(("Suite", _)) => {
                    let verification = sibling(file, "verification.md");
                    self.misplaced(file, line, format!("`Suite:` has a meaning only under a Check, so it does nothing in specification.md. Move the line under its Check in {verification}"));
                }
                Some(("Context", value)) => self.context(value, requirement, file, line),
                Some(("Pattern", value)) => self.pattern_line(value, requirement, in_pattern, file, line),
                Some(("Fill", value)) => self.fill_line(value, requirement, file, line),
                Some(("Term", _)) if in_pattern => {
                    self.misplaced(
                        file,
                        line,
                        format!("`Term:` has a meaning only above the first heading of a pattern's specification.md, so it does nothing here. Move the line above the first heading of {file}"),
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
                format!("`Pattern:` has a meaning only under a Requirement of a capability's specification.md, so it does nothing under a Scenario. Move the line under the heading of the Requirement in {file}, above its first Scenario"),
            );
            return;
        }
        if in_pattern {
            self.misplaced(file, line, format!("`Pattern:` has a meaning only under a Requirement of a capability's specification.md, and a pattern is not a use. Remove the line from {file}"));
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

    /// A folder of `azimuth/patterns/`. Only a `specification.md` makes it a pattern; a
    /// `verification.md` or `realization.md` in a folder without one would be read by nobody.
    fn pattern(&mut self, source: &dyn Source, folder: &str) {
        let file = format!("{folder}/specification.md");
        let Some(text) = source.read_text(&file) else {
            for name in ["verification.md", "realization.md"] {
                let path = format!("{folder}/{name}");
                if source.read(&path).is_some() {
                    let message = format!("the folder holds {name} and no specification.md, so it is not a pattern and the file is read by nobody. Add the pattern's specification.md, or remove the file");
                    self.error("structure", &path, 1, message);
                }
            }
            return;
        };
        let terms = self.specification(&text, &file, "", true);
        let first = self.model.requirements.iter().position(|requirement| requirement.file == file);
        let requirements: Vec<Requirement> = match first {
            Some(first) => self.model.requirements.split_off(first),
            None => Vec::new(),
        };
        let mut requirements = requirements.into_iter();
        let Some(requirement) = requirements.next() else {
            self.error("structure", &file, 1, "the pattern's specification.md has no Requirement. A pattern is its terms and one Requirement with its Scenarios".to_string());
            return;
        };
        if let Some(second) = requirements.next() {
            let message = format!("the pattern's specification.md has a second Requirement, `{}`. A pattern is one Requirement; split the pattern in two folders", second.id);
            self.error("structure", &file, second.line, message);
        }
        let verification = format!("{folder}/verification.md");
        let claims = match source.read_text(&verification) {
            Some(text) => self.pattern_verification(&text, &verification),
            None => Vec::new(),
        };
        let name = folder.rsplit('/').next().unwrap_or(folder).to_string();
        self.model.patterns.push(Pattern { name, folder: folder.to_string(), file, terms, requirement, claims });
    }

    /// A pattern's `verification.md`: the headings again, and a claim as plain prose under each
    /// Scenario heading. A Check belongs to a use, so none is declared here.
    fn pattern_verification(&mut self, text: &str, file: &str) -> Vec<Claim> {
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
                continue;
            }
            if markdown::check_item(raw).is_some() {
                self.error("structure", file, line, "a pattern's verification.md declares no Check. Each use writes the Checks of its own, with their own ids and `Suite:` lines. Remove the line".to_string());
                continue;
            }
            match markdown::leading_word(raw) {
                Some(("Suite", _)) => {
                    self.error("structure", file, line, "a pattern's verification.md names no suite, because a pattern does not know the project's suites. Remove the line; each use's Check has its own `Suite:`".to_string());
                    continue;
                }
                Some((word @ ("Pattern" | "Fill"), _)) => {
                    let specification = sibling(file, "specification.md");
                    self.misplaced(file, line, format!("`{word}:` has a meaning only under a Requirement in a capability's specification.md, so it does nothing here. Remove the line, or move it under the right Requirement in a capability's {specification}"));
                    continue;
                }
                Some((word @ ("Verification" | "Realization"), _)) => {
                    let specification = sibling(file, "specification.md");
                    self.misplaced(file, line, format!("`{word}:` has a meaning only under a Requirement in specification.md, so it does nothing here. Move the line under the Requirement in {specification}"));
                    continue;
                }
                Some(("Context", _)) => {
                    let specification = sibling(file, "specification.md");
                    self.misplaced(file, line, context_message(&specification));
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

    /// A review declaration has the one value `reviewed`.
    fn review(&mut self, value: &str, word: &str, file: &str, line: u64) -> bool {
        if value.trim_matches([' ', '\t']) == "reviewed" {
            return true;
        }
        let message = format!("`{word}:` takes the one value `reviewed`. Write `{word}: reviewed`, or remove the line to declare no review");
        self.error("declaration", file, line, message);
        false
    }

    fn verification(&mut self, text: &str, file: &str) {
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
                continue;
            }
            let leading = markdown::leading_word(raw);
            if leading.is_some_and(|(word, _)| !markdown::is_declaration_word(word)) {
                self.note_slip(raw, file, line, false);
            }
            match leading {
                Some((word @ ("Pattern" | "Fill"), _)) => {
                    let specification = sibling(file, "specification.md");
                    let place = requirement.as_deref().map_or(String::new(), |id| format!(" `{id}`"));
                    let meaning = if word == "Pattern" { "under a Requirement" } else { "under a Requirement that has a `Pattern:` line" };
                    self.misplaced(
                        file,
                        line,
                        format!("`{word}:` has a meaning only {meaning} in specification.md, so it does nothing here. Move the line under the Requirement{place} in {specification}"),
                    );
                    continue;
                }
                Some((word @ ("Verification" | "Realization"), _)) => {
                    let specification = sibling(file, "specification.md");
                    let place = requirement.as_deref().map_or(String::new(), |id| format!(" `{id}`"));
                    self.misplaced(
                        file,
                        line,
                        format!("`{word}:` has a meaning only under a Requirement in specification.md, so it does nothing here. Move the line under the Requirement{place} in {specification}"),
                    );
                    continue;
                }
                Some(("Context", _)) => {
                    let specification = sibling(file, "specification.md");
                    self.misplaced(file, line, context_message(&specification));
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

    /// A declaration that stands where it has no meaning. Each such line raises rigor, so
    /// ignoring it would lower rigor without a word.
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
                    "the Requirement id `{}` is declared twice, in {} line {} and in {} line {}. A Requirement id is unique in the whole project, in capabilities and in patterns; rename one",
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

fn scenario_without_requirement(id: &str) -> String {
    format!("the Scenario `{id}` has no Requirement heading above it. Put it under the heading of its Requirement")
}

/// Another model file of the same capability.
fn sibling(file: &str, name: &str) -> String {
    match file.rsplit_once('/') {
        Some((folder, _)) => format!("{folder}/{name}"),
        None => name.to_string(),
    }
}

fn context_message(specification: &str) -> String {
    format!("`Context:` has a meaning only under a Requirement or a Scenario in specification.md, so it does nothing here. Move the line under the heading of its Requirement or Scenario in {specification}")
}
