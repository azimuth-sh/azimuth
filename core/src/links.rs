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
fn meets(need: &Value, offer: &Value) -> bool {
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
                needed == offered || (is_parameter(offered) && !needed.is_empty())
            })
}

/// A segment such as `{id}`.
fn is_parameter(segment: &str) -> bool {
    segment.starts_with('{') && segment.ends_with('}')
}
