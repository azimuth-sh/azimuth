//! The facts of the graph builders. The core starts the builder of each structure profile of this
//! repository and reads one `graph-1` document from its output.

use std::ffi::OsString;
use std::path::Path;

use serde_json::Value;

use crate::launch::{self, Started};
use crate::project::{Project, PROJECT_FILE};
use crate::reading::ReadingError;
use crate::runners;
use crate::store;
use crate::structure::StructureProfile;
use crate::workspace::{Checkout, Workspace};

const FORMAT: &str = "graph-1";
const LISTS: [&str; 11] = [
    "errors",
    "units",
    "unclaimed",
    "unreadable",
    "references",
    "implementations",
    "needs",
    "offers",
    "tests",
    "unread",
    "library_projects",
];

/// The document of the builder of one area, with the component in front of the address of every
/// offer.
pub struct Graph {
    pub area: String,
    /// The component that the area is part of. `None` for a library area.
    pub component: Option<String>,
    /// The offers of a library area. No component can offer them, so they are no part of the
    /// document that links and printed facts are read from.
    pub library_offers: Vec<Value>,
    document: Value,
}

impl Graph {
    /// The entries of one list. An absent list is empty.
    pub fn entries(&self, list: &str) -> &[Value] {
        self.document[list].as_array().map_or(&[], Vec::as_slice)
    }

    /// The `name` and `version` of the builder, and what else it says of itself.
    pub fn builder(&self) -> &Value {
        &self.document["builder"]
    }

    /// Each declared fact with its rows.
    pub fn facts(&self) -> impl Iterator<Item = (&str, &[Value])> {
        self.document["facts"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(name, rows)| {
                (
                    name.as_str(),
                    rows.as_array().map_or(&[][..], Vec::as_slice),
                )
            })
    }
}

pub enum Fault {
    /// A builder refuses keys that only it reads.
    Reading(Vec<ReadingError>),
    /// A builder gave no document that the core can read.
    Builder(String),
}

/// A repository whose builders the core starts: this one, or one that a checkout stands for.
pub struct OfRepository<'w> {
    root: &'w Path,
    project: &'w Project,
    project_file: OsString,
    profiles: &'w [StructureProfile],
}

impl<'w> OfRepository<'w> {
    pub fn here(workspace: &'w Workspace) -> Self {
        let project_file = match workspace.model_checkout() {
            Some(checkout) => checkout.git.root().join(PROJECT_FILE).into_os_string(),
            None => PROJECT_FILE.into(),
        };
        Self {
            root: workspace.git.root(),
            project: &workspace.project,
            project_file,
            profiles: &workspace.structure_profiles,
        }
    }

    pub fn checkout(
        workspace: &'w Workspace,
        checkout: &'w Checkout,
        profiles: &'w [StructureProfile],
    ) -> Self {
        let project_file = if checkout.repository == workspace.repository.model_repository {
            PROJECT_FILE.into()
        } else {
            let model = workspace.model_checkout().map_or(&workspace.git, |held| &held.git);
            model.root().join(PROJECT_FILE).into_os_string()
        };
        Self {
            root: checkout.git.root(),
            project: &workspace.project,
            project_file,
            profiles,
        }
    }

    /// Each profile that names a builder, with the command.
    fn builders(&self) -> impl Iterator<Item = (&'w StructureProfile, &'w str)> {
        self.profiles
            .iter()
            .filter_map(|profile| Some((profile, profile.builder.as_deref()?)))
    }
}

/// The graphs in the order of the areas. A profile with no builder has none.
pub fn read(workspace: &Workspace) -> Result<Vec<Graph>, Fault> {
    let repository = OfRepository::here(workspace);
    let mut graphs = Vec::new();
    let mut errors = Vec::new();
    for (profile, command) in repository.builders() {
        print_progress(profile);
        let graph = read_one(&repository, profile, command, &|| {})
            .map_err(|failure| Fault::Builder(failure.message()))?;
        errors.extend(refused_keys(&graph, &profile.files[0]));
        graphs.push(graph);
    }
    if errors.is_empty() {
        Ok(graphs)
    } else {
        Err(Fault::Reading(errors))
    }
}

/// The graphs of the builders that gave one, and the areas of those that failed. A failed builder
/// does not stop a command that plans: the files of its area fall back to every Check.
#[derive(Default)]
pub struct Read {
    pub graphs: Vec<Graph>,
    pub failed_areas: Vec<String>,
    /// What each failed builder did, for the command to name.
    pub faults: Vec<String>,
}

pub fn read_each(repository: &OfRepository) -> Result<Read, Fault> {
    let mut read = Read::default();
    let mut errors = Vec::new();
    for (profile, command) in repository.builders() {
        print_progress(profile);
        match read_one(repository, profile, command, &|| {}) {
            Ok(graph) => {
                errors.extend(refused_keys(&graph, &profile.files[0]));
                read.graphs.push(graph);
            }
            Err(Failure::Failed(message)) => {
                read.failed_areas.push(profile.area.clone());
                read.faults.push(message);
            }
            Err(Failure::OtherFormat(message)) => return Err(Fault::Builder(message)),
        }
    }
    if errors.is_empty() {
        Ok(read)
    } else {
        Err(Fault::Reading(errors))
    }
}

pub fn print_faults(faults: &[String]) {
    for message in faults {
        eprintln!("azimuth: {message}");
    }
}

/// A builder may take long on a cold cache, so the command says what it waits for.
fn print_progress(profile: &StructureProfile) {
    eprintln!("reading the code of area {}", profile.area);
}

enum Failure {
    /// The builder is missing, ended with a failure or printed no document.
    Failed(String),
    /// The builder and the core do not agree on the format, which no fallback can mend.
    OtherFormat(String),
}

impl Failure {
    fn message(self) -> String {
        match self {
            Failure::Failed(message) | Failure::OtherFormat(message) => message,
        }
    }
}

/// One more run of one builder, over a tree with planted cases. `before_stop_exit` runs when the
/// command is stopped, before it exits.
pub fn read_planted(
    workspace: &Workspace,
    profile: &StructureProfile,
    command: &str,
    before_stop_exit: &dyn Fn(),
) -> Result<Graph, Fault> {
    let repository = OfRepository::here(workspace);
    let graph = read_one(&repository, profile, command, before_stop_exit)
        .map_err(|failure| Fault::Builder(failure.message()))?;
    let errors = refused_keys(&graph, &profile.files[0]);
    if errors.is_empty() {
        Ok(graph)
    } else {
        Err(Fault::Reading(errors))
    }
}

fn read_one(
    repository: &OfRepository,
    profile: &StructureProfile,
    command: &str,
    before_stop_exit: &dyn Fn(),
) -> Result<Graph, Failure> {
    let root = repository.root;
    let path = &profile.files[0];
    store::ensure_worktree_folder(&root.join(store::WORKTREE_FOLDER))
        .map_err(|message| Failure::Failed(format!("{path}: {message}")))?;
    let program = command
        .split(' ')
        .find(|word| !word.is_empty())
        .unwrap_or_default();
    let fault = |what: String| format!("{path}: the graph builder `{program}` {what}");

    let arguments = arguments(repository, profile);
    let text =
        launch::start_builder(root, command, &arguments, before_stop_exit).map_err(|started| {
            Failure::Failed(match started {
                Started::No(why) => {
                    let install = runners::builder_install_line(command)
                        .map(|line| format!(". Install it: {line}"))
                        .unwrap_or_default();
                    format!("{path}: the graph builder could not start: {why}{install}")
                }
                Started::Preparation(detail) => format!("{path}: {detail}"),
                Started::Crashed(what) => fault(what),
            })
        })?;
    let mut document: Value = serde_json::from_str(&text)
        .map_err(|error| Failure::Failed(fault(format!("printed no document: {error}"))))?;
    match document["format"].as_str() {
        Some(FORMAT) => {}
        Some(other) => {
            return Err(Failure::OtherFormat(fault(format!(
                "printed a document of the format `{other}`, and this azimuth reads `{FORMAT}`"
            ))))
        }
        None => {
            return Err(Failure::OtherFormat(fault(format!(
                "printed a document with no `format`, and this azimuth reads `{FORMAT}`"
            ))))
        }
    }
    // A list of another type would be read as empty, and its facts would be lost without a word.
    if let Some(list) = LISTS
        .into_iter()
        .find(|list| !document[*list].is_null() && !document[*list].is_array())
    {
        return Err(Failure::Failed(fault(format!(
            "printed a `{FORMAT}` document whose `{list}` is no list"
        ))));
    }
    let facts = &document["facts"];
    if !facts.is_null()
        && !facts
            .as_object()
            .is_some_and(|facts| facts.values().all(Value::is_array))
    {
        return Err(Failure::Failed(fault(format!("printed a `{FORMAT}` document whose `facts` does not hold a list of rows under each name"))));
    }

    let component = repository
        .project
        .components
        .iter()
        .find(|component| component.areas.contains(&profile.area))
        .map(|component| component.name.clone());
    let mut library_offers = Vec::new();
    match &component {
        Some(component) => {
            for offer in document["offers"].as_array_mut().into_iter().flatten() {
                if let Some(address) = offer["address"].as_str() {
                    offer["address"] = Value::String(format!("{component}: {address}"));
                }
            }
        }
        None => {
            if let Some(offers) = document.get_mut("offers").and_then(Value::as_array_mut) {
                library_offers = std::mem::take(offers);
            }
        }
    }
    // A rule tests the areas and the unit of an edge as columns. A builder knows only the area it
    // reads, so where its resources live is applied here.
    let resource_areas = repository.project.area(&profile.area).map(|area| &area.resources);
    let rows = document
        .get_mut("facts")
        .and_then(|facts| facts.get_mut("resource"))
        .and_then(Value::as_array_mut);
    for row in rows.into_iter().flatten() {
        let unit = row["unit"].clone();
        if let Some(columns) = row["columns"].as_object_mut() {
            let area = columns
                .get("kind")
                .and_then(Value::as_str)
                .and_then(|kind| resource_areas?.get(kind))
                .unwrap_or(&profile.area)
                .clone();
            columns.insert("area".to_string(), Value::String(area));
            columns.insert(
                "edge_area".to_string(),
                Value::String(profile.area.clone()),
            );
            if unit.is_string() {
                columns.insert("unit".to_string(), unit);
            }
        }
    }
    Ok(Graph {
        area: profile.area.clone(),
        component,
        library_offers,
        document,
    })
}

/// The paths are from the root, where the builder works, except the project file of another checkout.
fn arguments(repository: &OfRepository, profile: &StructureProfile) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = vec!["--root".into(), repository.root.into()];
    for file in &profile.files {
        arguments.extend(["--profile".into(), file.into()]);
    }
    arguments.extend([
        "--area".into(),
        profile.area.as_str().into(),
        "--project-file".into(),
        repository.project_file.clone(),
        "--cache".into(),
        format!("{}/graph/{}/", store::WORKTREE_FOLDER, profile.area).into(),
    ]);
    arguments
}

fn refused_keys(graph: &Graph, profile: &str) -> Vec<ReadingError> {
    graph
        .entries("errors")
        .iter()
        .map(|error| {
            ReadingError::new(
                "structure profile",
                error["file"].as_str().unwrap_or(profile),
                error["line"].as_u64().unwrap_or(1),
                error["message"]
                    .as_str()
                    .unwrap_or("the graph builder refuses this and gives no message"),
            )
        })
        .collect()
}
