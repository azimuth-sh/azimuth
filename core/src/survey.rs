//! Where the tree stands: each Check's fingerprint on the tree of the repository its suite lives
//! in, and its state from that repository's local records. Reading commands and the planning of
//! a run both start here.

use std::collections::BTreeMap;

use crate::fingerprint::{self, Fingerprint};
use crate::git::Git;
use crate::markers::{self, Marker};
use crate::source::Disk;
use crate::state::{Evaluation, Evaluator};
use crate::store::{Records, Store};
use crate::tree::Tree;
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
    /// In no suite of a repository read here, while a repository that declares suites is not read.
    Unread,
}

pub struct Survey<'w> {
    pub workspace: &'w Workspace,
    /// This repository first, then each checkout in the order of the checkouts file.
    pub homes: Vec<Home<'w>>,
    pub markers: Vec<Marker>,
    pub fingerprints: BTreeMap<String, Fingerprint>,
    pub evaluations: BTreeMap<String, Evaluation>,
}

impl<'w> Survey<'w> {
    pub fn take(workspace: &'w Workspace) -> Result<Survey<'w>, String> {
        let mut homes = vec![home(workspace, &workspace.repository.name, &workspace.git)?];
        for checkout in &workspace.checkouts {
            homes.push(home(workspace, &checkout.repository, &checkout.git)?);
        }
        let markers: Vec<Marker> = homes.iter().flat_map(|home| home.markers.iter().map(clone_marker)).collect();
        let mut survey = Survey { workspace, homes, markers, fingerprints: BTreeMap::new(), evaluations: BTreeMap::new() };
        let unread = !workspace.unread_repositories_with_suites().is_empty();
        for check in &workspace.model.checks {
            let place = survey.place(&check.id);
            let index = survey.home_index_of(&check.id).unwrap_or(0);
            let home = &survey.homes[index];
            let fingerprint =
                fingerprint::of_check(&check.claim, &workspace.model.condition_of(check), &home.tree.files_digest(), &home.object_format);
            let evaluation = if place == Place::Unread && unread {
                Evaluation::not_read_here()
            } else {
                let results: Vec<_> = home.records.of_check(&check.id).collect();
                Evaluator::new(home.git, &home.tree).evaluate(check, &fingerprint, &results)
            };
            survey.fingerprints.insert(check.id.clone(), fingerprint);
            survey.evaluations.insert(check.id.clone(), evaluation);
        }
        Ok(survey)
    }

    pub fn here(&self) -> &Home<'w> {
        &self.homes[0]
    }

    pub fn home(&self, repository: &str) -> Option<&Home<'w>> {
        self.homes.iter().find(|home| home.repository == repository)
    }

    pub fn suite_of(&self, check: &str) -> Option<&str> {
        markers::suite_of(&self.markers, &self.workspace.project, check)
    }

    /// The repository whose suite marks the Check.
    pub fn repository_of(&self, check: &str) -> Option<&str> {
        let suite = self.workspace.project.suite(self.suite_of(check)?)?;
        self.workspace.project.area(&suite.area).map(|area| area.repository.as_str())
    }

    fn home_index_of(&self, check: &str) -> Option<usize> {
        let repository = self.repository_of(check)?;
        self.homes.iter().position(|home| home.repository == repository)
    }

    pub fn place(&self, check: &str) -> Place<'_> {
        match self.repository_of(check) {
            Some(repository) if repository == self.here().repository => Place::Here,
            Some(repository) => Place::Elsewhere(repository),
            None if self.workspace.unread_repositories_with_suites().is_empty() => Place::Here,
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
