//! Path patterns of a kind's `match`, with `*`, `**`, `?` and captured `{Name}` parts.

use std::collections::BTreeMap;

pub type Captures = BTreeMap<String, String>;

pub fn matches(pattern: &str, path: &str) -> Option<Captures> {
    let mut captures = Captures::new();
    step(pattern, path, &mut captures).then_some(captures)
}

fn step(pattern: &str, path: &str, captures: &mut Captures) -> bool {
    if pattern.is_empty() {
        return path.is_empty();
    }
    if let Some((name, rest)) = pattern
        .strip_prefix('{')
        .and_then(|inner| inner.split_once('}'))
    {
        // A part that stands twice is one text in both places.
        if let Some(known) = captures.get(name).cloned() {
            return path
                .strip_prefix(known.as_str())
                .is_some_and(|after| step(rest, after, captures));
        }
        for end in ends(path)
            .skip(1)
            .take_while(|end| !path[..*end].contains('/'))
        {
            captures.insert(name.to_string(), path[..end].to_string());
            if step(rest, &path[end..], captures) {
                return true;
            }
        }
        captures.remove(name);
        return false;
    }
    if let Some(rest) = pattern.strip_prefix("**/") {
        return step(rest, path, captures)
            || path
                .match_indices('/')
                .any(|(at, _)| step(rest, &path[at + 1..], captures));
    }
    if let Some(rest) = pattern.strip_prefix("**") {
        return ends(path).any(|end| step(rest, &path[end..], captures));
    }
    if let Some(rest) = pattern.strip_prefix('*') {
        return ends(path)
            .take_while(|end| !path[..*end].contains('/'))
            .any(|end| step(rest, &path[end..], captures));
    }
    let mut wanted = pattern.chars();
    let first = wanted.next();
    let mut given = path.chars();
    match (first, given.next()) {
        (Some('?'), Some(found)) if found != '/' => step(wanted.as_str(), given.as_str(), captures),
        (Some(expected), Some(found)) if expected == found && expected != '?' => {
            step(wanted.as_str(), given.as_str(), captures)
        }
        _ => false,
    }
}

fn ends(path: &str) -> impl Iterator<Item = usize> + '_ {
    path.char_indices()
        .map(|(at, _)| at)
        .chain(std::iter::once(path.len()))
}
