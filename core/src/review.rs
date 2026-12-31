//! What the review of a Requirement watches: the sections of model files, the code that its lines
//! name, its searches and the marked test files of its Checks.

mod code;

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::git::Git;
use crate::graph::Fault;
use crate::lint::written_unit;
use crate::markers::{self, Marker};
use crate::model::{
    self, FolderKind, Home, LineWord, Lines, Model, ModelFolder, Realization, RealizationLine, Requirement, Scope, Search,
};
use crate::project::normalize_folder;
use crate::repository::{covers, RepositoryFile};
use crate::source::{Disk, Source};
use crate::tree::Tree;
use crate::verdicts::glob;
use crate::workspace::Workspace;

pub use code::{Guided, Units};

#[derive(Debug)]
pub struct Section {
    pub file: String,
    pub lines: Lines,
}

#[derive(Debug)]
pub struct Searched {
    /// As its `Search:` line writes it.
    pub search: String,
    /// Text for a text or lines search, and a row without its line for a fact.
    pub result: Vec<Value>,
}

/// A file of a repository other than the model's is named after its repository, in every list.
#[derive(Debug, Default)]
pub struct Watched {
    pub requirement: Vec<Section>,
    pub entry: Vec<Section>,
    pub shared: Vec<Section>,
    /// The files of owned code that stand in no unit of `owned_units`.
    pub owned: BTreeSet<String>,
    pub owned_units: Units,
    pub mechanisms: Vec<Section>,
    /// Which units are found is watched, not what they hold.
    pub resources: Units,
    pub measuring: Units,
    /// The rules with a `reviewer_guide` over a watched unit.
    pub rules: Vec<Guided>,
    pub searches: Vec<Searched>,
    pub tests: BTreeSet<String>,
    pub verification: Vec<Section>,
    /// Empty for a Requirement that is no use.
    pub pattern: Vec<Section>,
    searched_files: BTreeSet<String>,
}

impl Watched {
    /// Every file that the review watches, whole or in part.
    pub fn files(&self) -> BTreeSet<&str> {
        let sections = [&self.requirement, &self.entry, &self.shared, &self.mechanisms, &self.verification, &self.pattern];
        sections
            .into_iter()
            .flatten()
            .map(|section| section.file.as_str())
            .chain(self.owned.iter().chain(&self.tests).chain(&self.searched_files).map(String::as_str))
            .chain(self.owned_units.values().chain(self.measuring.values()).flatten().map(String::as_str))
            .collect()
    }
}

/// The tree of one repository that this worktree reads.
struct Read<'w> {
    git: &'w Git,
    mounts: &'w RepositoryFile,
    tree: Tree,
}

struct Reading<'w> {
    workspace: &'w Workspace,
    model: &'w Model,
    /// The files of the model repository.
    disk: Disk<'w>,
    trees: BTreeMap<String, Read<'w>>,
}

pub fn watched(workspace: &Workspace, requirement: &Requirement) -> Result<Watched, Fault> {
    let model_git = workspace.model_checkout().map_or(&workspace.git, |checkout| &checkout.git);
    let mut reading = Reading { workspace, model: &workspace.model, disk: Disk { root: model_git.root() }, trees: BTreeMap::new() };
    let mut watched = Watched::default();
    let folder = &requirement.folder;
    let file_of = |folder: &ModelFolder, name: &str| format!("{}/{name}", folder.location());

    watched.requirement = reading.requirement_sections(&requirement.file, &requirement.id);
    watched.verification = reading.requirement_sections(&file_of(folder, "verification.md"), &requirement.id);

    let mut lines: Vec<&RealizationLine> = Vec::new();
    for realization in &reading.model.realizations {
        let Home::Folder(home) = &realization.home else {
            continue;
        };
        if !home.holds(folder) {
            continue;
        }
        watched.shared.extend(reading.shared_section(realization));
        if home != folder {
            continue;
        }
        if home.kind == FolderKind::Mechanism {
            lines.extend(&realization.shared);
        }
        for entry in realization.entries.iter().filter(|entry| entry.requirement == requirement.id) {
            lines.extend(&entry.lines);
            let section = reading.section(&realization.file, entry.line, entry.line + entry.text.len() as u64);
            watched.entry.extend(section);
        }
    }

    let markers = reading.markers(requirement).map_err(Fault::Builder)?;
    watched.tests = markers
        .iter()
        .flat_map(|(repository, marked)| marked.iter().map(|marker| reading.name_of(repository, &marker.file)))
        .collect();
    let facts = reading.code_parts(requirement, &lines, &markers, &mut watched)?;
    for line in lines {
        match line.word {
            LineWord::Mechanism => watched.mechanisms.extend(reading.mechanism(&line.value)),
            LineWord::Search => {
                let searched = reading.search(&line.value, &facts, &mut watched.searched_files).map_err(Fault::Builder)?;
                watched.searches.push(searched);
            }
            LineWord::Unit => reading.own(&line.value, &mut watched.owned).map_err(Fault::Builder)?,
            LineWord::Kind | LineWord::Link | LineWord::Resource => {}
        }
    }
    // A file of a unit is listed with its unit.
    let held: BTreeSet<&String> = watched.owned_units.values().flatten().collect();
    watched.owned.retain(|file| !held.contains(file));
    watched.pattern = reading.pattern_sections(requirement);
    Ok(watched)
}

impl<'w> Reading<'w> {
    fn text(&self, file: &str) -> String {
        self.disk.read_text(file).unwrap_or_default()
    }

    fn section(&self, file: &str, first: u64, last: u64) -> Option<Section> {
        let lines = model::trimmed_section(&self.text(file), first, last)?;
        Some(Section { file: file.to_string(), lines })
    }

    fn requirement_sections(&self, file: &str, id: &str) -> Vec<Section> {
        model::requirement_sections(&self.text(file), id)
            .into_iter()
            .map(|lines| Section { file: file.to_string(), lines })
            .collect()
    }

    fn shared_section(&self, realization: &Realization) -> Option<Section> {
        let last = realization.entries.first().map_or(u64::MAX, |entry| entry.line - 1);
        self.section(&realization.file, 1, last)
    }

    /// The Requirements of one mechanism with their Scenarios, those of a pattern that one of
    /// them uses included.
    fn mechanism(&self, path: &str) -> Vec<Section> {
        let of_mechanism = |requirement: &&Requirement| {
            requirement.folder.kind == FolderKind::Mechanism && requirement.folder.path == path
        };
        self.model
            .requirements
            .iter()
            .filter(of_mechanism)
            .flat_map(|requirement| {
                let mut sections = self.requirement_sections(&requirement.file, &requirement.id);
                sections.extend(self.pattern_sections(requirement));
                sections
            })
            .collect()
    }

    /// The Scenarios of the pattern that a use follows, and the claims that its Checks take.
    fn pattern_sections(&self, requirement: &Requirement) -> Vec<Section> {
        let Some(pattern) = self.model.pattern_used_by(requirement) else {
            return Vec::new();
        };
        let mut sections = Vec::new();
        if let Some(lines) = model::scenarios_section(&self.text(&pattern.file)) {
            sections.push(Section { file: pattern.file.clone(), lines });
        }
        let taken: BTreeSet<&str> = self
            .model
            .checks
            .iter()
            .filter(|check| check.requirement == requirement.id && check.pattern.is_some())
            .map(|check| check.scenario.as_str())
            .collect();
        for claim in pattern.claims.iter().filter(|claim| taken.contains(claim.scenario.as_str())) {
            if let Some(lines) = model::claim_section(&self.text(&claim.file), claim.line) {
                sections.push(Section { file: claim.file.clone(), lines });
            }
        }
        sections
    }

    fn read(&mut self, repository: &str) -> Result<&Read<'w>, String> {
        if !self.trees.contains_key(repository) {
            let workspace = self.workspace;
            let (git, mounts) = if repository == workspace.repository.name {
                (&workspace.git, &workspace.repository)
            } else {
                let checkout = workspace.checkouts.iter().find(|checkout| checkout.repository == repository).ok_or_else(|| {
                    format!("what the review watches lies partly in the repository `{repository}`, which is not read here. Name its checkout in .azimuth/checkouts.toml")
                })?;
                (&checkout.git, &checkout.file)
            };
            self.trees.insert(repository.to_string(), Read { git, mounts, tree: Tree::current(git)? });
        }
        Ok(&self.trees[repository])
    }

    fn name_of(&self, repository: &str, path: &str) -> String {
        if repository == self.workspace.repository.model_repository {
            path.to_string()
        } else {
            format!("{repository}: {path}")
        }
    }

    /// The files of one repository that lie in a mount of the area, or all of them without one.
    fn files(&mut self, repository: &str, area: Option<&str>) -> Result<Vec<String>, String> {
        let read = self.read(repository)?;
        let mounted = area.map(|area| read.mounts.area(area).map_or(&[][..], |mounted| mounted.mounts.as_slice()));
        Ok(read
            .tree
            .files
            .iter()
            // A link and a submodule hold no lines of their own.
            .filter(|(_, entry)| entry.mode != "120000" && entry.mode != "160000")
            .map(|(path, _)| path)
            .filter(|path| mounted.is_none_or(|mounts| mounts.iter().any(|mount| covers(mount, path))))
            .cloned()
            .collect())
    }

    /// The files of a `Unit:` line of the kind `file` or `folder`.
    fn own(&mut self, value: &str, owned: &mut BTreeSet<String>) -> Result<(), String> {
        let Some((kind @ ("file" | "folder"), name, area)) = written_unit(value) else {
            return Ok(());
        };
        let Some(declared) = self.workspace.project.area(area) else {
            return Ok(());
        };
        let path = normalize_folder(name);
        for file in self.files(&declared.repository, Some(area))? {
            let named = if kind == "file" { file == path } else { file != path && covers(&path, &file) };
            if named {
                owned.insert(self.name_of(&declared.repository, &file));
            }
        }
        Ok(())
    }

    fn search(&mut self, value: &str, facts: &BTreeMap<String, Vec<Value>>, files: &mut BTreeSet<String>) -> Result<Searched, String> {
        let mut result = Vec::new();
        match Search::read(value)? {
            Search::Text(scope) => {
                for (name, lines) in self.matching(&scope)? {
                    if !lines.is_empty() {
                        files.insert(name.clone());
                        result.push(Value::String(name));
                    }
                }
            }
            Search::Lines(scope) => {
                for (name, lines) in self.matching(&scope)? {
                    if !lines.is_empty() {
                        files.insert(name.clone());
                    }
                    result.extend(lines.iter().map(|line| Value::String(format!("{name}: {line}"))));
                }
            }
            Search::Fact(name) => result = facts.get(&name).cloned().unwrap_or_default(),
        }
        Ok(Searched { search: value.to_string(), result })
    }

    /// Each file that the search looks in, with its matching lines.
    fn matching(&mut self, scope: &Scope) -> Result<Vec<(String, Vec<String>)>, String> {
        let repository = match scope.area.as_deref().and_then(|area| self.workspace.project.area(area)) {
            Some(area) => area.repository.clone(),
            None => self.workspace.repository.model_repository.clone(),
        };
        let paths = self.files(&repository, scope.area.as_deref())?;
        let root = self.read(&repository)?.git.root();
        let mut found = Vec::new();
        for path in paths.iter().filter(|path| glob(&scope.glob, path)) {
            let bytes = std::fs::read(root.join(path)).map_err(|error| format!("read {path}: {error}"))?;
            let lines = String::from_utf8_lossy(&bytes)
                .lines()
                .filter(|line| scope.expression.matches(line))
                .map(|line| line.trim().to_string())
                .collect();
            found.push((self.name_of(&repository, path), lines));
        }
        Ok(found)
    }

    /// The markers of the Checks of the Requirement, each in the Check's own suite, by the
    /// repository of that suite.
    fn markers(&mut self, requirement: &Requirement) -> Result<BTreeMap<String, Vec<Marker>>, String> {
        let mut checks: BTreeMap<String, BTreeSet<(&str, &str)>> = BTreeMap::new();
        for check in self.model.checks.iter().filter(|check| check.requirement == requirement.id) {
            let Some(suite) = check.suite.as_ref().and_then(|declared| self.workspace.project.suite(&declared.name)) else {
                continue;
            };
            let Some(area) = self.workspace.project.area(&suite.area) else {
                continue;
            };
            checks.entry(area.repository.clone()).or_default().insert((&check.id, &suite.name));
        }
        let mut found = BTreeMap::new();
        for (repository, wanted) in checks {
            let project = &self.workspace.project;
            let read = self.read(&repository)?;
            let markers = markers::scan(&Disk { root: read.git.root() }, project, &repository, &read.tree.files);
            let marked: Vec<Marker> = markers.into_iter().filter(|marker| wanted.contains(&(marker.check.as_str(), marker.suite.as_str()))).collect();
            found.insert(repository, marked);
        }
        Ok(found)
    }
}
