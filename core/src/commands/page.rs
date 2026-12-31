//! `azimuth change page`: one static HTML page of the change in progress, for a person to read.
//! What it shows is read from the model repository, against the base `azimuth change diff` uses.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::{Command, Stdio};

use crate::change::{self, Side};
use crate::commands::change::common_commit;
use crate::git::{Entry, Git};
use crate::model::{self, Home, Model, Pattern, Requirement};
use crate::output::{self, status};
use crate::proposals::{self, CHANGES_FOLDER};
use crate::source::{Disk, Source, Stored};
use crate::store::{self, WORKTREE_FOLDER};
use crate::tree::Tree;
use crate::workspace::Workspace;

const PAGES_FOLDER: &str = "pages";
const PAGE: &str = "change.html";
const MARK: &str = "<p class=\"mark\">not committed</p>\n";

const STYLE: &str = "body{font-family:system-ui,sans-serif;line-height:1.5;max-width:48rem;margin:2rem auto;padding:0 1rem}\
section{border-top:1px solid #ccc;margin-top:2rem}\
.text{white-space:pre-wrap;margin:.25rem 0 1rem}\
.mark{display:inline-block;background:#fde68a;color:#000;padding:0 .5rem}\
summary{cursor:pointer}\
@media (prefers-color-scheme:dark){body{background:#111;color:#ddd}}";

pub fn run(chosen: Option<String>, open: bool) -> i32 {
    let workspace = match output::open_workspace(false) {
        Ok(workspace) => workspace,
        Err(status) => return status,
    };
    output::warn_on_other_version(&workspace);
    let html = match page(&workspace, chosen.as_deref()) {
        Ok(html) => html,
        Err(message) => return output::could_not(&message),
    };
    let path = match write(workspace.git.root(), &html) {
        Ok(path) => path,
        Err(message) => return output::could_not(&message),
    };
    println!("{}", path.display());
    if open {
        open_page(&path);
    }
    status::FINE
}

fn write(root: &Path, html: &str) -> Result<std::path::PathBuf, String> {
    let worktree_folder = root.join(WORKTREE_FOLDER);
    store::ensure_worktree_folder(&worktree_folder)?;
    let folder = worktree_folder.join(PAGES_FOLDER);
    std::fs::create_dir_all(&folder).map_err(|error| format!("create {}: {error}", folder.display()))?;
    let path = folder.join(PAGE);
    std::fs::write(&path, html).map_err(|error| format!("write {}: {error}", path.display()))?;
    Ok(path)
}

/// The opener is found through `PATH`. A page that cannot be opened is still written, so this
/// never fails the command.
fn open_page(path: &Path) {
    let opener = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    let outcome = Command::new(opener).arg(path).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    let failure = match outcome {
        Ok(status) if status.success() => return,
        Ok(status) => status.to_string(),
        Err(error) => error.to_string(),
    };
    eprintln!("could not open the page with `{opener}`: {failure}");
}

/// The model and the text of one file as a commit holds them.
fn committed(git: &Git, files: &BTreeMap<String, Entry>, file: Option<&str>) -> Result<(Model, Option<String>), String> {
    let stored = Stored::new(git, files)?;
    // A model that the commit cannot read compares as what could be read of it.
    let (model, _) = model::read(&stored);
    let text = file.and_then(|file| stored.read_text(file));
    match stored.error() {
        Some(message) => Err(message),
        None => Ok((model, text)),
    }
}

fn files_of_commit(git: &Git, commit: &str) -> Result<BTreeMap<String, Entry>, String> {
    git.tree_of(commit)
        .and_then(|tree| git.tree_entries(&tree))
        .ok_or_else(|| format!("git does not have the tree of the commit {commit}"))
}

fn page(workspace: &Workspace, chosen: Option<&str>) -> Result<String, String> {
    let git = workspace.model_checkout().map_or(&workspace.git, |checkout| &checkout.git);
    let repository = workspace.repository.model_repository.as_str();
    let target = workspace.project.repository(repository).map(|repository| repository.target.clone()).unwrap_or_default();
    let base = common_commit(git, &target, "Fetch it first")?;
    let base_files = files_of_commit(git, &base)?;
    let now = Tree::current(git)?;
    let head_files = git.tree_entries(&now.base).ok_or_else(|| format!("git does not have the tree {}", now.base))?;

    let folder = change_folder(&base_files, &now.files, chosen)?;
    let proposal_file = folder.as_ref().map(|name| format!("{CHANGES_FOLDER}/{name}/proposal.md"));
    let proposal = proposal_file.as_deref().and_then(|file| Disk { root: git.root() }.read_text(file));

    let (base_model, _) = committed(git, &base_files, None)?;
    let (head_model, head_proposal) = committed(git, &head_files, proposal_file.as_deref())?;
    let model = &workspace.model;

    let mut body = String::new();
    body.push_str("<h1>Proposal</h1>\n");
    match (&proposal_file, &proposal) {
        (Some(file), Some(text)) => {
            body.push_str(&format!("<p><code>{}</code></p>\n", escape(file)));
            if head_proposal.as_ref() != Some(text) {
                body.push_str(MARK);
            }
            body.push_str(&block(text));
            if let Some(change) = &folder {
                body.push_str(&initiative_body(&Disk { root: git.root() }, &now.files, change));
            }
        }
        _ => body.push_str("<p>no proposal</p>\n"),
    }

    for requirement in shown_requirements(&base_model, model) {
        let shown = requirement_body(model, requirement);
        let uncommitted = head_model.requirement(&requirement.id).is_none_or(|old| {
            old.folder != requirement.folder || old.evidence != requirement.evidence || requirement_body(&head_model, old) != shown
        });
        body.push_str(&format!("<section>\n<h2>{}</h2>\n", escape(&requirement.id)));
        if uncommitted {
            body.push_str(MARK);
        }
        body.push_str(&shown);
        body.push_str("</section>\n");
    }

    let side = |files, model| Side { repository, files, project: None, model, markers: &[], structure_profiles: &[] };
    let patterns = change::pattern_lists(&side(&base_files, &base_model), &side(&now.files, model));
    for pattern in model.patterns.iter().filter(|pattern| patterns.added.contains(&pattern.name) || patterns.changed.contains(&pattern.name)) {
        body.push_str(&format!("<section>\n<h2>Pattern {}</h2>\n", escape(&pattern.name)));
        if differs_under(&head_files, &now.files, &pattern.folder) {
            body.push_str(MARK);
        }
        body.push_str(&pattern_body(model, pattern));
        body.push_str("</section>\n");
    }

    Ok(format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>Change in progress</title>\n<style>{STYLE}</style>\n</head>\n<body>\n{body}</body>\n</html>\n"
    ))
}

/// The initiative whose map lists the change, with that row. The proposal names none, so the maps
/// are where the link stands.
fn initiative_body(source: &dyn Source, files: &BTreeMap<String, Entry>, change: &str) -> String {
    let rows = proposals::rows_listing(source, files, change);
    if rows.is_empty() {
        return "<p>no initiative's map lists this change</p>\n".to_string();
    }
    rows.iter()
        .map(|row| {
            let name = proposals::initiative_name(row.folder).unwrap_or(row.folder);
            format!(
                "<p>Initiative <code>{}</code></p>\n<dl>\n<dt>Takes from</dt><dd>{}</dd>\n<dt>After</dt><dd>{}</dd>\n</dl>\n",
                escape(name),
                escape(&row.takes_from),
                escape(&row.after)
            )
        })
        .collect()
}

/// The change folder of the change in progress: one that the base does not have.
fn change_folder(base: &BTreeMap<String, Entry>, now: &BTreeMap<String, Entry>, chosen: Option<&str>) -> Result<Option<String>, String> {
    let folders = |files: &BTreeMap<String, Entry>| -> BTreeSet<String> {
        files
            .keys()
            .filter_map(|path| proposals::open_change_of(path))
            .map(str::to_string)
            .collect()
    };
    let old = folders(base);
    let added: Vec<String> = folders(now).into_iter().filter(|name| !old.contains(name)).collect();
    let names = added.join(", ");
    match chosen {
        Some(chosen) if added.iter().any(|name| name == chosen) => Ok(Some(chosen.to_string())),
        Some(chosen) => {
            let adds = if added.is_empty() { "none".to_string() } else { names };
            Err(format!("the branch adds no change folder `{chosen}` under {CHANGES_FOLDER}/. It adds: {adds}"))
        }
        None if added.len() > 1 => Err(format!("the branch adds several change folders under {CHANGES_FOLDER}/: {names}. Choose one with `--change <name>`")),
        None => Ok(added.into_iter().next()),
    }
}

/// The Requirements that the change adds or changes, a changed Scenario included.
fn shown_requirements<'m>(before: &Model, after: &'m Model) -> Vec<&'m Requirement> {
    let requirements = change::requirement_lists(before, after);
    let scenarios = change::scenario_lists(before, after);
    let ids: BTreeSet<&str> = requirements
        .added
        .iter()
        .chain(&requirements.changed)
        .map(String::as_str)
        .chain(
            [&scenarios.added, &scenarios.changed, &scenarios.removed]
                .into_iter()
                .flatten()
                .filter_map(|scenario| scenario.split_once('/').map(|(requirement, _)| requirement)),
        )
        .collect();
    after.requirements.iter().filter(|requirement| ids.contains(requirement.id.as_str())).collect()
}

fn differs_under(one: &BTreeMap<String, Entry>, other: &BTreeMap<String, Entry>, folder: &str) -> bool {
    let prefix = format!("{folder}/");
    crate::tree::differing_paths(one, other).iter().any(|path| path.starts_with(&prefix))
}

/// Everything the page shows of one Requirement below its heading, so that comparing it between
/// two models says whether what a reader sees is committed.
fn requirement_body(model: &Model, requirement: &Requirement) -> String {
    // A use has its pattern's statement; its own lines only name the pattern and fill its terms.
    let statement = if requirement.statement.is_empty() { &requirement.text } else { &requirement.statement };
    let mut body = folded(&block(&statement.join("\n")));

    body.push_str("<h3>Scenarios</h3>\n");
    for scenario in &requirement.scenarios {
        body.push_str(&format!("<p><code>{}</code></p>\n{}", escape(&scenario.id), block(&scenario.text.join("\n"))));
    }

    let home = Home::Folder(requirement.folder.clone());
    let entries = model
        .realizations
        .iter()
        .filter(|realization| realization.home == home)
        .flat_map(|realization| &realization.entries)
        .filter(|entry| entry.requirement == requirement.id);
    for entry in entries {
        body.push_str(&format!("<h3>Entry in realization.md</h3>\n{}", block(&entry.text.join("\n"))));
    }

    let checks: Vec<_> = model.checks.iter().filter(|check| check.requirement == requirement.id).collect();
    if !checks.is_empty() {
        body.push_str("<h3>Checks</h3>\n");
    }
    for check in checks {
        let suite = check.suite.as_ref().map_or("", |suite| suite.name.as_str());
        let reuse = check.reuse.as_ref().map_or_else(String::new, |reuse| format!(", reuse {}: {}", reuse.value.as_str(), escape(&reuse.reason)));
        body.push_str(&format!(
            "<p><code>{}</code> under <code>{}</code>, suite <code>{}</code>{reuse}</p>\n{}",
            escape(&check.id),
            escape(&check.scenario),
            escape(suite),
            block(&check.claim)
        ));
    }
    body
}

/// The pattern as written, its terms unfilled, then each use with its full text folded.
fn pattern_body(model: &Model, pattern: &Pattern) -> String {
    let unfilled = |lines: &[String]| block(&model::fill_block(&model::prose(lines), &[]).join("\n"));
    let mut body = unfilled(&pattern.requirement.text);
    for scenario in &pattern.requirement.scenarios {
        body.push_str(&format!("<p><code>{}</code></p>\n{}", escape(&scenario.id), unfilled(&scenario.text)));
        for claim in pattern.claims.iter().filter(|claim| claim.scenario == scenario.id) {
            let lines: Vec<String> = claim.text().lines().map(str::to_string).collect();
            body.push_str(&unfilled(&lines));
        }
    }
    for used in model.uses_of(pattern) {
        let mut text = block(&used.statement.join("\n"));
        for scenario in &used.scenarios {
            text.push_str(&format!("<p><code>{}</code></p>\n{}", escape(&scenario.id), block(&scenario.text.join("\n"))));
        }
        body.push_str(&format!("<p>Used by <code>{}</code></p>\n{}", escape(&used.id), folded(&text)));
    }
    body
}

fn folded(html: &str) -> String {
    format!("<details>\n<summary>Full text</summary>\n{html}</details>\n")
}

/// Text of a model file as written, without the blank lines at its ends.
fn block(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.iter().position(|line| !line.trim().is_empty()).unwrap_or(lines.len());
    let end = lines.iter().rposition(|line| !line.trim().is_empty()).map_or(start, |end| end + 1);
    format!("<div class=\"text\">{}</div>\n", escape(&lines[start..end].join("\n")))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}
