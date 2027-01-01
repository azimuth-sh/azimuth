//! What the review of a Requirement watches: the sections of model files, the code that its lines
//! name, its searches and the marked test files of its Checks.

mod code;
pub mod record;
pub mod standing;
pub mod watch;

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
use crate::tree::{Edit, Tree};
use crate::verdicts::glob;
use crate::workspace::Workspace;

pub use code::{Builds, Guided, Units};

#[derive(Debug)]
pub struct Section {
    pub file: String,
    pub lines: Lines,
    /// As the file holds them, line endings included.
    pub bytes: Vec<u8>,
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
    /// The object id of every file of `files`.
    pub ids: BTreeMap<String, String>,
    /// The files with an uncommitted change that a round waits for: each of `files`, each in a
    /// watched area and each model file that held a watched section.
    pub uncommitted: BTreeSet<String>,
    /// The areas that only the graphs show as watched.
    areas: BTreeSet<String>,
    searched_files: BTreeSet<String>,
}

/// What one part of a review holds.
pub enum Holds<'w> {
    Sections(&'w [Section]),
    /// The units, and the files that stand in none of them.
    Owned(&'w Units, &'w BTreeSet<String>),
    /// Which units are found, and not what they hold.
    Membership(&'w Units),
    Units(&'w Units),
    Searches(&'w [Searched]),
    Files(&'w BTreeSet<String>),
}

impl Watched {
    /// The parts in their order. Only a use has the part of a pattern.
    pub fn parts(&self) -> Vec<(&'static str, Holds<'_>)> {
        let mut parts = vec![
            ("requirement", Holds::Sections(&self.requirement)),
            ("entry", Holds::Sections(&self.entry)),
            ("shared", Holds::Sections(&self.shared)),
            ("owned", Holds::Owned(&self.owned_units, &self.owned)),
            ("mechanisms", Holds::Sections(&self.mechanisms)),
            ("resources", Holds::Membership(&self.resources)),
            ("searches", Holds::Searches(&self.searches)),
            ("tests", Holds::Files(&self.tests)),
            ("measuring", Holds::Units(&self.measuring)),
            ("verification", Holds::Sections(&self.verification)),
        ];
        if !self.pattern.is_empty() {
            parts.push(("pattern", Holds::Sections(&self.pattern)));
        }
        parts
    }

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

/// One command's reading of what reviews watch. Each tree is listed, and each tree's markers are
/// scanned, once for all the reviews of the command.
pub struct Reading<'w> {
    workspace: &'w Workspace,
    model: &'w Model,
    /// The files of the model repository.
    disk: Disk<'w>,
    trees: BTreeMap<String, Read<'w>>,
    scanned: BTreeMap<String, Vec<Marker>>,
    /// A repository with no checkout in which what the review watches partly lies.
    unread: Option<String>,
    failed_area: Option<String>,
}

/// Why what a review watches could not be computed.
pub struct Stopped {
    pub fault: Fault,
    /// The area whose graph builder failed, when the review watches it.
    pub failed_area: Option<String>,
    pub unread: Option<String>,
}

impl<'w> Reading<'w> {
    pub fn new(workspace: &'w Workspace) -> Reading<'w> {
        let model_git = workspace.model_checkout().map_or(&workspace.git, |checkout| &checkout.git);
        Reading {
            workspace,
            model: &workspace.model,
            disk: Disk { root: model_git.root() },
            trees: BTreeMap::new(),
            scanned: BTreeMap::new(),
            unread: None,
            failed_area: None,
        }
    }

    pub fn watched(&mut self, requirement: &Requirement, builds: &mut Builds) -> Result<Watched, Stopped> {
        self.unread = None;
        self.failed_area = None;
        self.compute(requirement, builds).map_err(|fault| Stopped { fault, failed_area: self.failed_area.take(), unread: self.unread.take() })
    }

    fn compute(&mut self, requirement: &Requirement, builds: &mut Builds) -> Result<Watched, Fault> {
        let mut watched = Watched::default();
        let folder = &requirement.folder;
        let file_of = |folder: &ModelFolder, name: &str| format!("{}/{name}", folder.location());

        watched.requirement = self.requirement_sections(&requirement.file, &requirement.id);
        watched.verification = self.requirement_sections(&file_of(folder, "verification.md"), &requirement.id);

        let mut lines: Vec<&RealizationLine> = Vec::new();
        for realization in &self.model.realizations {
            let Home::Folder(home) = &realization.home else {
                continue;
            };
            if !home.holds(folder) {
                continue;
            }
            watched.shared.extend(self.shared_section(realization));
            if home != folder {
                continue;
            }
            if home.kind == FolderKind::Mechanism {
                lines.extend(&realization.shared);
            }
            for entry in realization.entries.iter().filter(|entry| entry.requirement == requirement.id) {
                lines.extend(&entry.lines);
                let section = self.section(&realization.file, entry.line, entry.line + entry.text.len() as u64);
                watched.entry.extend(section);
            }
        }

        let markers = self.markers(requirement).map_err(Fault::Builder)?;
        watched.tests = markers
            .iter()
            .flat_map(|(repository, marked)| marked.iter().map(|marker| self.name_of(repository, &marker.file)))
            .collect();
        let facts = self.code_parts(requirement, &lines, &markers, &mut watched, builds)?;
        for line in &lines {
            match line.word {
                LineWord::Mechanism => watched.mechanisms.extend(self.mechanism(&line.value)),
                LineWord::Search => {
                    let searched = self.search(&line.value, &facts, &mut watched.searched_files).map_err(Fault::Builder)?;
                    watched.searches.push(searched);
                }
                LineWord::Unit => self.own(&line.value, &mut watched.owned).map_err(Fault::Builder)?,
                LineWord::Kind | LineWord::Link | LineWord::Resource => {}
            }
        }
        // A file of a unit is listed with its unit.
        let held: BTreeSet<&String> = watched.owned_units.values().flatten().collect();
        watched.owned.retain(|file| !held.contains(file));
        watched.pattern = self.pattern_sections(requirement);
        self.identify(&mut watched).map_err(Fault::Builder)?;
        self.find_uncommitted(requirement, &lines, &mut watched).map_err(Fault::Builder)?;
        Ok(watched)
    }

    fn text(&self, file: &str) -> String {
        self.disk.read_text(file).unwrap_or_default()
    }

    fn section(&self, file: &str, first: u64, last: u64) -> Option<Section> {
        let lines = model::trimmed_section(&self.text(file), first, last)?;
        Some(self.held(file, lines))
    }

    fn held(&self, file: &str, lines: Lines) -> Section {
        let whole = self.disk.read(file).unwrap_or_default();
        let bytes = whole
            .split_inclusive(|&byte| byte == b'\n')
            .skip(lines.first.saturating_sub(1) as usize)
            .take((lines.last + 1).saturating_sub(lines.first) as usize)
            .flatten()
            .copied()
            .collect();
        Section { file: file.to_string(), lines, bytes }
    }

    fn requirement_sections(&self, file: &str, id: &str) -> Vec<Section> {
        model::requirement_sections(&self.text(file), id)
            .into_iter()
            .map(|lines| self.held(file, lines))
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
            sections.push(self.held(&pattern.file, lines));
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
                sections.push(self.held(&claim.file, lines));
            }
        }
        sections
    }

    fn is_read_here(&self, repository: &str) -> bool {
        repository == self.workspace.repository.name || self.workspace.checkouts.iter().any(|checkout| checkout.repository == repository)
    }

    fn not_read(&mut self, repository: &str) -> String {
        self.unread.get_or_insert_with(|| repository.to_string());
        format!("what the review watches lies partly in the repository `{repository}`, which is not read here. Name its checkout in .azimuth/checkouts.toml")
    }

    fn read(&mut self, repository: &str) -> Result<&Read<'w>, String> {
        if !self.trees.contains_key(repository) {
            let workspace = self.workspace;
            let (git, mounts) = if repository == workspace.repository.name {
                (&workspace.git, &workspace.repository)
            } else {
                let Some(checkout) = workspace.checkouts.iter().find(|checkout| checkout.repository == repository) else {
                    return Err(self.not_read(repository));
                };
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

    fn identify(&mut self, watched: &mut Watched) -> Result<(), String> {
        let workspace = self.workspace;
        let model_repository = workspace.repository.model_repository.as_str();
        let names: Vec<String> = watched.files().into_iter().map(str::to_string).collect();
        for name in names {
            let (repository, path) = name
                .split_once(": ")
                .filter(|(repository, _)| workspace.project.repositories.iter().any(|known| known.name == *repository))
                .unwrap_or((model_repository, name.as_str()));
            let read = self.read(repository)?;
            let id = match read.tree.files.get(path) {
                Some(entry) => entry.id.clone(),
                // An ignored file is in no tree, and nobody can commit it.
                None => read.git.hash_files(&[path.to_string()])?.concat(),
            };
            if read.tree.edits.iter().any(|edit| edit.path() == path) {
                watched.uncommitted.insert(name.clone());
            }
            watched.ids.insert(name, id);
        }
        Ok(())
    }

    /// Adds every other file whose uncommitted change can alter what the review watches once it
    /// is committed, as a removed marker or a deleted file does.
    fn find_uncommitted(&mut self, requirement: &Requirement, lines: &[&RealizationLine], watched: &mut Watched) -> Result<(), String> {
        let workspace = self.workspace;
        let model_repository = workspace.repository.model_repository.as_str();
        let mut areas: BTreeSet<&str> = self.named_areas(requirement, lines);
        areas.extend(
            self.model
                .checks
                .iter()
                .filter(|check| check.requirement == requirement.id)
                .filter_map(|check| check.suite.as_ref().and_then(|declared| workspace.project.suite(&declared.name)))
                .map(|suite| suite.area.as_str()),
        );
        let units = watched.owned_units.keys().chain(watched.resources.keys()).chain(watched.measuring.keys());
        areas.extend(units.map(|(area, _)| area.as_str()).chain(watched.areas.iter().map(String::as_str)));
        let mut anywhere = Vec::new();
        for line in lines.iter().filter(|line| line.word == LineWord::Search) {
            if let Search::Text(scope) | Search::Lines(scope) = Search::read(&line.value)? {
                match scope.area.as_deref().and_then(|area| workspace.project.area(area)) {
                    Some(area) => {
                        areas.insert(&area.name);
                    }
                    None => anywhere.push(scope.glob),
                }
            }
        }

        let mut found = BTreeSet::new();
        for area in areas.into_iter().filter_map(|name| workspace.project.area(name)) {
            let read = self.read(&area.repository)?;
            let mounts = read.mounts.area(&area.name).map_or(&[][..], |mounted| mounted.mounts.as_slice());
            let changed: Vec<String> = read.tree.edits.iter().map(Edit::path).filter(|path| mounts.iter().any(|mount| covers(mount, path))).map(str::to_string).collect();
            found.extend(changed.iter().map(|path| self.name_of(&area.repository, path)));
        }
        let folder = format!("{}/", requirement.folder.location());
        for edit in &self.read(model_repository)?.tree.edits {
            let path = edit.path();
            // A deleted shared part leaves no section to show that its file held one.
            let held_shared = matches!(edit, Edit::Deleted { .. }) && path.strip_suffix("realization.md").is_some_and(|above| folder.starts_with(above));
            if held_shared || anywhere.iter().any(|pattern| glob(pattern, path)) {
                found.insert(path.to_string());
            }
        }
        watched.uncommitted.extend(found);
        Ok(())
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
            // The code of the other repositories is still read, because a failed builder there
            // is the reason that goes first.
            if !self.is_read_here(&repository) {
                self.not_read(&repository);
                continue;
            }
            if !self.scanned.contains_key(&repository) {
                let project = &self.workspace.project;
                let read = self.read(&repository)?;
                let markers = markers::scan(&Disk { root: read.git.root() }, project, &repository, &read.tree.files);
                self.scanned.insert(repository.clone(), markers);
            }
            let marked: Vec<Marker> = self.scanned[&repository]
                .iter()
                .filter(|marker| wanted.contains(&(marker.check.as_str(), marker.suite.as_str())))
                .cloned()
                .collect();
            found.insert(repository, marked);
        }
        Ok(found)
    }
}
