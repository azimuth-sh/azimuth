//! The forms of a `Search:` line.

use crate::expression::Expression;

#[derive(Debug)]
pub enum Search {
    Text(Scope),
    Lines(Scope),
    /// The rows of a fact that a structure profile declares.
    Fact(String),
}

/// What a text or lines search looks for, and where.
#[derive(Debug)]
pub struct Scope {
    pub expression: Expression,
    /// A path pattern from the root of the repository that is searched.
    pub glob: String,
    pub area: Option<String>,
}

const FORMS: &str = "Write `Search: text \"<expression>\" in <glob>`, `Search: lines \"<expression>\" in <glob>` or `Search: fact <name>`; a text or lines search may end with `, in <area>`";

impl Search {
    /// The search of the value of a `Search:` line, or the message of its reading error.
    pub fn read(value: &str) -> Result<Search, String> {
        let wrong = || format!("`Search: {value}` is in none of the forms of a search. {FORMS}");
        let (form, rest) = value.split_once([' ', '\t']).ok_or_else(wrong)?;
        let rest = rest.trim();
        match form {
            "fact" if !rest.is_empty() && !rest.contains(char::is_whitespace) => Ok(Search::Fact(rest.to_string())),
            "text" | "lines" => {
                let (written, rest) = quoted(rest).ok_or_else(wrong)?;
                let place = rest.trim_start().strip_prefix("in ").ok_or_else(wrong)?.trim();
                let (glob, area) = match place.rsplit_once(", in ") {
                    Some((glob, area)) => (glob.trim(), Some(area.trim())),
                    None => (place, None),
                };
                if glob.is_empty() || area.is_some_and(|area| area.is_empty() || area.contains(char::is_whitespace)) {
                    return Err(wrong());
                }
                let expression = Expression::read(written).map_err(|fault| format!("the expression of `Search: {value}` cannot be read: {fault}"))?;
                let scope = Scope { expression, glob: glob.trim_start_matches("./").to_string(), area: area.map(str::to_string) };
                Ok(if form == "text" { Search::Text(scope) } else { Search::Lines(scope) })
            }
            _ => Err(wrong()),
        }
    }

    pub fn area(&self) -> Option<&str> {
        match self {
            Search::Text(scope) | Search::Lines(scope) => scope.area.as_deref(),
            Search::Fact(_) => None,
        }
    }
}

/// The text between the quote that starts `written` and the quote that closes it, and what
/// follows. An escaped quote stays escaped, which the expression reads as the quote.
fn quoted(written: &str) -> Option<(&str, &str)> {
    let inner = written.strip_prefix('"')?;
    let mut escaped = false;
    for (at, letter) in inner.char_indices() {
        match letter {
            '"' if !escaped => return Some((&inner[..at], &inner[at + 1..])),
            '\\' => escaped = !escaped,
            _ => escaped = false,
        }
    }
    None
}
