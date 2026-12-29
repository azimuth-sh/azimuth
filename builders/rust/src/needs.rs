//! The needs: the calls that a `[[need]]` entry picks out, with the method and path they state.

use std::collections::{BTreeSet, HashMap, HashSet};

use serde_json::{json, Value};

use crate::address::{self, Address, Read, Template};
use crate::calls::{function_key, Calls, Site};
use crate::facts::names;
use crate::index::{Part, Position};
use crate::profile::Need;
use crate::units::{Code, Units};

const METHODS: [&str; 7] = ["get", "post", "put", "patch", "delete", "head", "options"];

/// A need or an unread call, at the place of the call that states its path.
pub struct Found {
    pub file: String,
    pub at: Position,
    pub json: Value,
}

#[derive(Default)]
pub struct Needs {
    pub needs: Vec<Found>,
    pub unread: Vec<Found>,
}

/// The call that sends a request, apart from where its path is stated.
struct Sent<'a> {
    site: &'a Site,
    /// The entries whose receiver, function, methods and side the call meets, in declared order.
    entries: Vec<&'a Need>,
    name: String,
}

struct Reading<'a> {
    code: &'a Code<'a>,
    units: &'a Units,
    /// The calls of the area by the function they call.
    callers: HashMap<String, Vec<&'a Site>>,
    found: Needs,
}

pub fn read(code: &Code, units: &Units, calls: &Calls, entries: &[Need]) -> Needs {
    let sites: Vec<&Site> = calls
        .sites
        .iter()
        .filter(|site| {
            code.mounts.in_area(&site.file)
                && code
                    .sources
                    .files
                    .get(&site.file)
                    .is_some_and(|source| source.reads(site.at))
        })
        .collect();
    let mut callers: HashMap<String, Vec<&Site>> = HashMap::new();
    for site in &sites {
        if let Some(called) = function_key(code, &site.file, site.at) {
            callers.entry(called).or_default().push(site);
        }
    }
    let mut reading = Reading {
        code,
        units,
        callers,
        found: Needs::default(),
    };
    for site in &sites {
        let Some(mut sent) = reading.sent(site, entries) else {
            continue;
        };
        // Entries may name other positions, and one that picks by address matches only what its
        // own position states. Where no position gives a match, an entry that picks by call still
        // picks this one out, and reports it as unread.
        let at = sent
            .entries
            .iter()
            .find(|entry| picks(entry, site))
            .or_else(|| sent.entries.iter().find(|entry| by_call(entry)))
            .unwrap_or(&sent.entries[0])
            .route_argument;
        sent.entries.retain(|entry| entry.route_argument == at);
        let template = site
            .arguments
            .get(at)
            .and_then(|argument| argument.template.as_ref());
        reading.stated(&sent, site, template, site.in_loop, &mut HashSet::new());
    }
    let mut found = reading.found;
    // A helper's caller may be picked out by itself too, and then the helper has read it.
    let read: HashSet<(String, Position)> = found
        .needs
        .iter()
        .map(|need| (need.file.clone(), need.at))
        .collect();
    found
        .unread
        .retain(|unread| !read.contains(&(unread.file.clone(), unread.at)));
    // Two calls of one helper state one need at their caller.
    let mut seen = HashSet::new();
    found
        .needs
        .retain(|need| seen.insert(need.json.to_string()));
    found
}

impl<'a> Reading<'a> {
    fn sent(&self, site: &'a Site, entries: &'a [Need]) -> Option<Sent<'a>> {
        let text = self.code.index.symbol_at(&site.file, site.at)?;
        let symbol = self.code.index.symbol(text)?;
        if symbol
            .path
            .last()
            .is_none_or(|(_, part)| *part == Part::Type)
        {
            return None;
        }
        let source = self.code.sources.files.get(&site.file)?;
        let receivers = names(self.code, source, text, &symbol.receiver(), &site.qualifier);
        let name = symbol.name().to_string();
        let side = self
            .units
            .holding(&site.file, site.at)
            .and_then(|unit| self.code.kinds[self.units.all[unit].kind].side.as_deref());
        let entries: Vec<&Need> = entries
            .iter()
            .filter(|entry| {
                entry
                    .receiver
                    .as_ref()
                    .is_none_or(|wanted| receivers.contains(wanted))
                    && entry.function.as_ref().is_none_or(|wanted| *wanted == name)
                    && (entry.methods.is_empty() || entry.methods.contains(&name))
                    && entry
                        .from_side
                        .as_deref()
                        .is_none_or(|wanted| side == Some(wanted))
            })
            .collect();
        (!entries.is_empty()).then_some(Sent {
            site,
            entries,
            name,
        })
    }

    /// Reads the path that `stating` passes, which is the call itself or a caller of the helper
    /// that holds it.
    fn stated(
        &mut self,
        sent: &Sent<'a>,
        stating: &'a Site,
        template: Option<&Template>,
        in_loop: bool,
        visited: &mut HashSet<(String, Position)>,
    ) {
        let read = template.map_or(Read::Unread, address::read);
        match read {
            Read::Passed(parameter, template) => {
                let callers = stating
                    .function
                    .as_ref()
                    .and_then(|function| self.callers.get(function))
                    .cloned()
                    .unwrap_or_default();
                if callers.is_empty() {
                    self.unread(sent, stating, None, "no caller states the path");
                }
                for caller in callers {
                    if !visited.insert((caller.file.clone(), caller.at)) {
                        continue;
                    }
                    let given = caller
                        .arguments
                        .get(parameter)
                        .and_then(|argument| argument.template.as_ref())
                        .map(|given| address::passed(&template, parameter, given));
                    let in_loop = in_loop || caller.in_loop;
                    self.stated(sent, caller, given.as_ref(), in_loop, visited);
                    visited.remove(&(caller.file.clone(), caller.at));
                }
            }
            Read::Path(stated) => {
                let Some(entry) = sent.entries.iter().find(|entry| by_address(entry, &stated))
                else {
                    return;
                };
                if in_loop {
                    self.unread(sent, stating, Some(entry), "the call stands in a loop");
                    return;
                }
                let verb = match self.verb(sent, entry) {
                    Ok(verb) => verb,
                    Err(reason) => return self.unread(sent, stating, Some(entry), reason),
                };
                let path = match address::path(&stated.path, entry.address.as_deref()) {
                    Ok(path) => path,
                    Err(reason) => return self.unread(sent, stating, Some(entry), reason),
                };
                let Some(component) = &entry.component else {
                    let reason = "neither the entry nor the wiring gives the component";
                    return self.unread(sent, stating, Some(entry), reason);
                };
                let Some(unit) = self.unit(stating) else {
                    return;
                };
                self.found.needs.push(Found {
                    file: stating.file.clone(),
                    at: stating.at,
                    json: json!({
                        "unit": unit,
                        "kind": entry.kind,
                        "address": format!("{component}: {verb} {path}"),
                        "file": stating.file,
                        "line": stating.at.0,
                        "finder": entry.name,
                    }),
                });
            }
            Read::Unread => {
                // An entry that picks calls out by their address cannot pick out one that is not
                // read.
                let Some(entry) = sent.entries.iter().find(|entry| by_call(entry)) else {
                    return;
                };
                self.unread(sent, stating, Some(entry), "the path cannot be read");
            }
        }
    }

    fn verb(&self, sent: &Sent, entry: &Need) -> Result<String, &'static str> {
        let known = |word: &String| {
            let word = word.to_lowercase();
            METHODS
                .contains(&word.as_str())
                .then(|| word.to_uppercase())
        };
        let written = if let Some(at) = entry.verb_argument {
            let given = sent.site.arguments.get(at);
            return given
                .and_then(|argument| argument.word.as_ref())
                .and_then(known)
                .ok_or("the method argument cannot be read");
        } else if let Some(call) = &entry.verb_call {
            sent.site.chain.iter().find(|(name, _)| name == call)
        } else {
            None
        };
        if let Some((_, argument)) = written {
            return argument
                .word
                .as_ref()
                .and_then(known)
                .ok_or("the method of the chain cannot be read");
        }
        if entry.verb_call.is_none() {
            if let Some(named) = first_word(&sent.name).and_then(|word| known(&word)) {
                return Ok(named);
            }
        }
        entry
            .verb
            .as_ref()
            .map(|verb| verb.to_uppercase())
            .ok_or("the call names no method")
    }

    fn unit(&self, site: &Site) -> Option<&'a str> {
        let unit = self.units.holding(&site.file, site.at)?;
        Some(&self.units.all[unit].name)
    }

    fn unread(&mut self, sent: &Sent, stating: &Site, entry: Option<&Need>, reason: &str) {
        let entry = entry.unwrap_or(sent.entries[0]);
        let Some(unit) = self.unit(stating) else {
            return;
        };
        let json = json!({
            "unit": unit,
            "finder": entry.name,
            "file": stating.file,
            "line": stating.at.0,
            "reason": reason,
        });
        self.found.unread.push(Found {
            file: stating.file.clone(),
            at: stating.at,
            json,
        });
    }
}

fn by_call(entry: &Need) -> bool {
    entry.base.is_none() && entry.host.is_none()
}

fn by_address(entry: &Need, stated: &Address) -> bool {
    entry
        .base
        .as_ref()
        .is_none_or(|wanted| stated.base.as_ref() == Some(wanted))
        && entry
            .host
            .as_ref()
            .is_none_or(|wanted| stated.host.as_ref() == Some(wanted))
}

/// Whether the entry can pick the call out by what stands at the entry's own route position. A
/// path that the callers state is not yet known to miss the entry's address.
fn picks(entry: &Need, site: &Site) -> bool {
    let Some(argument) = site.arguments.get(entry.route_argument) else {
        return false;
    };
    by_call(entry)
        || match argument.template.as_ref().map(address::read) {
            Some(Read::Path(stated)) => by_address(entry, &stated),
            Some(Read::Passed(..)) => true,
            _ => false,
        }
}

/// The word that a name starts with, in snake or camel case.
fn first_word(name: &str) -> Option<String> {
    let rest = name.split('_').next()?;
    let end = rest
        .char_indices()
        .skip(1)
        .find(|(_, character)| character.is_uppercase())
        .map_or(rest.len(), |(at, _)| at);
    Some(rest[..end].to_string())
}

/// The addresses and the unread places of the calls that stand in the given ranges.
pub fn within(needs: &Needs, holds: impl Fn(&str, Position) -> bool) -> (Value, Value) {
    let addresses: BTreeSet<&str> = needs
        .needs
        .iter()
        .filter(|need| holds(&need.file, need.at))
        .filter_map(|need| need.json["address"].as_str())
        .collect();
    let unread: BTreeSet<(&str, usize)> = needs
        .unread
        .iter()
        .filter(|call| holds(&call.file, call.at))
        .map(|call| (call.file.as_str(), call.at.0))
        .collect();
    let unread: Vec<Value> = unread
        .into_iter()
        .map(|(file, line)| json!({ "file": file, "line": line }))
        .collect();
    (json!(addresses), json!(unread))
}
