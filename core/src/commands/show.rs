//! `azimuth requirement show` and `azimuth check show`: one named thing and why it stands as it does.

use serde_json::json;

use crate::graph;
use crate::output::{self, status};
use crate::survey::Survey;
use crate::views;

pub fn requirement(id: &str, json: bool) -> i32 {
    let workspace = match output::open_workspace(json) {
        Ok(workspace) => workspace,
        Err(status) => return status,
    };
    output::warn_on_other_version(&workspace);
    let model = &workspace.model;
    let requirement = model.requirement(id);
    let pattern = model.pattern_of_requirement(id);
    if requirement.is_none() && pattern.is_none() {
        return output::could_not(&format!("no Requirement has the id `{id}`"));
    }
    let mut survey = match Survey::take(&workspace, &|_| true) {
        Ok(survey) => survey,
        Err(fault) => return output::fault(fault, json),
    };
    graph::print_faults(&survey.faults);
    match survey.judge_reviews() {
        Ok(faults) => graph::print_faults(&faults),
        Err(fault) => return output::fault(fault, json),
    }
    let (mut document, text) = match (requirement, pattern) {
        (Some(requirement), _) => {
            let text = views::requirement_show_text(&survey, requirement);
            let mut document = views::requirement_entry(&survey, requirement);
            if requirement.pattern.is_some() {
                document["fills"] = requirement.fills.iter().map(|fill| json!({ "term": fill.term, "value": fill.value })).collect();
                document["text"] = text.clone().into();
            }
            (document, text)
        }
        (None, Some(pattern)) => {
            let text = views::pattern_text(&survey, pattern);
            let mut document = views::pattern_entry(&survey, pattern);
            document["text"] = text.clone().into();
            (document, text)
        }
        (None, None) => unreachable!("a missing Requirement ended the command above"),
    };
    if json {
        document["format"] = "requirement-2".into();
        output::document(&document);
    } else {
        print!("{text}");
    }
    status::FINE
}

pub fn check(id: &str, json: bool) -> i32 {
    let workspace = match output::open_workspace(json) {
        Ok(workspace) => workspace,
        Err(status) => return status,
    };
    output::warn_on_other_version(&workspace);
    if workspace.model.check(id).is_none() {
        return output::could_not(&format!("no Check has the id `{id}`"));
    }
    let survey = match Survey::take(&workspace, &|_| true) {
        Ok(survey) => survey,
        Err(fault) => return output::fault(fault, json),
    };
    graph::print_faults(&survey.faults);
    if json {
        output::document(&views::check_document(&survey, id));
    } else {
        print!("{}", views::check_text(&survey, id));
    }
    status::FINE
}
