//! `azimuth status`: where does the project tree stand? It runs nothing and needs no network.

use serde_json::json;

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
    let survey = match Survey::take(&workspace) {
        Ok(survey) => survey,
        Err(message) => return output::could_not(&message),
    };
    let requirements = &workspace.model.requirements;
    let edited_skills = skills::edited_files(workspace.git.root());
    let process = if edited_skills.is_empty() { "default" } else { "differs" };
    let skipped = survey.here().records.skipped;

    if json {
        output::document(&json!({
            "format": "status-1",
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
    let proven = |requirement: &&crate::model::Requirement| views::requirement_state(&survey, requirement) == "proven";
    if requirements.is_empty() {
        println!("No Requirement is in the model yet, so nothing is proven.");
    } else if requirements.iter().all(|requirement| proven(&requirement)) {
        // The quiet line states its scope, so nobody takes it for "the product is proven".
        let noun = if requirements.len() == 1 { "Requirement" } else { "Requirements" };
        println!("{} {noun}, proven on this machine", requirements.len());
    } else {
        for requirement in requirements.iter().filter(|requirement| !proven(requirement) && !under_a_pattern.contains(&requirement.id.as_str())) {
            print!("{}", views::requirement_text(&survey, requirement));
        }
    }
    for pattern in named {
        println!("Pattern {} ({}): {}", pattern.name, pattern.folder, views::pattern_reasons(&survey, pattern).join("; "));
        for used in model.uses_of(pattern) {
            let text = views::requirement_text(&survey, used);
            let shown = if proven(&used) { text.lines().next().unwrap_or_default().to_string() + "\n" } else { text };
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
