//! The offers of the routes that axum's `Router` is given, and the references that register them.

use std::collections::{BTreeSet, HashSet};

use serde_json::{json, Value};

use crate::calls::{Calls, Handler, Include, Owner};
use crate::graph::Graph;
use crate::index::Position;

#[derive(Default)]
pub struct Routes {
    pub offers: Vec<Value>,
    pub unread: Vec<(String, Position, String)>,
    /// The names that add a handler or a router to a router.
    pub registering: HashSet<(String, Position)>,
}

pub fn read(graph: &Graph, calls: &Calls) -> Routes {
    let mut found = Routes::default();
    let mut offers = BTreeSet::new();
    for include in &calls.includes {
        for at in &include.named {
            found.registering.insert((include.file.clone(), *at));
        }
        if include.prefix.is_none() && graph.in_area(&include.file) {
            found.unread.push((
                include.file.clone(),
                include.at,
                "the prefix of the router cannot be read".to_string(),
            ));
        }
    }
    for route in &calls.routes {
        if !graph.in_area(&route.file) {
            continue;
        }
        for handled in &route.handlers {
            if let Some((_, Handler::Named(names))) = handled {
                for at in names {
                    found.registering.insert((route.file.clone(), *at));
                }
            }
        }
        let Some(path) = &route.path else {
            found.unread.push((
                route.file.clone(),
                route.at,
                "the path of the route cannot be read".to_string(),
            ));
            continue;
        };
        if route.handlers.iter().any(Option::is_none) {
            found.unread.push((
                route.file.clone(),
                route.at,
                "the methods and handlers of the route cannot be read".to_string(),
            ));
        }
        for (verbs, handler) in route.handlers.iter().flatten() {
            let unit = match handler {
                Handler::Closure => graph.holding(&route.file, route.at),
                Handler::Named(names) => names
                    .last()
                    .and_then(|at| graph.declaring(&route.file, *at)),
            };
            let Some(unit) = unit else {
                continue;
            };
            for prefix in prefixes(&calls.includes, &route.owner, &mut HashSet::new()) {
                let Some(address) = address(&prefix, path) else {
                    continue;
                };
                for verb in verbs {
                    offers.insert((
                        unit.to_string(),
                        format!("{verb} {address}"),
                        route.file.clone(),
                        route.at.0,
                    ));
                }
            }
        }
    }
    found.offers = offers
        .into_iter()
        .map(|(unit, address, file, line)| {
            json!({ "unit": unit, "kind": "route", "address": address, "file": file, "line": line })
        })
        .collect();
    found
}

/// The prefixes under which the routes of a router are served.
fn prefixes(includes: &[Include], owner: &Owner, visited: &mut HashSet<Owner>) -> BTreeSet<String> {
    if !visited.insert(owner.clone()) {
        return BTreeSet::new();
    }
    let into: Vec<&Include> = includes
        .iter()
        .filter(|include| include.target == *owner)
        .collect();
    let found = if into.is_empty() {
        match owner {
            Owner::Local {
                function: Some(function),
                ..
            } => prefixes(includes, &Owner::Function(function.clone()), visited),
            _ => BTreeSet::from([String::new()]),
        }
    } else {
        into.iter()
            .filter_map(|include| Some((include, include.prefix.as_ref()?)))
            .flat_map(|(include, prefix)| {
                prefixes(includes, &include.holder, visited)
                    .into_iter()
                    .map(|outer| join(&outer, prefix))
                    .collect::<Vec<_>>()
            })
            .collect()
    };
    visited.remove(owner);
    found
}

fn join(prefix: &str, path: &str) -> String {
    let parts: Vec<&str> = [prefix, path]
        .into_iter()
        .map(|part| part.trim_matches('/'))
        .filter(|part| !part.is_empty())
        .collect();
    format!("/{}", parts.join("/"))
}

/// None for a path with a catch-all parameter.
fn address(prefix: &str, path: &str) -> Option<String> {
    let segments: Option<Vec<String>> = join(prefix, path)
        .split('/')
        .map(|segment| {
            if segment.starts_with('*') || segment.starts_with("{*") {
                None
            } else if let Some(name) = segment.strip_prefix(':') {
                // The form of a parameter before axum 0.8.
                Some(format!("{{{name}}}"))
            } else {
                Some(segment.to_string())
            }
        })
        .collect();
    Some(segments?.join("/"))
}
