//! Where the tree stands: each Check's fingerprint on the tree of the repository its suite lives
//! in, and its state from that repository's local records. Reading commands and the planning of
//! a run both start here.

use std::collections::BTreeMap;

use crate::commands::structure;
use crate::fingerprint::{self, Fingerprint};
use crate::git::Git;
use crate::graph::{self, Fault, Graph};
use crate::markers::{self, Marker};
use crate::source::Disk;
use crate::state::{Evaluation, Evaluator, State};
use crate::store::{Records, Store};
use crate::tree::{self, Tree};
use crate::verdicts::{CodeParts, Inputs};
use crate::workspace::Workspace;

/// One repository read: its tree, its markers and its local records.
pub struct Home<'w> {
    pub repository: &'w str,
    pub git: &'w Git,
    pub tree: Tree,
    pub object_format: String,
    pub store: Store,
    pub records: Records,
    pub markers: Vec<Marker>,
}

/// Where a Check lives, as far as the checkouts this worktree names show it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place<'s> {
    /// In the suites of the repository this command runs in.
    Here,
    /// In the suites of another repository that a checkout stands for.
    Elsewhere(&'s str),
    /// In a suite of a repository whose checkout this worktree does not name.
    Unread,
}

pub struct Survey<'w> {
    pub workspace: &'w Workspace,
    /// This repository first, then each checkout in the order of the checkouts file.
    pub homes: Vec<Home<'w>>,
    pub markers: Vec<Marker>,
    pub fingerprints: BTreeMap<String, Fingerprint>,
    pub evaluations: BTreeMap<String, Evaluation>,
    /// What the graph builders of this repository report.
    pub code: graph::Read,
}

impl<'w> Survey<'w> {
    pub fn take(workspace: &'w Workspace) -> Result<Survey<'w>, Fault> {
        let mut homes = vec![home(workspace, &workspace.repository.name, &workspace.git).map_err(Fault::Builder)?];
        for checkout in &workspace.checkouts {
            homes.push(home(workspace, &checkout.repository, &checkout.git).map_err(Fault::Builder)?);
        }
        let code = if workspace.model.checks.is_empty() {
            graph::Read { graphs: Vec::new(), failed_areas: Vec::new() }
        } else {
            graph::read_each(workspace).map_err(Fault::Reading)?
        };
        let markers: Vec<Marker> = homes.iter().flat_map(|home| home.markers.iter().map(clone_marker)).collect();
        let mut survey = Survey { workspace, homes, markers, fingerprints: BTreeMap::new(), evaluations: BTreeMap::new(), code };
        let graphs: Vec<&Graph> = survey.code.graphs.iter().collect();
        let areas = structure::areas_of(workspace, &graphs);
        let parts = CodeParts::new(workspace, &survey.code, &areas);
        let mut computed = Vec::new();
        for check in &workspace.model.checks {
            let place = survey.place(&check.id);
            let index = survey.home_index_of(&check.id).unwrap_or(0);
            let home = &survey.homes[index];
            let inputs: Option<Inputs<'_, '_>> = if place == Place::Here {
                survey
                    .suite_of(&check.id)
                    .and_then(|suite| workspace.project.suite(suite))
                    .and_then(|suite| {
                        let markers: Vec<&Marker> = home
                            .markers
                            .iter()
                            .filter(|marker| marker.check == check.id && marker.suite == suite.name)
                            .collect();
                        parts.of_check(suite, &markers)
                    })
            } else {
                None
            };
            let is_input = |path: &str| inputs.as_ref().is_none_or(|inputs| inputs.holds(path));
            let files_digest = match &inputs {
                Some(_) => tree::files_digest(&home.tree.files.iter().filter(|(path, _)| is_input(path)).map(|(path, entry)| (path.clone(), entry.clone())).collect()),
                None => home.tree.files_digest(),
            };
            let fingerprint =
                fingerprint::of_check(&check.claim, &workspace.model.condition_of(check), &files_digest, &home.object_format);
            let evaluation = if place == Place::Unread {
                Evaluation::not_read_here()
            } else {
                let results: Vec<_> = home.records.of_check(&check.id).collect();
                let mut evaluation = Evaluator::new(home.git, &home.tree).evaluate(check, &fingerprint, &results, &is_input);
                if evaluation.state == State::Owed && evaluation.detail.is_none() && !survey.is_marked(&check.id) {
                    let suite = survey.suite_of(&check.id).unwrap_or_default();
                    evaluation.detail = Some(format!("no test is marked for this Check in its suite `{suite}`"));
                }
                evaluation
            };
            computed.push((check.id.clone(), fingerprint, evaluation));
        }
        drop(parts);
        drop(areas);
        for (check, fingerprint, evaluation) in computed {
            survey.fingerprints.insert(check.clone(), fingerprint);
            survey.evaluations.insert(check, evaluation);
        }
        Ok(survey)
    }

    pub fn here(&self) -> &Home<'w> {
        &self.homes[0]
    }

    pub fn home(&self, repository: &str) -> Option<&Home<'w>> {
        self.homes.iter().find(|home| home.repository == repository)
    }

    /// The suite the Check's `Suite:` line names.
    pub fn suite_of(&self, check: &str) -> Option<&str> {
        self.workspace.model.check(check)?.suite.as_ref().map(|declared| declared.name.as_str())
    }

    /// Whether a test in the Check's own suite is marked for it. A marker in another suite is
    /// not the Check's test.
    pub fn is_marked(&self, check: &str) -> bool {
        let Some(suite) = self.suite_of(check) else {
            return false;
        };
        self.markers.iter().any(|marker| marker.check == check && marker.suite == suite)
    }

    /// The repository of the suite the Check names, whether or not this worktree reads it.
    pub fn suite_repository_of(&self, check: &str) -> Option<&str> {
        let suite = self.workspace.project.suite(self.suite_of(check)?)?;
        self.workspace.project.area(&suite.area).map(|area| area.repository.as_str())
    }

    /// The repository of the suite the Check names, when this worktree reads it.
    pub fn repository_of(&self, check: &str) -> Option<&str> {
        self.suite_repository_of(check).filter(|repository| self.home(repository).is_some())
    }

    fn home_index_of(&self, check: &str) -> Option<usize> {
        let repository = self.repository_of(check)?;
        self.homes.iter().position(|home| home.repository == repository)
    }

    pub fn place(&self, check: &str) -> Place<'_> {
        match self.repository_of(check) {
            Some(repository) if repository == self.here().repository => Place::Here,
            Some(repository) => Place::Elsewhere(repository),
            None => Place::Unread,
        }
    }
}

fn clone_marker(marker: &Marker) -> Marker {
    Marker { repository: marker.repository.clone(), suite: marker.suite.clone(), file: marker.file.clone(), line: marker.line, check: marker.check.clone() }
}

fn home<'w>(workspace: &'w Workspace, repository: &'w str, git: &'w Git) -> Result<Home<'w>, String> {
    let tree = Tree::current(git)?;
    let object_format = git.object_format()?;
    let store = Store::new(git.root(), &git.common_dir()?);
    let records = store.read();
    let markers = markers::scan(&Disk { root: git.root() }, &workspace.project, repository, &tree.files);
    Ok(Home { repository, git, tree, object_format, store, records, markers })
}
