//! The rows of `package` and of the `[[fact]]` entries of the profile.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Map, Value};

use crate::index::{Part, Position};
use crate::profile::{Fact, Selection};
use crate::source::{Argument, Call, File};
use crate::units::{Code, Units};

/// A call, a creation or a declaration as the columns describe it.
#[derive(Default)]
pub struct Site<'a> {
    callee_name: Option<String>,
    callee: Option<String>,
    call: Option<&'a Call>,
}

pub fn read(code: &Code, units: &Units, facts: &[Fact]) -> Value {
    let mut rows: BTreeMap<String, Vec<Value>> = facts
        .iter()
        .map(|fact| (fact.name.clone(), Vec::new()))
        .collect();
    let mut seen = BTreeSet::new();
    for (file, source) in &code.sources.files {
        if !code.mounts.in_area(file) {
            continue;
        }
        for fact in facts {
            for selection in &fact.select {
                for (at, site) in selected(code, file, source, selection) {
                    if !source.reads(at) {
                        continue;
                    }
                    let columns: Map<String, Value> = fact
                        .columns
                        .iter()
                        .filter_map(|(name, forms)| {
                            let value = forms
                                .iter()
                                .find_map(|form| value(code, file, source, &site, form))?;
                            Some((name.clone(), Value::String(value)))
                        })
                        .collect();
                    let mut row = json!({ "file": file, "line": at.0, "columns": columns });
                    if let Some(unit) = units.holding(file, at) {
                        row["unit"] = json!(units.all[unit].name);
                    }
                    if seen.insert((fact.name.clone(), row.to_string())) {
                        rows.entry(fact.name.clone()).or_default().push(row);
                    }
                }
            }
        }
    }
    rows.insert("package".to_string(), packages(code));
    json!(rows)
}

fn packages(code: &Code) -> Vec<Value> {
    let mut rows: Vec<(&str, &str, &str)> = code
        .packages
        .iter()
        .filter(|package| code.mounts.in_area(&package.manifest))
        .flat_map(|package| {
            package.dependencies.iter().map(|dependency| {
                (
                    package.name.as_str(),
                    dependency.as_str(),
                    package.manifest.as_str(),
                )
            })
        })
        .collect();
    rows.sort();
    rows.into_iter()
        .map(|(project, package, file)| {
            json!({ "file": file, "line": 1, "columns": { "project": project, "package": package } })
        })
        .collect()
}

/// The names under which a profile may write the type or module that a path of the index holds.
/// Code outside the repository is named by the path that the code writes or imports, which is the
/// public one, and by the path of its declaration.
pub fn names(
    code: &Code,
    source: &File,
    text: &str,
    path: &[String],
    written: &[String],
) -> Vec<String> {
    let Some(symbol) = code.index.symbol(text) else {
        return Vec::new();
    };
    let crate_name = code.crate_of(symbol);
    let declared = std::iter::once(crate_name.clone())
        .chain(path.iter().cloned())
        .collect::<Vec<_>>()
        .join("::");
    if code.package_of(symbol).is_some() {
        return vec![declared];
    }
    let mut names = Vec::new();
    let relative = written
        .first()
        .is_none_or(|first| matches!(first.as_str(), "crate" | "self" | "super" | "Self"));
    if written.len() > 1 && !relative {
        names.push(written.join("::"));
    }
    if let Some(imported) = path
        .last()
        .and_then(|name| source.imported(&crate_name, name))
    {
        names.push(imported);
    }
    if let Some(rest) = declared
        .strip_prefix("core::")
        .or_else(|| declared.strip_prefix("alloc::"))
    {
        names.push(format!("std::{rest}"));
    }
    names.push(declared);
    names
}

pub fn selected<'a>(
    code: &Code,
    file: &str,
    source: &'a File,
    selection: &Selection,
) -> Vec<(Position, Site<'a>)> {
    let mut found = Vec::new();
    match selection {
        Selection::Call {
            receiver,
            receiver_not,
            method,
        } => {
            for call in &source.calls {
                let Some((text, symbol)) = code
                    .index
                    .symbol_at(file, call.at)
                    .and_then(|text| Some((text, code.index.symbol(text)?)))
                else {
                    continue;
                };
                // A tuple struct or a variant is made, not called.
                if symbol
                    .path
                    .last()
                    .is_none_or(|(_, part)| *part == Part::Type)
                {
                    continue;
                }
                let written = &call.written[..call.written.len().saturating_sub(1)];
                let receivers = names(code, source, text, &symbol.receiver(), written);
                let name = symbol.name().to_string();
                let picked = (receiver.is_empty()
                    || receivers.iter().any(|one| receiver.contains(one)))
                    && !receivers.iter().any(|one| receiver_not.contains(one))
                    && (method.is_empty() || method.contains(&name));
                if picked {
                    found.push((
                        call.at,
                        Site {
                            callee: receivers.first().map(|one| format!("{one}::{name}")),
                            callee_name: Some(name),
                            call: Some(call),
                        },
                    ));
                }
            }
        }
        Selection::Creation { types } => {
            for creation in &source.creations {
                let Some((text, symbol)) = code
                    .index
                    .symbol_at(file, creation.type_at)
                    .and_then(|text| Some((text, code.index.symbol(text)?)))
                else {
                    continue;
                };
                let path: Vec<String> = symbol.path.iter().map(|(name, _)| name.clone()).collect();
                let made = names(code, source, text, &path, &[]);
                if made.iter().any(|one| types.contains(one)) {
                    found.push((
                        creation.at,
                        Site {
                            callee: made.first().map(|one| format!("new {one}")),
                            ..Site::default()
                        },
                    ));
                }
            }
        }
        Selection::Declaration { implements } => {
            for declared in &source.types {
                let symbol = code.index.symbol_at(file, declared.name_at);
                let holds = code.sources.files.iter().any(|(other, found)| {
                    found.impls.iter().any(|block| {
                        block.self_at.and_then(|at| code.index.symbol_at(other, at)) == symbol
                            && block
                                .implemented
                                .as_ref()
                                .and_then(|named| code.path_at(other, named.at))
                                .is_some_and(|path| implements.contains(&path))
                    })
                });
                if symbol.is_some() && holds {
                    found.push((declared.name_at, Site::default()));
                }
            }
        }
    }
    found
}

/// The resource name that the first value form to give one reads. A template is no name, because
/// the code builds the text at run time.
pub fn resource_name(
    code: &Code,
    file: &str,
    source: &File,
    site: &Site,
    forms: &[String],
) -> Option<String> {
    forms.iter().find_map(|form| {
        let built = form
            .strip_prefix("argument_text:")
            .and_then(|at| site.call?.arguments.get(at.parse::<usize>().ok()?))
            .is_some_and(|argument| matches!(argument, Argument::Interpolated(_)));
        (!built)
            .then(|| value(code, file, source, site, form))
            .flatten()
    })
}

fn value(code: &Code, file: &str, source: &File, site: &Site, form: &str) -> Option<String> {
    let (form, at) = form.split_once(':').unwrap_or((form, ""));
    let argument = || {
        site.call
            .and_then(|call| call.arguments.get(at.parse::<usize>().ok()?))
    };
    match form {
        "callee_name" => site.callee_name.clone(),
        "callee" => site.callee.clone(),
        "argument_form" => {
            site.call?;
            let written = match argument() {
                Some(Argument::Literal(_)) => "literal",
                Some(Argument::Interpolated(_)) => "interpolated",
                Some(Argument::Path(name)) if is_constant(code, file, *name) => "constant",
                _ => "none",
            };
            Some(written.to_string())
        }
        "argument_text" => match argument()? {
            Argument::Literal(text) | Argument::Interpolated(text) => Some(text.clone()),
            Argument::Path(name) => {
                let symbol = code.index.symbol_at(file, *name)?;
                match code.index.definitions.get(symbol) {
                    Some(defined) => defined.iter().find_map(|(file, at)| {
                        code.sources.files.get(file)?.constants.get(at).cloned()
                    }),
                    None => source.constants.get(name).cloned(),
                }
            }
            Argument::Other => None,
        },
        "type_argument" => {
            let given = &site.call?.type_arguments;
            let position = match at {
                "first" => 0,
                "last" => given.len().checked_sub(1)?,
                number => number.parse().ok()?,
            };
            code.path_at(file, *given.get(position)?)
        }
        _ => None,
    }
}

/// Whether the name is a global term, which is how the index writes a constant or a static.
fn is_constant(code: &Code, file: &str, at: Position) -> bool {
    code.index.symbol_at(file, at).is_some_and(|symbol| {
        code.index.symbol(symbol).is_some() && symbol.ends_with('.') && !symbol.ends_with(").")
    })
}
