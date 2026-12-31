//! `azimuth status`: where does the project tree stand? It starts no test and needs no network.

use serde_json::json;

use crate::graph;
use crate::output::{self, status};
use crate::skills;
use crate::survey::Survey;
use crate::views;

pub fn run(json: bool) -> i32 {
    let workspace = match output::open_workspace(json) {
        Ok(workspace) => workspace,
        Err(status) => return status,
    };
    output::warn_on_other_version(&workspace);
    let lines = workspace.all_lines();
    output::print_lines(&lines);
    let mut survey = match Survey::take(&workspace, &|_| true) {
        Ok(survey) => survey,
        Err(fault) => return output::fault(fault, json),
    };
    graph::print_faults(&survey.faults);
    match survey.judge_reviews() {
        Ok(faults) => graph::print_faults(&faults),
        Err(fault) => return output::fault(fault, json),
    }
    let requirements = &workspace.model.requirements;
    let edited_skills = skills::edited_files(workspace.git.root());
    let process = if edited_skills.is_empty() { "default" } else { "differs" };
    let skipped = survey.here().records.skipped;

    if json {
        output::document(&json!({
            "format": "status-2",
            "requirements": requirements.iter().map(|requirement| views::requirement_entry(&survey, requirement)).collect::<Vec<_>>(),
            "patterns": workspace.model.patterns.iter().map(|pattern| views::pattern_entry(&survey, pattern)).collect::<Vec<_>>(),
            "skipped_records": skipped,
            "process": process,
            "repositories": output::lines_json(&lines),
        }));
        return status::FINE;
    }

    let model = &workspace.model;
    // A pattern is named for two reasons only, and under it each of its uses is listed with its state.
    let named: Vec<_> = model.patterns.iter().filter(|pattern| !views::pattern_reasons(&survey, pattern).is_empty()).collect();
    let under_a_pattern: Vec<&str> = named.iter().flat_map(|pattern| model.uses_of(pattern)).map(|used| used.id.as_str()).collect();
    let incomplete = |requirement: &&crate::model::Requirement| views::requirement_state(&survey, requirement) == views::INCOMPLETE;
    if requirements.is_empty() {
        println!("No Requirement is in the model yet, so nothing is proven.");
    } else if !requirements.iter().any(|requirement| incomplete(&requirement)) {
        let unassessed = requirements.iter().filter(|requirement| views::requirement_state(&survey, requirement) == views::NOT_ASSESSED).count();
        println!("{}", quiet_line(requirements.len() - unassessed, unassessed));
    } else {
        for requirement in requirements.iter().filter(|requirement| incomplete(requirement) && !under_a_pattern.contains(&requirement.id.as_str())) {
            print!("{}", views::requirement_text(&survey, requirement));
        }
    }
    for pattern in named {
        println!("Pattern {} ({}): {}", pattern.name, pattern.folder, views::pattern_reasons(&survey, pattern).join("; "));
        for used in model.uses_of(pattern) {
            let text = views::requirement_text(&survey, used);
            let shown = if incomplete(&used) { text } else { text.lines().next().unwrap_or_default().to_string() + "\n" };
            for line in shown.lines() {
                println!("  {line}");
            }
        }
    }
    if skipped > 0 {
        println!("{skipped} stored records were skipped, because this version cannot read them.");
    }
    for path in edited_skills {
        println!("the process here differs from the default: {path} was edited after it was installed.");
    }
    status::FINE
}

/// The line states its scope, so nobody takes it for "the product is proven".
fn quiet_line(proven: usize, unassessed: usize) -> String {
    let counted = |count: usize| format!("{count} {}", if count == 1 { "Requirement" } else { "Requirements" });
    match (proven, unassessed) {
        (_, 0) => format!("{}, proven on this machine", counted(proven)),
        (0, _) => format!("{}, not assessed", counted(unassessed)),
        _ => format!("{}, proven on this machine; {unassessed} not assessed", counted(proven)),
    }
}
