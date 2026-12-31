//! The regular expressions of `Search:` lines. The core carries no crate for them, and it runs
//! them as a set of states, so no expression an author writes can make a search run away.

use std::iter::Peekable;
use std::str::Chars;

/// The bound on the states of one expression, which counted repetitions would otherwise multiply.
const MOST_STEPS: usize = 10_000;
const MOST_NESTED: usize = 100;

#[derive(Clone, Debug)]
pub struct Expression {
    steps: Vec<Step>,
}

#[derive(Clone, Debug)]
enum Step {
    Take(Takes),
    At(Anchor),
    /// Goes on at the next step and at this one.
    Fork(usize),
    Jump(usize),
    Found,
}

#[derive(Clone, Debug)]
enum Takes {
    Any,
    One(char),
    Class { items: Vec<Item>, negated: bool },
}

#[derive(Clone, Debug)]
enum Item {
    Range(char, char),
    Named { name: Name, negated: bool },
}

#[derive(Clone, Copy, Debug)]
enum Name {
    Digit,
    Word,
    Space,
}

#[derive(Clone, Copy, Debug)]
enum Anchor {
    Start,
    End,
    Boundary,
    NoBoundary,
}

enum Node {
    Take(Takes),
    At(Anchor),
    Sequence(Vec<Node>),
    Either(Vec<Node>),
    Repeat(Box<Node>, u32, Option<u32>),
}

fn is_word(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

impl Takes {
    fn takes(&self, letter: char) -> bool {
        match self {
            Takes::Any => true,
            Takes::One(wanted) => letter == *wanted,
            Takes::Class { items, negated } => {
                items.iter().any(|item| match item {
                    Item::Range(first, last) => (*first..=*last).contains(&letter),
                    Item::Named { name, negated } => {
                        let named = match name {
                            Name::Digit => letter.is_ascii_digit(),
                            Name::Word => is_word(letter),
                            Name::Space => letter.is_whitespace(),
                        };
                        named != *negated
                    }
                }) != *negated
            }
        }
    }
}

impl Expression {
    pub fn read(written: &str) -> Result<Expression, String> {
        let mut parser = Parser { rest: written.chars().peekable(), depth: 0 };
        let node = parser.either()?;
        if parser.rest.peek().is_some() {
            return Err("a `)` closes no group".to_string());
        }
        let mut steps = Vec::new();
        compile(&node, &mut steps)?;
        steps.push(Step::Found);
        Ok(Expression { steps })
    }

    /// Whether the expression matches anywhere in the line.
    pub fn matches(&self, line: &str) -> bool {
        let letters: Vec<char> = line.chars().collect();
        let mut current = Vec::new();
        for at in 0..=letters.len() {
            let mut seen = vec![false; self.steps.len()];
            let mut waiting = Vec::new();
            for step in current.drain(..).chain([0]) {
                if self.follow(step, &letters, at, &mut seen, &mut waiting) {
                    return true;
                }
            }
            let Some(&letter) = letters.get(at) else {
                break;
            };
            current = waiting.into_iter().filter(|&step| matches!(&self.steps[step], Step::Take(takes) if takes.takes(letter))).map(|step| step + 1).collect();
        }
        false
    }

    /// Follows every step that takes no character, and says whether one of them ends the match.
    fn follow(&self, from: usize, letters: &[char], at: usize, seen: &mut [bool], waiting: &mut Vec<usize>) -> bool {
        let mut open = vec![from];
        while let Some(step) = open.pop() {
            if std::mem::replace(&mut seen[step], true) {
                continue;
            }
            match &self.steps[step] {
                Step::Found => return true,
                Step::Take(_) => waiting.push(step),
                Step::Jump(to) => open.push(*to),
                Step::Fork(other) => open.extend([step + 1, *other]),
                Step::At(anchor) => {
                    let before = at > 0 && is_word(letters[at - 1]);
                    let after = letters.get(at).copied().is_some_and(is_word);
                    let holds = match anchor {
                        Anchor::Start => at == 0,
                        Anchor::End => at == letters.len(),
                        Anchor::Boundary => before != after,
                        Anchor::NoBoundary => before == after,
                    };
                    if holds {
                        open.push(step + 1);
                    }
                }
            }
        }
        false
    }
}

fn compile(node: &Node, steps: &mut Vec<Step>) -> Result<(), String> {
    if steps.len() > MOST_STEPS {
        return Err("the expression repeats too much to be searched".to_string());
    }
    match node {
        Node::Take(takes) => steps.push(Step::Take(takes.clone())),
        Node::At(anchor) => steps.push(Step::At(*anchor)),
        Node::Sequence(nodes) => {
            for node in nodes {
                compile(node, steps)?;
            }
        }
        Node::Either(nodes) => {
            let mut ends = Vec::new();
            for (index, node) in nodes.iter().enumerate() {
                let fork = steps.len();
                let last = index + 1 == nodes.len();
                if !last {
                    steps.push(Step::Fork(0));
                }
                compile(node, steps)?;
                if !last {
                    ends.push(steps.len());
                    steps.push(Step::Jump(0));
                    steps[fork] = Step::Fork(steps.len());
                }
            }
            for end in ends {
                steps[end] = Step::Jump(steps.len());
            }
        }
        Node::Repeat(node, least, most) => {
            for _ in 0..*least {
                compile(node, steps)?;
            }
            match most {
                None => {
                    let fork = steps.len();
                    steps.push(Step::Fork(0));
                    compile(node, steps)?;
                    steps.push(Step::Jump(fork));
                    steps[fork] = Step::Fork(steps.len());
                }
                Some(most) => {
                    let mut forks = Vec::new();
                    for _ in *least..*most {
                        forks.push(steps.len());
                        steps.push(Step::Fork(0));
                        compile(node, steps)?;
                    }
                    for fork in forks {
                        steps[fork] = Step::Fork(steps.len());
                    }
                }
            }
        }
    }
    Ok(())
}

struct Parser<'e> {
    rest: Peekable<Chars<'e>>,
    depth: usize,
}

impl Parser<'_> {
    fn either(&mut self) -> Result<Node, String> {
        let mut branches = vec![self.sequence()?];
        while self.rest.next_if_eq(&'|').is_some() {
            branches.push(self.sequence()?);
        }
        Ok(Node::Either(branches))
    }

    fn sequence(&mut self) -> Result<Node, String> {
        let mut nodes = Vec::new();
        while let Some(letter) = self.rest.next_if(|&letter| letter != '|' && letter != ')') {
            let node = match letter {
                '.' => Node::Take(Takes::Any),
                '^' => Node::At(Anchor::Start),
                '$' => Node::At(Anchor::End),
                '[' => Node::Take(self.class()?),
                '(' => self.group()?,
                '\\' => self.escape()?,
                '*' | '+' | '?' | '{' => return Err(format!("`{letter}` repeats nothing. Write `\\{letter}` for the character")),
                letter => Node::Take(Takes::One(letter)),
            };
            nodes.push(self.repeated(node)?);
        }
        Ok(Node::Sequence(nodes))
    }

    fn group(&mut self) -> Result<Node, String> {
        if self.rest.peek() == Some(&'?') {
            return Err("`(?` is not supported. Write `(` for a group".to_string());
        }
        self.depth += 1;
        if self.depth > MOST_NESTED {
            return Err("the groups are nested too deep".to_string());
        }
        let node = self.either()?;
        self.depth -= 1;
        if self.rest.next_if_eq(&')').is_none() {
            return Err("a `(` has no `)`".to_string());
        }
        Ok(node)
    }

    fn repeated(&mut self, node: Node) -> Result<Node, String> {
        let (least, most) = match self.rest.next_if(|letter| matches!(letter, '*' | '+' | '?' | '{')) {
            None => return Ok(node),
            Some('*') => (0, None),
            Some('+') => (1, None),
            Some('?') => (0, Some(1)),
            Some(_) => self.count()?,
        };
        if let Some(second) = self.rest.peek().filter(|letter| matches!(letter, '*' | '+' | '?' | '{')) {
            return Err(format!("`{second}` follows another repetition. Put the repeated part in a group"));
        }
        Ok(Node::Repeat(Box::new(node), least, most))
    }

    /// The `n}`, `n,}` or `n,m}` after a `{`.
    fn count(&mut self) -> Result<(u32, Option<u32>), String> {
        let wrong = || "a count is `{n}`, `{n,}` or `{n,m}` with n no larger than m".to_string();
        let mut written = String::new();
        loop {
            match self.rest.next() {
                Some('}') => break,
                Some(letter) => written.push(letter),
                None => return Err(wrong()),
            }
        }
        let number = |text: &str| text.parse::<u32>().ok().filter(|&number| number as usize <= MOST_STEPS).ok_or_else(wrong);
        let (least, most) = match written.split_once(',') {
            None => (number(&written)?, Some(number(&written)?)),
            Some((least, "")) => (number(least)?, None),
            Some((least, most)) => (number(least)?, Some(number(most)?)),
        };
        if most.is_some_and(|most| most < least) {
            return Err(wrong());
        }
        Ok((least, most))
    }

    fn escape(&mut self) -> Result<Node, String> {
        match self.rest.peek() {
            Some('b') => {
                self.rest.next();
                Ok(Node::At(Anchor::Boundary))
            }
            Some('B') => {
                self.rest.next();
                Ok(Node::At(Anchor::NoBoundary))
            }
            _ => Ok(Node::Take(match self.escaped()? {
                Item::Range(first, _) => Takes::One(first),
                item => Takes::Class { items: vec![item], negated: false },
            })),
        }
    }

    /// What follows a `\`, as an item that a class may hold.
    fn escaped(&mut self) -> Result<Item, String> {
        let named = |name, negated| Ok(Item::Named { name, negated });
        let single = |letter| Ok(Item::Range(letter, letter));
        match self.rest.next() {
            Some('d') => named(Name::Digit, false),
            Some('D') => named(Name::Digit, true),
            Some('w') => named(Name::Word, false),
            Some('W') => named(Name::Word, true),
            Some('s') => named(Name::Space, false),
            Some('S') => named(Name::Space, true),
            Some('t') => single('\t'),
            Some(letter) if !letter.is_alphanumeric() => single(letter),
            Some(letter) => Err(format!("`\\{letter}` is not supported")),
            None => Err("the expression ends with a `\\`".to_string()),
        }
    }

    fn class(&mut self) -> Result<Takes, String> {
        let negated = self.rest.next_if_eq(&'^').is_some();
        let mut items = Vec::new();
        loop {
            let item = match self.rest.next() {
                None => return Err("a `[` has no `]`".to_string()),
                // A `]` that stands first is a character of the class.
                Some(']') if !items.is_empty() => break,
                Some('\\') => self.escaped()?,
                Some(letter) => Item::Range(letter, letter),
            };
            let Item::Range(first, _) = item else {
                items.push(item);
                continue;
            };
            if self.rest.next_if_eq(&'-').is_none() {
                items.push(item);
                continue;
            }
            let last = match self.rest.peek() {
                Some(']') | None => {
                    items.extend([item, Item::Range('-', '-')]);
                    continue;
                }
                _ => match self.rest.next() {
                    Some('\\') => self.escaped()?,
                    Some(letter) => Item::Range(letter, letter),
                    None => return Err("a `[` has no `]`".to_string()),
                },
            };
            match last {
                Item::Range(last, _) if first <= last => items.push(Item::Range(first, last)),
                _ => return Err(format!("the range that starts with `{first}` ends before it starts")),
            }
        }
        Ok(Takes::Class { items, negated })
    }
}

#[cfg(test)]
mod tests {
    use super::Expression;

    fn matches(expression: &str, line: &str) -> bool {
        Expression::read(expression).unwrap().matches(line)
    }

    #[test]
    fn matches_each_form_anywhere_in_a_line() {
        for (expression, line, expected) in [
            ("Approve[P]ayout\\b", "class ApprovePayout", true),
            ("Approve[P]ayout\\b", "ApprovePayouts", false),
            ("app\\.Use", "    app.UseAuthorization();", true),
            ("app\\.Use", "    appXUse", false),
            ("^a(bc|de)+$", "abcde", true),
            ("^a(bc|de)+$", "abcd", false),
            ("x{2,3}y", "xxy", true),
            ("^x{2,3}y", "xxxxy", false),
            ("\\d\\s\\w", "a 1 b", true),
            ("[^a-c-]", "ab-c", false),
            ("\\Bayout", "Payout", true),
            ("(a*)*b", "aaaa", false),
            ("say \"yes\"", "say \"yes\"", true),
        ] {
            assert_eq!(matches(expression, line), expected, "{expression} on {line}");
        }
    }

    #[test]
    fn refuses_what_it_cannot_search() {
        for expression in ["(", "a)", "[a", "*a", "a**", "a{2", "a{3,2}", "\\", "\\q", "(?:a)", "(a{9999}){9999}"] {
            assert!(Expression::read(expression).is_err(), "{expression}");
        }
    }
}
