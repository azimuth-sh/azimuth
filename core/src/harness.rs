//! The links of the harness log: what a host served during each test, as an adapter's report
//! gives them and a result keeps them.

use serde_json::{json, Value};

use crate::markers::Marker;
use crate::model::Check;
use crate::project::Suite;
use crate::state::age_key;
use crate::store::Records;
use crate::verdicts::Logged;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ServedLink {
    pub kind: String,
    /// In the form of a `Link:` line, with the component in front.
    pub address: String,
}

#[derive(Clone, Debug)]
pub struct TestLinks {
    pub test: String,
    /// Each link once, in the order of the report.
    pub links: Vec<ServedLink>,
}

impl TestLinks {
    pub fn to_json(&self) -> Value {
        let links: Vec<Value> = self.links.iter().map(|link| json!({ "kind": link.kind, "address": link.address })).collect();
        json!({ "test": self.test, "links": links })
    }

    /// The entries of a `links` list, or `None` when it is not one.
    pub fn list_from_json(list: &Value) -> Option<Vec<TestLinks>> {
        list.as_array()?
            .iter()
            .map(|entry| {
                let mut links = Vec::new();
                for link in entry["links"].as_array()? {
                    let link = ServedLink {
                        kind: link["kind"].as_str()?.to_string(),
                        address: link["address"].as_str()?.to_string(),
                    };
                    if !links.contains(&link) {
                        links.push(link);
                    }
                }
                Some(TestLinks { test: entry["test"].as_str()?.to_string(), links })
            })
            .collect()
    }
}

/// What the latest result of each Check of one suite holds of the harness log.
pub struct SuiteLog<'m> {
    /// The Checks whose latest result holds links, with their markers in the suite.
    pub checks: Vec<Logged<'m>>,
    /// Whether the suite has results, so that a log could have arrived.
    pub has_results: bool,
}

impl<'m> SuiteLog<'m> {
    pub fn of(suite: &Suite, checks: &[Check], markers: &'m [Marker], records: &Records) -> SuiteLog<'m> {
        let mut log = SuiteLog { checks: Vec::new(), has_results: false };
        for check in checks.iter().filter(|check| check.suite.as_ref().is_some_and(|declared| declared.name == suite.name)) {
            let Some(latest) = records.of_check(&check.id).max_by_key(|result| age_key(result)) else {
                continue;
            };
            log.has_results = true;
            if let Some(links) = &latest.links {
                let markers = markers.iter().filter(|marker| marker.check == check.id && marker.suite == suite.name).collect();
                log.checks.push(Logged { markers, log: links.clone() });
            }
        }
        log
    }

    pub fn is_missing(&self) -> bool {
        self.has_results && self.checks.is_empty()
    }
}
