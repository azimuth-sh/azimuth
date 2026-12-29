//! The SCIP index that `rust-analyzer scip` writes: what each name of the code stands for.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;

use protobuf::Message;
use scip::types::{descriptor::Suffix, Index as ScipIndex};

const MISSING: &str = "the Rust graph builder needs rust-analyzer. List it in `rust-toolchain.toml` with the line `components = [\"rust-analyzer\", \"rust-src\"]`, or run `rustup component add rust-analyzer rust-src`";

/// A line from 1 and a column in characters from 0, as the parser of the builder counts them.
pub type Position = (usize, usize);

#[derive(Clone, Copy, PartialEq)]
pub enum Part {
    Namespace,
    Type,
    TypeParameter,
    Other,
}

/// A symbol that another file can name.
pub struct Symbol {
    pub package: String,
    pub version: String,
    pub path: Vec<(String, Part)>,
}

impl Symbol {
    pub fn name(&self) -> &str {
        self.path.last().map_or("", |(name, _)| name)
    }

    pub fn is_module(&self) -> bool {
        self.path
            .last()
            .is_none_or(|(_, part)| *part == Part::Namespace)
    }

    /// Whether the symbol names an `impl` block itself, which is what `Self` stands for.
    pub fn is_impl(&self) -> bool {
        self.path
            .iter()
            .position(|(name, part)| name == "impl" && *part == Part::Type)
            .is_some_and(|at| {
                self.path[at + 1..]
                    .iter()
                    .all(|(_, part)| *part == Part::TypeParameter)
            })
    }

    /// The name of the item inside its type or module, or none for a type itself.
    pub fn member(&self) -> Option<&str> {
        match self.path.as_slice() {
            [.., (_, Part::Type), (name, Part::Type)] => Some(name),
            [.., (_, Part::Type)] => None,
            [.., (name, _)] => Some(name),
            [] => None,
        }
    }

    /// The modules and, for an associated item, the type that holds the item.
    pub fn receiver(&self) -> Vec<String> {
        let mut path = Vec::new();
        let before = &self.path[..self.path.len().saturating_sub(1)];
        let mut parts = before.iter();
        while let Some((name, part)) = parts.next() {
            if name == "impl" && *part == Part::Type {
                if let Some((own, _)) = parts.next() {
                    path.push(bare(own));
                }
                break;
            }
            path.push(name.clone());
        }
        path
    }

    /// The type that an item of an `impl` or a member of a type belongs to, as a symbol path.
    pub fn owner(&self) -> Option<Vec<String>> {
        let type_at = self.path[..self.path.len().saturating_sub(1)]
            .iter()
            .position(|(_, part)| *part == Part::Type)?;
        let mut path: Vec<String> = self.path[..type_at]
            .iter()
            .map(|(name, _)| name.clone())
            .collect();
        let (name, _) = &self.path[type_at];
        if name == "impl" {
            path.push(bare(&self.path.get(type_at + 1)?.0));
        } else {
            path.push(name.clone());
        }
        Some(path)
    }

    /// The trait of the `impl` that holds the item, without its arguments.
    pub fn implemented_trait(&self) -> Option<String> {
        let at = self.path.iter().position(|(name, _)| name == "impl")?;
        let rest = &self.path[at + 1..self.path.len().saturating_sub(1)];
        rest.get(1).map(|(name, _)| bare(name))
    }
}

fn bare(name: &str) -> String {
    let name = name.trim_start_matches('&');
    name.split('<').next().unwrap_or(name).to_string()
}

#[derive(Clone)]
pub struct Occurrence {
    pub at: Position,
    pub symbol: String,
    pub definition: bool,
}

#[derive(Default)]
pub struct Index {
    /// The occurrences of each document, from the root of the repository, in the order of the text.
    pub files: BTreeMap<String, Vec<Occurrence>>,
    pub definitions: HashMap<String, Vec<(String, Position)>>,
    at: HashMap<(String, Position), String>,
    symbols: HashMap<String, Symbol>,
}

impl Index {
    pub fn symbol(&self, text: &str) -> Option<&Symbol> {
        self.symbols.get(text)
    }

    pub fn symbol_at(&self, file: &str, at: Position) -> Option<&str> {
        self.at.get(&(file.to_string(), at)).map(String::as_str)
    }

    fn add(&mut self, file: &str, occurrence: Occurrence) {
        let text = &occurrence.symbol;
        self.at
            .insert((file.to_string(), occurrence.at), text.clone());
        if !self.symbols.contains_key(text) {
            let Some(symbol) = read_symbol(text) else {
                return;
            };
            self.symbols.insert(text.clone(), symbol);
        }
        if occurrence.definition {
            self.definitions
                .entry(text.clone())
                .or_default()
                .push((file.to_string(), occurrence.at));
        }
        self.files
            .entry(file.to_string())
            .or_default()
            .push(occurrence);
    }
}

fn read_symbol(text: &str) -> Option<Symbol> {
    if text.starts_with("local ") {
        return None;
    }
    let parsed = scip::symbol::parse_symbol(text).ok()?;
    let package = parsed.package.as_ref()?;
    Some(Symbol {
        package: package.name.clone(),
        version: package.version.clone(),
        path: parsed
            .descriptors
            .iter()
            .map(|descriptor| {
                let part = match descriptor.suffix.enum_value() {
                    Ok(Suffix::Namespace) => Part::Namespace,
                    Ok(Suffix::Type) => Part::Type,
                    Ok(Suffix::TypeParameter) => Part::TypeParameter,
                    _ => Part::Other,
                };
                (descriptor.name.clone(), part)
            })
            .collect(),
    })
}

/// The index of the workspace in `folder`. Paths of the index start at the root of the repository.
pub fn read(
    root: &Path,
    folder: &Path,
    scratch: &Path,
    lines: &mut dyn FnMut(&str) -> Vec<String>,
) -> Result<Index, String> {
    let version = version(root)?;
    std::fs::create_dir_all(scratch)
        .map_err(|error| format!("the folder `{}` cannot be made: {error}", scratch.display()))?;
    let output: PathBuf = scratch.join(format!("index-{}.scip", std::process::id()));
    let run = Command::new("rust-analyzer")
        .current_dir(root)
        .arg("scip")
        .arg(folder)
        .arg("--output")
        .arg(&output)
        .output()
        .map_err(|error| format!("{MISSING}: {error}"))?;
    let bytes = std::fs::read(&output);
    let _ = std::fs::remove_file(&output);
    if !run.status.success() {
        let stderr = String::from_utf8_lossy(&run.stderr);
        return Err(format!(
            "rust-analyzer {version} failed with {}:\n{stderr}",
            run.status
        ));
    }
    let bytes = bytes.map_err(|error| format!("rust-analyzer wrote no index: {error}"))?;
    let scip = ScipIndex::parse_from_bytes(&bytes)
        .map_err(|error| format!("rust-analyzer wrote an index that cannot be read: {error}"))?;

    let mut index = Index::default();
    for document in scip.documents {
        let path = folder.join(&document.relative_path);
        let Some(file) = crate::cargo::relative(root, &path) else {
            continue;
        };
        let text = lines(&file);
        let mut occurrences = document.occurrences;
        occurrences.sort_by_key(|occurrence| occurrence.range.clone());
        for occurrence in occurrences {
            let [line, byte, ..] = occurrence.range[..] else {
                continue;
            };
            let line = line.max(0) as usize;
            let byte = byte.max(0) as usize;
            let column = text
                .get(line)
                .and_then(|text| text.get(..byte))
                .map_or(byte, |before| before.chars().count());
            index.add(
                &file,
                Occurrence {
                    at: (line + 1, column),
                    symbol: occurrence.symbol,
                    // The lowest bit of the roles marks a definition.
                    definition: occurrence.symbol_roles & 1 != 0,
                },
            );
        }
    }
    Ok(index)
}

/// The lowest and the highest rust-analyzer the builder was tested with. A version outside them
/// may write an index that means something else, so it is refused and never read.
const TESTED: [(&str, [u64; 3]); 2] = [("1.99.1", [1, 99, 1]), ("1.99.1", [1, 99, 1])];

fn check_tested(version: &str) -> Result<(), String> {
    let number = version.split_whitespace().next().unwrap_or_default();
    let parts: Option<Vec<u64>> = number.split('.').map(|part| part.parse().ok()).collect();
    let [(low, lowest), (high, highest)] = TESTED;
    match parts.as_deref() {
        Some(parts) if parts >= &lowest[..] && parts <= &highest[..] => Ok(()),
        _ => Err(format!(
            "rust-analyzer {number} is outside the range this builder was tested with, {low} to {high}"
        )),
    }
}

/// The version of the rust-analyzer of the repository's toolchain, when it is one of the tested.
pub fn version(root: &Path) -> Result<String, String> {
    let output = Command::new("rust-analyzer")
        .current_dir(root)
        .arg("--version")
        .output()
        .map_err(|error| format!("{MISSING}: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "{MISSING}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let version = text
        .trim()
        .strip_prefix("rust-analyzer ")
        .unwrap_or(text.trim());
    check_tested(version)?;
    Ok(version.to_string())
}
