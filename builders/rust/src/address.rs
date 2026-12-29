//! The text of an address as the code states it: fixed text and the parts that are filled at run
//! time.

#[derive(Clone)]
pub enum Piece {
    Text(String),
    Var(Var),
}

#[derive(Clone, Default)]
pub struct Var {
    /// The variable that alone fills the part, which the address shows.
    pub name: Option<String>,
    /// The name under which a `base` of a `[[need]]` entry picks the part out.
    pub base: Option<String>,
    /// The position of the parameter of the enclosing function that fills the part.
    pub parameter: Option<usize>,
    /// What the local that fills the part was bound to.
    pub bound: Option<Template>,
}

pub type Template = Vec<Piece>;

pub struct Address {
    pub base: Option<String>,
    pub host: Option<String>,
    pub path: Template,
}

pub enum Read {
    Path(Address),
    /// The path starts with a parameter of the function that holds the call, so its callers state
    /// it.
    Passed(usize, Template),
    Unread,
}

fn joined(pieces: Template) -> Template {
    let mut found: Template = Vec::new();
    for piece in pieces {
        match (found.last_mut(), piece) {
            (Some(Piece::Text(before)), Piece::Text(text)) => before.push_str(&text),
            (_, Piece::Text(text)) if text.is_empty() => {}
            (_, piece) => found.push(piece),
        }
    }
    found
}

/// Whether a local's value starts a path or an address of its own, rather than being a base.
fn leads(bound: &Template) -> bool {
    match bound.first() {
        Some(Piece::Var(_)) => bound.len() > 1,
        Some(Piece::Text(text)) => text.starts_with('/'),
        None => false,
    }
}

pub fn read(template: &Template) -> Read {
    let mut pieces = joined(template.clone());
    let mut base = None;
    let mut host = None;
    // Each round replaces a leading local with its value, which cannot refer to itself.
    while let Some(Piece::Var(var)) = pieces.first() {
        let var = var.clone();
        let alone = pieces.len() == 1;
        match var.bound {
            Some(bound) if alone || leads(&bound) => {
                pieces.splice(..1, bound);
                pieces = joined(pieces);
            }
            _ if alone => {
                return match var.parameter {
                    Some(parameter) => Read::Passed(parameter, template.clone()),
                    None => Read::Unread,
                };
            }
            _ => {
                base = var.base;
                pieces.remove(0);
                break;
            }
        }
    }
    if let Some(Piece::Text(text)) = pieces.first().cloned() {
        if let Some((scheme, rest)) = text.split_once("://") {
            if !scheme.contains('/') {
                if rest.is_empty() {
                    if let Some(Piece::Var(var)) = pieces.get(1) {
                        base = var.base.clone();
                        pieces.drain(..2);
                    }
                } else {
                    let end = rest.find('/').unwrap_or(rest.len());
                    host = Some(rest[..end].to_string());
                    pieces[0] = Piece::Text(match &rest[end..] {
                        "" => "/".to_string(),
                        path => path.to_string(),
                    });
                }
            }
        }
    }
    // A variable right after the base is the path itself.
    while let Some(Piece::Var(var)) = pieces.first() {
        if base.is_none() {
            break;
        }
        match (var.parameter, var.bound.clone()) {
            (Some(parameter), _) => return Read::Passed(parameter, template.clone()),
            (None, Some(bound)) => {
                pieces.splice(..1, bound);
                pieces = joined(pieces);
            }
            (None, None) => return Read::Unread,
        }
    }
    Read::Path(Address {
        base,
        host,
        path: pieces,
    })
}

/// The template with the text that a caller passes in place of the parameter.
pub fn passed(template: &Template, parameter: usize, given: &Template) -> Template {
    template
        .iter()
        .flat_map(|piece| match piece {
            Piece::Var(var) if var.parameter == Some(parameter) => given.clone(),
            Piece::Var(var) => vec![Piece::Var(Var {
                bound: var
                    .bound
                    .as_ref()
                    .map(|bound| passed(bound, parameter, given)),
                ..var.clone()
            })],
            text => vec![text.clone()],
        })
        .collect()
}

/// The path as an address writes it, in the form that `form` of a `[[need]]` entry states.
pub fn path(template: &Template, form: Option<&str>) -> Result<String, &'static str> {
    let mut written = String::new();
    let mut holes = false;
    for piece in template {
        match piece {
            Piece::Text(text) => written.push_str(text),
            Piece::Var(var) => {
                holes = true;
                written.push('{');
                written.push_str(var.name.as_deref().unwrap_or_default());
                written.push('}');
            }
        }
    }
    match form {
        Some("glob") => {
            let trimmed = written.strip_prefix("**").unwrap_or(&written);
            written = without_query(trimmed).to_string();
            if written.contains(['*', '[']) || written.replace("{}", "").contains("{,") {
                return Err("the glob names no plain path");
            }
        }
        Some("regex") => {
            let plain =
                |character: char| character.is_ascii_alphanumeric() || "/-_.~%".contains(character);
            if holes || !written.starts_with('/') || !written.chars().all(plain) {
                return Err("the pattern is no plain path");
            }
        }
        _ => written = without_query(&written).to_string(),
    }
    let fixed = template.iter().any(|piece| matches!(piece, Piece::Text(_)));
    if !fixed || written.contains(char::is_whitespace) {
        return Err("the argument is no path");
    }
    if !written.starts_with('/') {
        written.insert(0, '/');
    }
    Ok(written)
}

fn without_query(path: &str) -> &str {
    path.split(['?', '#']).next().unwrap_or(path)
}
