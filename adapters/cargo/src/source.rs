//! Rust's parser keeps a doc comment on the item it documents, so parsing the files of a test
//! target tells which test each marker stands on, and the `mod` declarations give its path.

use std::path::{Path, PathBuf};

use syn::ext::IdentExt;
use syn::{Attribute, Expr, ExprLit, Item, Lit, Meta};

#[derive(Debug, PartialEq)]
pub struct SourceTest {
    /// The path libtest lists: the modules under the target's root, then the function.
    pub path: String,
    pub checks: Vec<String>,
    pub ignored: bool,
}

/// The tests of one target that carry a marker, found from the target's root file.
pub fn marked_tests(root_file: &Path, marker_key: &str) -> Vec<SourceTest> {
    let Some(file) = parse(root_file) else {
        return Vec::new();
    };
    let folder = root_file
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let mut found = Vec::new();
    walk(
        &file.items,
        &Place {
            modules: Vec::new(),
            folder,
            checks: Vec::new(),
        },
        marker_key,
        &mut found,
    );
    found
}

struct Place {
    modules: Vec<String>,
    /// Where a `mod name;` declared here looks for its file.
    folder: PathBuf,
    /// What the modules around already enroll.
    checks: Vec<String>,
}

fn parse(path: &Path) -> Option<syn::File> {
    let text = std::fs::read_to_string(path).ok()?;
    match syn::parse_file(&text) {
        Ok(file) => Some(file),
        Err(cause) => {
            eprintln!(
                "azimuth-cargo: {} could not be parsed, so no marker in it is placed: {cause}",
                path.display()
            );
            None
        }
    }
}

fn walk(items: &[Item], place: &Place, marker_key: &str, found: &mut Vec<SourceTest>) {
    for item in items {
        match item {
            Item::Fn(function) if is_test(&function.attrs) => {
                let checks = union(&place.checks, markers(&function.attrs, marker_key));
                if !checks.is_empty() {
                    let mut path = place.modules.clone();
                    path.push(function.sig.ident.unraw().to_string());
                    found.push(SourceTest {
                        path: path.join("::"),
                        checks,
                        ignored: is_ignored(&function.attrs),
                    });
                }
            }
            Item::Mod(module) if !has_path_attribute(&module.attrs) => {
                let name = module.ident.unraw().to_string();
                let mut modules = place.modules.clone();
                modules.push(name.clone());
                if let Some((_, inner)) = &module.content {
                    let inside = Place {
                        modules,
                        folder: place.folder.join(&name),
                        checks: union(&place.checks, markers(&module.attrs, marker_key)),
                    };
                    walk(inner, &inside, marker_key, found);
                } else if let Some((file, folder)) = module_file(&place.folder, &name) {
                    let checks = union(&place.checks, markers(&module.attrs, marker_key));
                    let checks = union(&checks, markers(&file.attrs, marker_key));
                    walk(
                        &file.items,
                        &Place {
                            modules,
                            folder,
                            checks,
                        },
                        marker_key,
                        found,
                    );
                }
            }
            _ => {}
        }
    }
}

/// The file of `mod name;` and the folder its own `mod` declarations look in. A module whose
/// file cannot be found is compiled out, or the build would have failed.
fn module_file(folder: &Path, name: &str) -> Option<(syn::File, PathBuf)> {
    let own = folder.join(format!("{name}.rs"));
    if own.is_file() {
        return parse(&own).map(|file| (file, folder.join(name)));
    }
    let directory = folder.join(name);
    let inside = directory.join("mod.rs");
    if inside.is_file() {
        return parse(&inside).map(|file| (file, directory));
    }
    None
}

fn union(first: &[String], second: Vec<String>) -> Vec<String> {
    let mut all = first.to_vec();
    for check in second {
        if !all.contains(&check) {
            all.push(check);
        }
    }
    all
}

/// `#[test]`, and the attributes of test crates that end in `test`, such as `#[tokio::test]`.
fn is_test(attributes: &[Attribute]) -> bool {
    attributes.iter().any(|attribute| {
        attribute
            .path()
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "test")
    })
}

fn is_ignored(attributes: &[Attribute]) -> bool {
    attributes
        .iter()
        .any(|attribute| attribute.path().is_ident("ignore"))
}

/// The files of `#[path]` modules are not followed.
fn has_path_attribute(attributes: &[Attribute]) -> bool {
    attributes
        .iter()
        .any(|attribute| attribute.path().is_ident("path"))
}

/// The ids named by the doc comment lines `<marker_key>: <id>` of an item.
fn markers(attributes: &[Attribute], marker_key: &str) -> Vec<String> {
    let mut ids = Vec::new();
    for attribute in attributes {
        let Meta::NameValue(pair) = &attribute.meta else {
            continue;
        };
        if !pair.path.is_ident("doc") {
            continue;
        }
        let Expr::Lit(ExprLit {
            lit: Lit::Str(text),
            ..
        }) = &pair.value
        else {
            continue;
        };
        for line in text.value().lines() {
            let Some(rest) = line
                .trim_start()
                .strip_prefix(marker_key)
                .and_then(|rest| rest.strip_prefix(':'))
            else {
                continue;
            };
            let id: String = rest
                .trim_start()
                .chars()
                .take_while(|character| character.is_ascii_alphanumeric() || *character == '-')
                .collect();
            if !id.is_empty() && !ids.contains(&id) {
                ids.push(id);
            }
        }
    }
    ids
}
