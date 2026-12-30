//! Where a need meets an offer. It compares what the graph builders report as text, so it knows no
//! language of the code and no link kind.

use serde_json::Value;

use crate::graph::Graph;

/// A need and an offer that it meets. `from` and `to` are the positions of their graphs.
pub struct Link<'g> {
    pub from: usize,
    pub need: &'g Value,
    pub to: usize,
    pub offer: &'g Value,
}

/// The links between all the graphs, because a need of one area meets an offer of another. A need
/// that meets several offers gives a link to each.
pub fn between<'g>(graphs: &[&'g Graph]) -> Vec<Link<'g>> {
    let offers: Vec<(usize, &Value)> = graphs
        .iter()
        .enumerate()
        .flat_map(|(to, graph)| graph.entries("offers").iter().map(move |offer| (to, offer)))
        .collect();
    let mut links = Vec::new();
    for (from, graph) in graphs.iter().enumerate() {
        for need in graph.entries("needs") {
            links.extend(offers.iter().filter(|(_, offer)| meets(need, offer)).map(
                |&(to, offer)| Link {
                    from,
                    need,
                    to,
                    offer,
                },
            ));
        }
    }
    links
}

/// Both addresses have the component in front, so equal addresses name one component.
pub fn meets(need: &Value, offer: &Value) -> bool {
    let (Some(kind), Some(needed), Some(offered)) = (
        need["kind"].as_str(),
        need["address"].as_str(),
        offer["address"].as_str(),
    ) else {
        return false;
    };
    offer["kind"] == kind
        && needed.split('/').count() == offered.split('/').count()
        && needed
            .split('/')
            .zip(offered.split('/'))
            .all(|(needed, offered)| {
                needed == offered
                    || (is_parameter(offered) && !needed.is_empty())
                    || fills(offered, needed)
            })
}

/// Whether the offer's text is one that the holes of the need can give, as `export-june.csv` for
/// `export-{}.csv`. The name of a hole counts for nothing.
fn fills(offered: &str, needed: &str) -> bool {
    let Some((before, rest)) = needed.split_once('{') else {
        return false;
    };
    let Some((_, after)) = rest.split_once('}') else {
        return false;
    };
    let Some(mut left) = offered.strip_prefix(before) else {
        return false;
    };
    let mut after = after;
    // Each fixed part between two holes is taken where it first stands.
    while let Some((part, rest)) = after.split_once('{') {
        let Some((_, rest)) = rest.split_once('}') else {
            return false;
        };
        let mut characters = left.chars();
        if characters.next().is_none() {
            return false;
        }
        let Some((_, found)) = characters.as_str().split_once(part) else {
            return false;
        };
        left = found;
        after = rest;
    }
    left.len() > after.len() && left.ends_with(after)
}

/// A segment such as `{id}`.
fn is_parameter(segment: &str) -> bool {
    segment.starts_with('{') && segment.ends_with('}')
}
