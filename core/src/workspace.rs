//! What every command reads first: this repository, the model it belongs to, and the other
//! checkouts its `.azimuth/checkouts.toml` names. A reading error in any of them stops the
//! command.

use serde_json::{json, Value};

use crate::checkouts::{self, CHECKOUTS_FILE};
use crate::git::Git;
use crate::markers::{self, Marker};
use crate::model::{self, LineWord, Model, Search};
use crate::output;
use crate::project::{self, Project, PROJECT_FILE};
use crate::reading::ReadingError;
use crate::repository::{self, RepositoryFile, REPOSITORY_FILE};
use crate::source::{Disk, Source};
use crate::structure::{self, StructureProfile};
use crate::tree::Tree;

/// The checkout of another repository of the project.
pub struct Checkout {
    pub repository: String,
    /// The folder as `.azimuth/checkouts.toml` writes it.
    pub written: String,
    pub git: Git,
    pub file: RepositoryFile,
}

pub struct Workspace {
    pub git: Git,
    pub repository: RepositoryFile,
    pub project: Project,
    pub model: Model,
    /// The structure profiles of the areas of this repository.
    pub structure_profiles: Vec<StructureProfile>,
    /// The other checkouts, in the order of the checkouts file. The model checkout is one of
    /// them in a repository that is not the model repository.
    pub checkouts: Vec<Checkout>,
}

pub enum Stop {
    /// The model, the project file or a repository file cannot be read as written.
    Reading(Vec<ReadingError>),
    /// The command cannot reach what it reads, such as git.
    Environment(String),
    /// The command cannot start until a person acts, and the message says how.
    Message(String),
}

/// How a repository stands, as the line for each repository read shows it.
pub struct RepositoryLine {
    pub name: String,
    pub folder: String,
    pub branch: Option<String>,
    pub commit: String,
    pub uncommitted_changes: bool,
    /// The branch of this repository, which the other checkout's clone has but the checkout is
    /// not on.
    pub could_have_been_on: Option<String>,
}

impl RepositoryLine {
    pub fn to_text(&self) -> String {
        let mut line = match &self.branch {
            Some(branch) => format!("{}: {}, branch {branch}", self.name, self.folder),
            None => format!("{}: {}, commit {}", self.name, self.folder, &self.commit[..self.commit.len().min(7)]),
        };
        if let Some(branch) = &self.could_have_been_on {
            line.push_str(&format!(", while a branch {branch} exists there"));
        }
        if self.uncommitted_changes {
            line.push_str(", uncommitted changes");
        }
        line
    }

    pub fn to_json(&self) -> Value {
        let mut entry = json!({ "name": self.name, "folder": self.folder, "uncommitted_changes": self.uncommitted_changes });
        match &self.branch {
            Some(branch) => entry["branch"] = json!(branch),
            None => entry["commit"] = json!(self.commit),
        }
        output::set_present(&mut entry, "could_have_been_on", self.could_have_been_on.clone());
        entry
    }
}

const NEITHER_FILE: &str = "this repository holds neither azimuth/repository.toml nor a project file. Two ways out:\n  \
    `azimuth init` to start a project here\n  \
    `azimuth init --model <folder>` to join a project whose model is checked out in <folder>";

impl Workspace {
    pub fn open() -> Result<Workspace, Stop> {
        let git = Git::open_here().map_err(Stop::Environment)?;
        let root = git.root().to_path_buf();
        let has_project_file = root.join(PROJECT_FILE).exists();
        let repository = match repository::read(&Disk { root: &root }, REPOSITORY_FILE) {
            Err(errors) => return Err(Stop::Reading(errors)),
            Ok(Some(file)) => file,
            Ok(None) if has_project_file => {
                return Err(Stop::Reading(vec![ReadingError::new(
                    "repository file",
                    REPOSITORY_FILE,
                    1,
                    "there is no azimuth/repository.toml here, and every repository of a project holds one. `azimuth init` writes it beside the project file",
                )]))
            }
            Ok(None) => return Err(Stop::Message(NEITHER_FILE.to_string())),
        };

        let entries = checkouts::read(&root).map_err(Stop::Reading)?;
        let model_entry_exists = entries.iter().any(|entry| entry.repository == repository.model_repository);
        if !repository.is_model() && !model_entry_exists {
            return Err(Stop::Message(format!(
                "this repository, `{}`, is not the model repository, so {CHECKOUTS_FILE} must name the checkout of `{model}`. Add this line to it:\n  {model} = \"<the folder of a checkout of {model}>\"",
                repository.name,
                model = repository.model_repository
            )));
        }
        let mut errors = Vec::new();
        let mut checkouts = Vec::new();
        for entry in entries.iter().filter(|entry| entry.repository != repository.name) {
            match open_checkout(&root, &repository, entry) {
                Ok(checkout) => checkouts.push(checkout),
                Err(more) => errors.extend(more),
            }
        }
        let model_root = if repository.is_model() {
            root.clone()
        } else {
            match checkouts.iter().find(|checkout| checkout.repository == repository.model_repository) {
                Some(checkout) => checkout.git.root().to_path_buf(),
                None => return Err(Stop::Reading(errors)),
            }
        };
        if !repository.is_model() && has_project_file {
            errors.push(ReadingError::new(
                "project file",
                PROJECT_FILE,
                1,
                format!(
                    "the repository `{}` holds a project file, and only the model repository `{}` does. Move the topology into the project file of `{}`",
                    repository.name, repository.model_repository, repository.model_repository
                ),
            ));
        }
        let model_disk = Disk { root: &model_root };
        if model_disk.read(PROJECT_FILE).is_none() {
            errors.push(ReadingError::new(
                "project file",
                PROJECT_FILE,
                1,
                format!(
                    "the model repository `{}` holds no project file azimuth/project.toml (looked in {}). Run `azimuth init` there",
                    repository.model_repository,
                    model_root.display()
                ),
            ));
            return Err(Stop::Reading(errors));
        }
        let project = project::read(&model_disk);
        let (model, model_errors) = model::read(&model_disk);
        let (structure_profiles, structure_errors) = structure::read(&Disk { root: &root }, &repository);
        match project {
            Ok(project) => {
                errors.extend(repository::check_against_project(&repository, &project, REPOSITORY_FILE));
                // Only a checkout's file says which of its areas have a profile, so every command
                // reads it here, whether or not it reads that repository's code.
                for checkout in &checkouts {
                    let label = format!("{}/{REPOSITORY_FILE}", checkout.written);
                    errors.extend(repository::profiled_resource_errors(&checkout.file, &project, &label));
                }
                errors.extend(structure_errors);
                errors.extend(model_errors);
                errors.extend(search_area_errors(&model, &project));
                errors.extend(suite_errors(&model, &project, &repository.name, &git, &checkouts));
                if errors.is_empty() {
                    Ok(Workspace { git, repository, project, model, structure_profiles, checkouts })
                } else {
                    Err(Stop::Reading(errors))
                }
            }
            Err(more) => {
                errors.extend(more);
                errors.extend(structure_errors);
                errors.extend(model_errors);
                Err(Stop::Reading(errors))
            }
        }
    }

    /// The pinned version when it is not this CLI's own.
    pub fn other_pinned_version(&self) -> Option<&str> {
        (self.project.cli != crate::VERSION).then_some(self.project.cli.as_str())
    }

    pub fn model_checkout(&self) -> Option<&Checkout> {
        if self.repository.is_model() {
            return None;
        }
        self.checkouts.iter().find(|checkout| checkout.repository == self.repository.model_repository)
    }

    /// The repositories of the project that this worktree reads no checkout of.
    pub fn unread_repositories(&self) -> Vec<&str> {
        self.project
            .repositories
            .iter()
            .map(|repository| repository.name.as_str())
            .filter(|name| *name != self.repository.name && !self.checkouts.iter().any(|checkout| checkout.repository == *name))
            .collect()
    }

    /// The line for this repository and for each checkout in the list.
    pub fn repository_lines<'w>(&'w self, checkouts: impl Iterator<Item = &'w Checkout>) -> Vec<RepositoryLine> {
        let own_branch = self.git.current_branch();
        let mut lines = vec![line_of(&self.repository.name, &self.git.root().to_string_lossy(), &self.git, None)];
        for checkout in checkouts {
            lines.push(line_of(&checkout.repository, &checkout.written, &checkout.git, own_branch.as_deref()));
        }
        lines
    }

    pub fn model_lines(&self) -> Vec<RepositoryLine> {
        self.repository_lines(self.model_checkout().into_iter())
    }

    pub fn all_lines(&self) -> Vec<RepositoryLine> {
        self.repository_lines(self.checkouts.iter())
    }
}

/// A Check whose `Suite:` is missing or names no suite of the project file. The message of a
/// missing line names the suites that mark the Check, so the line can be written from it.
fn search_area_errors(model: &Model, project: &Project) -> Vec<ReadingError> {
    let mut errors = Vec::new();
    for realization in &model.realizations {
        let lines = realization.shared.iter().chain(realization.entries.iter().flat_map(|entry| &entry.lines));
        for line in lines.filter(|line| line.word == LineWord::Search) {
            let Ok(search) = Search::read(&line.value) else {
                continue;
            };
            if let Some(area) = search.area().filter(|area| project.area(area).is_none()) {
                let message = format!("`Search: {}` names the area `{area}`, which no [[area]] of {PROJECT_FILE} declares. Correct the area, or declare it", line.value);
                errors.push(ReadingError::new("search", &realization.file, line.line, message));
            }
        }
    }
    errors
}

fn suite_errors(model: &Model, project: &Project, own: &str, git: &Git, checkouts: &[Checkout]) -> Vec<ReadingError> {
    let mut errors = Vec::new();
    let mut markers: Option<Vec<Marker>> = None;
    for check in &model.checks {
        match &check.suite {
            Some(declared) if declared.name.is_empty() => {
                let message = format!("the Check `{}` has a `Suite:` line with no name. Write `Suite: <name>`, with a suite of {PROJECT_FILE}", check.id);
                errors.push(ReadingError::new("suite", &check.file, declared.line, message));
            }
            Some(declared) if project.suite(&declared.name).is_none() => {
                let message = format!(
                    "the Check `{}` names the suite `{}`, which no [[suite]] of {PROJECT_FILE} declares. Write the name of a declared suite",
                    check.id, declared.name
                );
                errors.push(ReadingError::new("suite", &check.file, declared.line, message));
            }
            Some(_) => {}
            None => {
                let markers = markers.get_or_insert_with(|| marked_in_every_repository(project, own, git, checkouts));
                let mut suites: Vec<&str> = Vec::new();
                for marker in markers.iter().filter(|marker| marker.check == check.id) {
                    if !suites.contains(&marker.suite.as_str()) {
                        suites.push(&marker.suite);
                    }
                }
                let advice = match suites.as_slice() {
                    [] => "The Check has no marked test, so no suite marks it. Write `Suite: <name>` with the suite that will hold its tests".to_string(),
                    [only] => format!("Its markers are in the suite `{only}`. Write `Suite: {only}` under the Check"),
                    several => format!(
                        "Its markers are in the suites {}. Write `Suite: <name>` with the one that holds its tests",
                        several.iter().map(|suite| format!("`{suite}`")).collect::<Vec<_>>().join(" and ")
                    ),
                };
                let message = format!("the Check `{}` has no `Suite:` line. A Check names the suite that holds its tests. {advice}", check.id);
                errors.push(ReadingError::new("suite", &check.file, check.line, message));
            }
        }
    }
    errors
}

/// The markers of this repository and of every checkout, read only when a message needs them.
fn marked_in_every_repository(project: &Project, own: &str, git: &Git, checkouts: &[Checkout]) -> Vec<Marker> {
    let mut found = Vec::new();
    let repositories = std::iter::once((own, git)).chain(checkouts.iter().map(|checkout| (checkout.repository.as_str(), &checkout.git)));
    for (name, git) in repositories {
        if let Ok(tree) = Tree::current(git) {
            found.extend(markers::scan(&Disk { root: git.root() }, project, name, &tree.files));
        }
    }
    found
}

fn line_of(name: &str, folder: &str, git: &Git, own_branch: Option<&str>) -> RepositoryLine {
    let branch = git.current_branch();
    let could_have_been_on = own_branch.filter(|own| branch.as_deref() != Some(*own) && git.has_branch(own)).map(str::to_string);
    RepositoryLine {
        name: name.to_string(),
        folder: folder.to_string(),
        branch,
        commit: git.head_commit().unwrap_or_default(),
        uncommitted_changes: git.has_uncommitted_changes(),
        could_have_been_on,
    }
}

fn open_checkout(root: &std::path::Path, repository: &RepositoryFile, entry: &checkouts::Entry) -> Result<Checkout, Vec<ReadingError>> {
    let error = |message: String| vec![ReadingError::new("checkouts file", CHECKOUTS_FILE, 1, message)];
    let named = format!("the entry `{}` of {CHECKOUTS_FILE}", entry.repository);
    if !entry.folder(root).is_dir() {
        return Err(error(format!("{named} names the folder `{}`, which does not exist", entry.written)));
    }
    let git = Git::open_at(&entry.folder(root)).map_err(|message| error(format!("{named} names the folder `{}`: {message}", entry.written)))?;
    let label = format!("{}/{REPOSITORY_FILE}", entry.written);
    let file = match repository::read(&Disk { root: git.root() }, &label) {
        Ok(Some(file)) => file,
        Ok(None) => return Err(error(format!("{named} names the folder `{}`, which holds no {REPOSITORY_FILE}", entry.written))),
        Err(errors) => {
            return Err(errors.into_iter().map(|mut found| {
                found.file = label.clone();
                found
            }).collect())
        }
    };
    let mut errors = Vec::new();
    if file.name != entry.repository {
        errors.extend(error(format!(
            "{named} names the folder `{}`, whose {REPOSITORY_FILE} is of the repository `{}`, not `{}`",
            entry.written, file.name, entry.repository
        )));
    }
    if file.model_repository != repository.model_repository {
        errors.extend(error(format!(
            "{named} names the folder `{}`, whose {REPOSITORY_FILE} names the model repository `{}`, while this repository `{}` names `{}`",
            entry.written, file.model_repository, repository.name, repository.model_repository
        )));
    }
    if errors.is_empty() {
        Ok(Checkout { repository: entry.repository.clone(), written: entry.written.clone(), git, file })
    } else {
        Err(errors)
    }
}
