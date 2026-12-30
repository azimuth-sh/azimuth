//! `azimuth lint`: is the description consistent with itself and with the code?

use std::collections::BTreeSet;

use serde_json::json;

use crate::graph::{self, OfRepository};
use crate::lint::{self, Finding, Reach, ReadRepository};
use crate::markers::{self, Marker};
use crate::output::{self, status};
use crate::reading::ReadingError;
use crate::repository::{self, REPOSITORY_FILE};
use crate::source::Disk;
use crate::store::WORKTREE_FOLDER;
use crate::structure::{self, StructureProfile};
use crate::tree::Tree;
use crate::workspace::Workspace;

pub enum Failure {
    Reading(Vec<ReadingError>),
    Message(String),
}

impl From<String> for Failure {
    fn from(message: String) -> Failure {
        Failure::Message(message)
    }
}

/// The findings of this repository, and under `--all` of each repository its checkouts file
/// names, each against its own areas and its markers against the one model.
pub fn collect(workspace: &Workspace, all: bool) -> Result<Vec<Finding>, Failure> {
    let mut repositories = vec![(workspace.repository.name.as_str(), &workspace.git, &workspace.repository)];
    let mut profiles_of_checkouts = Vec::new();
    if all {
        let mut errors = Vec::new();
        for checkout in &workspace.checkouts {
            let label = format!("{}/{REPOSITORY_FILE}", checkout.written);
            errors.extend(repository::check_against_project(&checkout.file, &workspace.project, &label));
            let (profiles, faults) = structure::read(&Disk { root: checkout.git.root() }, &checkout.file);
            profiles_of_checkouts.extend(profiles);
            errors.extend(faults.into_iter().map(|mut fault| {
                fault.file = format!("{}/{}", checkout.written, fault.file);
                fault
            }));
            repositories.push((checkout.repository.as_str(), &checkout.git, &checkout.file));
        }
        if !errors.is_empty() {
            return Err(Failure::Reading(errors));
        }
    }
    let mut markers: Vec<Marker> = Vec::new();
    let mut findings_of_files = Vec::new();
    let mut trees = Vec::new();
    for (name, git, file) in &repositories {
        let tree = Tree::current(git)?;
        markers.extend(markers::scan(&Disk { root: git.root() }, &workspace.project, name, &tree.files));
        findings_of_files.extend(lint::placement_findings(name, &tree.files, file));
        findings_of_files.extend(lint::tracked_findings(name, &git.tracked_under(WORKTREE_FOLDER)?));
        if *name == workspace.repository.model_repository {
            findings_of_files.extend(lint::proposal_findings(name, &Disk { root: git.root() }, &tree.files));
            findings_of_files.extend(lint::initiative_findings(name, &Disk { root: git.root() }, &tree.files));
        }
        trees.push(tree);
    }
    let read: BTreeSet<&str> = repositories.iter().map(|(name, _, _)| *name).collect();
    let every_suite_read = workspace
        .project
        .repositories
        .iter()
        .filter(|repository| workspace.project.suites_of(&repository.name).next().is_some())
        .all(|repository| read.contains(repository.name.as_str()));
    let read_repositories: Vec<ReadRepository> = repositories.iter().zip(&trees).map(|((name, _, file), tree)| ReadRepository { name, mounts: file, files: &tree.files }).collect();
    let structure_profiles: Vec<&StructureProfile> = workspace.structure_profiles.iter().chain(&profiles_of_checkouts).collect();
    let reach = Reach { model_repository: &workspace.repository.model_repository, model_linted: all || workspace.repository.is_model(), every_suite_read, repositories: &read_repositories, structure_profiles: &structure_profiles };
    let mut findings = lint::findings(&workspace.model, &workspace.project, &markers, &reach);
    findings.extend(findings_of_files);
    Ok(findings)
}

pub fn run(json: bool, all: bool) -> i32 {
    let workspace = match output::open_workspace(json) {
        Ok(workspace) => workspace,
        Err(status) => return status,
    };
    output::warn_on_other_version(&workspace);
    let lines = if all { workspace.all_lines() } else { workspace.model_lines() };
    output::print_lines(&lines);
    if all {
        output::print_unread(&workspace);
    }
    let findings = match collect(&workspace, all) {
        Ok(findings) => findings,
        Err(Failure::Reading(errors)) => return output::reading_errors(&errors, json),
        Err(Failure::Message(message)) => return output::could_not(&message),
    };
    // Kept out of `collect`: the commit lane lints after it has read the builders once.
    match graph::read_each(&OfRepository::here(&workspace)) {
        Ok(read) => graph::print_faults(&read.faults),
        Err(fault) => return output::fault(fault, json),
    }

    if json {
        output::document(&json!({
            "format": "lint-1",
            "findings": findings.iter().map(|finding| finding.to_json(all)).collect::<Vec<_>>(),
            "repositories": output::lines_json(&lines),
        }));
    } else if findings.is_empty() {
        println!("lint: no finding");
    } else {
        let own = all.then_some(workspace.repository.name.as_str());
        for finding in &findings {
            println!("{}", finding.to_text(own));
        }
        println!("lint: {} finding{}", findings.len(), if findings.len() == 1 { "" } else { "s" });
    }
    if !findings.iter().any(|finding| finding.stops_merge) {
        status::FINE
    } else {
        status::NOT_FINE
    }
}
