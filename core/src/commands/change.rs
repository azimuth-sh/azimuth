//! `azimuth change diff`: what did this change do to the model? It compares the working tree
//! with the common ancestor of the current commit and the target branch, and never fetches.

use std::collections::BTreeSet;

use serde_json::{json, Value};

use crate::change::{self, Change, Lists, Side};
use crate::git::Git;
use crate::graph::{self, OfRepository};
use crate::markers;
use crate::model;
use crate::output::{self, status};
use crate::project;
use crate::repository::{self, REPOSITORY_FILE};
use crate::source::{Disk, Stored};
use crate::structure;
use crate::tree::Tree;
use crate::workspace::Workspace;

pub fn run(target: Option<String>, json: bool) -> i32 {
    let workspace = match output::open_workspace(json) {
        Ok(workspace) => workspace,
        Err(status) => return status,
    };
    output::warn_on_other_version(&workspace);
    let git = &workspace.git;
    let own = workspace.repository.name.as_str();
    let target = target.unwrap_or_else(|| workspace.project.repository(&workspace.repository.name).map(|repository| repository.target.clone()).unwrap_or_default());
    let base = match common_commit(git, &target, "Name another with `--target <ref>`") {
        Ok(base) => base,
        Err(message) => return output::could_not(&message),
    };
    let Some(base_files) = git.tree_of(&base).and_then(|tree| git.tree_entries(&tree)) else {
        return output::could_not(&format!("git does not have the tree of the commit {base}"));
    };
    let tree = match Tree::current(git) {
        Ok(tree) => tree,
        Err(message) => return output::could_not(&message),
    };

    let stored = match Stored::new(git, &base_files) {
        Ok(stored) => stored,
        Err(message) => return output::could_not(&message),
    };
    let base_project = project::read(&stored).ok();
    // A model that the target cannot read compares as what could be read of it; the working
    // tree, which this change is about, reads without errors or the command stopped above.
    let (base_model, _) = model::read(&stored);
    // As with the model, a target whose profiles cannot all be read gives what could be read.
    let base_profiles = match repository::read(&stored, REPOSITORY_FILE) {
        Ok(Some(file)) => structure::read(&stored, &file).0,
        _ => Vec::new(),
    };
    let base_markers = markers::scan(&stored, base_project.as_ref().unwrap_or(&workspace.project), own, &base_files);
    if let Some(message) = stored.error() {
        return output::could_not(&message);
    }
    let markers_now = markers::scan(&Disk { root: git.root() }, &workspace.project, own, &tree.files);

    let code = match graph::read_each(&OfRepository::here(&workspace)) {
        Ok(code) => code,
        Err(fault) => return output::fault(fault, json),
    };
    graph::print_faults(&code.faults);
    let judged = judged_by_code(&workspace, &code);

    let change = change::compare(
        &Side { repository: own, files: &base_files, project: base_project.as_ref(), model: &base_model, markers: &base_markers, structure_profiles: &base_profiles },
        &Side { repository: own, files: &tree.files, project: Some(&workspace.project), model: &workspace.model, markers: &markers_now, structure_profiles: &workspace.structure_profiles },
        &judged,
    );

    if json {
        output::document(&document(&target, &base, &change));
    } else {
        print!("{}", text(&target, &base, &change));
    }
    status::FINE
}

/// Whether the code says that the file is part of the judge, wherever it stands: it holds
/// apparatus, or the builder could not read it, so it may hold some.
fn judged_by_code<'a>(workspace: &'a Workspace, code: &'a graph::Read) -> impl Fn(&str) -> bool + 'a {
    let mut files = BTreeSet::new();
    for graph in &code.graphs {
        for unit in graph.entries("units").iter().filter(|unit| unit["role"] == "apparatus") {
            files.extend(unit["files"].as_array().into_iter().flatten().filter_map(|file| file["file"].as_str()));
        }
        files.extend(graph.entries("unreadable").iter().filter_map(|entry| entry.as_str().or(entry["file"].as_str())));
    }
    move |path| {
        files.contains(path)
            || workspace
                .repository
                .areas
                .iter()
                .filter(|area| code.failed_areas.contains(&area.name))
                .any(|area| area.mounts.iter().any(|mount| repository::covers(mount, path)))
    }
}

/// The commit to compare with. On the target branch itself the change is the working tree
/// against the last commit. Elsewhere it is the common ancestor with the remote-tracking copy of
/// the target as last fetched, or with the local one when no remote has it.
pub fn common_commit(git: &Git, target: &str, advice: &str) -> Result<String, String> {
    let head = git.head_commit().ok_or("the branch has no commit yet, so there is no change to compare")?;
    if git.current_branch().as_deref() == Some(target) {
        return Ok(head);
    }
    let mut remotes = git.remotes();
    remotes.sort_by_key(|remote| remote != "origin");
    let reference = remotes
        .iter()
        .map(|remote| format!("refs/remotes/{remote}/{target}"))
        .find(|reference| git.commit_of(reference).is_some())
        .unwrap_or_else(|| target.to_string());
    if git.commit_of(&reference).is_none() {
        return Err(format!("the target `{target}` is not in this clone. {advice}"));
    }
    git.merge_base(&head, &reference).ok_or_else(|| {
        format!("the common commit is not in this clone: git holds no commit shared by HEAD and `{target}`. Fetch the missing history, for example with `git fetch --unshallow`")
    })
}

fn lists_json(lists: &Lists) -> Value {
    json!({ "added": lists.added, "changed": lists.changed, "removed": lists.removed })
}

fn document(target: &str, base: &str, change: &Change) -> Value {
    json!({
        "format": "change-2",
        "target": target,
        "base": base,
        "class": change.class.to_string(),
        "class_reasons": change.class_reasons,
        "requirements": lists_json(&change.requirements),
        "scenarios": lists_json(&change.scenarios),
        "checks": lists_json(&change.checks),
        "markers_removed": change.markers_removed,
        "not_compared": change.not_compared,
        "rigor_lowered": change.rigor_lowered.iter().map(|lowered| json!({ "kind": lowered.kind, lowered.subject: lowered.id })).collect::<Vec<_>>(),
        "suites_moved": change.suites_moved.iter().map(|moved| json!({ "check": moved.check, "from": moved.from, "to": moved.to })).collect::<Vec<_>>(),
        "patterns": lists_json(&change.patterns),
        "uses_reached": change.uses_reached.iter().map(|reached| reached.requirement.as_str()).collect::<Vec<_>>(),
        "checks_with_own_claim": change.checks_with_own_claim,
    })
}

fn text(target: &str, base: &str, change: &Change) -> String {
    let mut text = format!("class {}, compared with {target} at {}\n", change.class, &base[..base.len().min(7)]);
    for path in &change.class_reasons {
        let reason = if path == project::PROJECT_FILE { "a change to `starts` or to a component declaration is class D" } else { "every change to this file is class D" };
        text.push_str(&format!("{path}: {reason}\n"));
    }
    for (which, names) in [("added", &change.patterns.added), ("changed", &change.patterns.changed), ("removed", &change.patterns.removed)] {
        for name in names {
            text.push_str(&format!("Pattern {name} {which}\n"));
            if which == "changed" {
                for reached in change.uses_reached.iter().filter(|reached| reached.pattern == *name) {
                    text.push_str(&format!("  reaches the use {}\n", reached.requirement));
                }
            }
        }
    }
    for id in &change.checks_with_own_claim {
        text.push_str(&format!("the Check {id} has prose of its own under a changed claim of the pattern\n"));
    }
    for (noun, lists) in [("Requirements", &change.requirements), ("Scenarios", &change.scenarios), ("Checks", &change.checks)] {
        for (which, ids) in [("added", &lists.added), ("changed", &lists.changed), ("removed", &lists.removed)] {
            if !ids.is_empty() {
                text.push_str(&format!("{noun} {which}:\n"));
                for id in ids {
                    text.push_str(&format!("  {id}\n"));
                }
            }
        }
    }
    if change.markers_removed > 0 {
        let noun = if change.markers_removed == 1 { "marker" } else { "markers" };
        text.push_str(&format!("{} {noun} removed\n", change.markers_removed));
    }
    for lowered in &change.rigor_lowered {
        let id = &lowered.id;
        let what = match lowered.kind {
            "checks" => format!("the Requirement {id} lost its `Checks: required`"),
            "review" => format!("the Requirement {id} lost its `Review: required`"),
            "reviewers" => format!("the Requirement {id} asks for fewer reviewers"),
            "focus" => format!("the Requirement {id} lost a `Focus:` line"),
            _ => format!("the Check {id} lost its `Reuse:` line"),
        };
        text.push_str(&format!("rigor lowered: {what}\n"));
    }
    for moved in &change.suites_moved {
        text.push_str(&format!("suite moved: the Check {} went from the suite {} to the suite {}\n", moved.check, moved.from, moved.to));
    }
    for path in &change.not_compared {
        text.push_str(&format!("{path}: tests in this file were not compared\n"));
    }
    text
}
