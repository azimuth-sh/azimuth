//! What the parser says about the source files: modules, types, `impl`s, functions, calls and the
//! code that a `cfg` switches off.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use proc_macro2::{Span, TokenStream};
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

use crate::cargo::{relative, Cfg, Package};
use crate::index::Position;

pub type Range = (Position, Position);

pub fn holds(range: &Range, at: Position) -> bool {
    range.0 <= at && at < range.1
}

fn start(span: Span) -> Position {
    (span.start().line, span.start().column)
}

fn range(span: Span) -> Range {
    (start(span), (span.end().line, span.end().column))
}

pub struct Module {
    pub path: String,
    /// The whole file for the module of a file.
    pub range: Range,
    pub is_file: bool,
    pub cfg_test: bool,
    /// The attributes of the functions that the module holds itself.
    pub attributes: Vec<Attribute>,
}

pub struct Attribute {
    pub written: String,
    pub at: Position,
}

pub struct Type {
    pub name_at: Position,
    pub range: Range,
    pub derives: Vec<String>,
}

pub struct Named {
    pub at: Position,
    pub arguments: Vec<Position>,
}

pub struct Impl {
    pub range: Range,
    pub self_at: Option<Position>,
    pub implemented: Option<Named>,
    pub members: Vec<String>,
}

pub struct TraitMethod {
    pub trait_at: Position,
    pub name: String,
    /// The body of a default method.
    pub body: Option<Range>,
}

pub struct Function {
    pub name_at: Position,
    /// From the first attribute or doc comment to the closing brace.
    pub range: Range,
    pub attributes: Vec<Attribute>,
}

pub enum Argument {
    Literal(String),
    Interpolated(String),
    /// A path, which names a constant when the index says so.
    Path(Position),
    Other,
}

pub struct Call {
    pub at: Position,
    /// The path as written, with the imports of the file applied.
    pub written: Vec<String>,
    pub arguments: Vec<Argument>,
    pub type_arguments: Vec<Position>,
}

pub struct Creation {
    pub at: Position,
    pub type_at: Position,
}

pub struct Macro {
    pub at: Position,
    pub name_at: Position,
}

#[derive(Default)]
pub struct File {
    pub lines: usize,
    pub failure: Option<String>,
    /// The targets that compile the file, by their index in the list of targets.
    pub targets: Vec<usize>,
    pub modules: Vec<Module>,
    pub types: Vec<Type>,
    pub impls: Vec<Impl>,
    pub trait_methods: Vec<TraitMethod>,
    pub functions: Vec<Function>,
    pub calls: Vec<Call>,
    pub creations: Vec<Creation>,
    pub macros: Vec<Macro>,
    /// The files that `include_str!`, `include_bytes!` or `include!` names, with the place of the
    /// macro and the number of their lines.
    pub includes: Vec<(Position, String, usize)>,
    /// The named files that do not exist, from the root of the repository.
    pub absent_includes: Vec<String>,
    /// The constants whose value is a text literal, by the place of their name.
    pub constants: BTreeMap<Position, String>,
    pub inactive: Vec<Range>,
    pub uses: Vec<Range>,
    imports: BTreeMap<String, Vec<String>>,
}

impl File {
    /// Whether the name at a place counts: code that is built, outside `use` lines.
    pub fn reads(&self, at: Position) -> bool {
        !self
            .inactive
            .iter()
            .chain(&self.uses)
            .any(|range| holds(range, at))
    }

    /// The paths under which the file imports a type of this name from this crate.
    pub fn imported(&self, crate_name: &str, name: &str) -> Option<String> {
        self.imports
            .get(name)
            .filter(|path| path.first().is_some_and(|first| first == crate_name))
            .map(|path| path.join("::"))
    }
}

pub struct Sources {
    pub files: BTreeMap<String, File>,
    /// For each target, whether it is a library.
    pub libraries: Vec<bool>,
}

/// Every file that a target of the repository's packages compiles.
pub fn read(root: &Path, packages: &[Package], cfg: &Cfg) -> Sources {
    let mut sources = Sources {
        files: BTreeMap::new(),
        libraries: Vec::new(),
    };
    for package in packages.iter().filter(|package| package.member) {
        for target in &package.targets {
            let number = sources.libraries.len();
            sources.libraries.push(target.library);
            let mut walk = Walk {
                root,
                cfg,
                package,
                target: number,
                files: &mut sources.files,
            };
            let folder = target.root_file.parent().unwrap_or(root).to_path_buf();
            walk.file(&target.root_file, &folder, &target.crate_name, false);
        }
    }
    sources
}

struct Walk<'a> {
    root: &'a Path,
    cfg: &'a Cfg,
    package: &'a Package,
    target: usize,
    files: &'a mut BTreeMap<String, File>,
}

impl Walk<'_> {
    /// `folder` is where the files of the module's children stand.
    fn file(&mut self, path: &Path, folder: &Path, module: &str, cfg_test: bool) {
        let Some(name) = relative(self.root, path) else {
            return;
        };
        if let Some(known) = self.files.get_mut(&name) {
            if !known.targets.contains(&self.target) {
                known.targets.push(self.target);
            }
            return;
        }
        let Ok(text) = std::fs::read_to_string(path) else {
            return;
        };
        let mut file = File {
            lines: text.lines().count().max(1),
            targets: vec![self.target],
            ..File::default()
        };
        let mut children = Vec::new();
        match syn::parse_file(&text) {
            Ok(parsed) => {
                imports(&parsed.items, &mut file.imports);
                let whole = ((1, 0), (file.lines + 1, 0));
                file.modules.push(Module {
                    path: module.to_string(),
                    range: whole,
                    is_file: true,
                    cfg_test,
                    attributes: self.function_attributes(&parsed.items),
                });
                let mut reader = Reader {
                    walk: self,
                    file: &mut file,
                    children: &mut children,
                    path,
                    folder: folder.to_path_buf(),
                    module: module.to_string(),
                };
                for item in &parsed.items {
                    reader.visit_item(item);
                }
            }
            Err(error) => {
                file.failure = Some(format!(
                    "the parser stops at line {}: {error}",
                    error.span().start().line
                ));
            }
        }
        self.files.insert(name, file);
        for child in children {
            self.file(&child.path, &child.folder, &child.module, child.cfg_test);
        }
    }

    /// Whether the build holds the item. A predicate that cannot be told keeps it.
    fn built(&self, attributes: &[syn::Attribute]) -> bool {
        attributes
            .iter()
            .filter(|attribute| attribute.path().is_ident("cfg"))
            .all(|attribute| {
                attribute
                    .parse_args::<syn::Meta>()
                    .ok()
                    .and_then(|meta| self.evaluate(&meta, true))
                    != Some(false)
            })
    }

    fn gated_by_test(&self, attributes: &[syn::Attribute]) -> bool {
        attributes
            .iter()
            .filter(|attribute| attribute.path().is_ident("cfg"))
            .filter_map(|attribute| attribute.parse_args::<syn::Meta>().ok())
            .any(|meta| self.evaluate(&meta, false) == Some(false))
    }

    fn evaluate(&self, meta: &syn::Meta, test: bool) -> Option<bool> {
        match meta {
            syn::Meta::Path(path) => {
                let name = path.get_ident()?.to_string();
                match name.as_str() {
                    "test" => Some(test),
                    "unix" | "windows" | "debug_assertions" => Some(self.cfg.holds(&name)),
                    "doc" | "miri" => Some(false),
                    _ => self.cfg.holds(&name).then_some(true),
                }
            }
            syn::Meta::NameValue(pair) => {
                let name = pair.path.get_ident()?.to_string();
                let value = literal(&pair.value)?;
                if name == "feature" {
                    Some(self.package.features.contains(&value))
                } else if name.starts_with("target_") || name == "panic" {
                    Some(self.cfg.holds(&format!("{name}=\"{value}\"")))
                } else {
                    None
                }
            }
            syn::Meta::List(list) => {
                let parts = Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated
                    .parse2(list.tokens.clone())
                    .ok()?;
                let values: Vec<Option<bool>> =
                    parts.iter().map(|part| self.evaluate(part, test)).collect();
                if list.path.is_ident("all") {
                    if values.contains(&Some(false)) {
                        Some(false)
                    } else {
                        values.iter().all(Option::is_some).then_some(true)
                    }
                } else if list.path.is_ident("any") {
                    if values.contains(&Some(true)) {
                        Some(true)
                    } else {
                        values.iter().all(Option::is_some).then_some(false)
                    }
                } else if list.path.is_ident("not") {
                    values.first().copied().flatten().map(|value| !value)
                } else {
                    None
                }
            }
        }
    }

    fn function_attributes(&self, items: &[syn::Item]) -> Vec<Attribute> {
        items
            .iter()
            .filter_map(|item| match item {
                syn::Item::Fn(function) if self.built(&function.attrs) => Some(function),
                _ => None,
            })
            .flat_map(|function| written_attributes(&function.attrs))
            .collect()
    }
}

fn written_attributes(attributes: &[syn::Attribute]) -> Vec<Attribute> {
    attributes
        .iter()
        .filter(|attribute| !attribute.path().is_ident("doc"))
        .filter_map(|attribute| {
            let last = attribute.path().segments.last()?;
            Some(Attribute {
                written: joined(attribute.path()),
                at: start(last.ident.span()),
            })
        })
        .collect()
}

fn derives(attributes: &[syn::Attribute]) -> Vec<String> {
    attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident("derive"))
        .filter_map(|attribute| {
            attribute
                .parse_args_with(Punctuated::<syn::Path, syn::Token![,]>::parse_terminated)
                .ok()
        })
        .flatten()
        .filter_map(|path| Some(path.segments.last()?.ident.to_string()))
        .collect()
}

fn joined(path: &syn::Path) -> String {
    path.segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect::<Vec<_>>()
        .join("::")
}

fn literal(expression: &syn::Expr) -> Option<String> {
    match expression {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(text),
            ..
        }) => Some(text.value()),
        _ => None,
    }
}

fn imports(items: &[syn::Item], found: &mut BTreeMap<String, Vec<String>>) {
    for item in items {
        match item {
            syn::Item::Use(used) => import(&used.tree, &mut Vec::new(), found),
            syn::Item::Mod(module) => {
                if let Some((_, items)) = &module.content {
                    imports(items, found);
                }
            }
            _ => {}
        }
    }
}

fn import(tree: &syn::UseTree, above: &mut Vec<String>, found: &mut BTreeMap<String, Vec<String>>) {
    match tree {
        syn::UseTree::Path(path) => {
            above.push(path.ident.to_string());
            import(&path.tree, above, found);
            above.pop();
        }
        syn::UseTree::Name(name) => {
            let name = name.ident.to_string();
            let mut path = above.clone();
            if name == "self" {
                if let Some(last) = above.last() {
                    found.insert(last.clone(), path);
                }
            } else {
                path.push(name.clone());
                found.insert(name, path);
            }
        }
        syn::UseTree::Rename(renamed) => {
            let mut path = above.clone();
            path.push(renamed.ident.to_string());
            found.insert(renamed.rename.to_string(), path);
        }
        syn::UseTree::Group(group) => {
            for tree in &group.items {
                import(tree, above, found);
            }
        }
        syn::UseTree::Glob(_) => {}
    }
}

struct Child {
    path: PathBuf,
    folder: PathBuf,
    module: String,
    cfg_test: bool,
}

struct Reader<'a, 'b> {
    walk: &'a Walk<'b>,
    file: &'a mut File,
    children: &'a mut Vec<Child>,
    path: &'a Path,
    folder: PathBuf,
    module: String,
}

impl Reader<'_, '_> {
    /// Records the code that the build leaves out, and says whether to read it.
    fn built(&mut self, attributes: &[syn::Attribute], span: Span) -> bool {
        let built = self.walk.built(attributes);
        if !built {
            self.file.inactive.push(range(span));
        }
        built
    }

    fn module(&mut self, module: &syn::ItemMod) {
        let name = module.ident.to_string();
        let name = name.trim_start_matches("r#");
        let path = format!("{}::{name}", self.module);
        let cfg_test = self.walk.gated_by_test(&module.attrs);
        let given = module
            .attrs
            .iter()
            .filter(|attribute| attribute.path().is_ident("path"))
            .find_map(|attribute| match &attribute.meta {
                syn::Meta::NameValue(pair) => literal(&pair.value),
                _ => None,
            });
        match &module.content {
            Some((_, items)) => {
                self.file.modules.push(Module {
                    path: path.clone(),
                    range: range(module.span()),
                    is_file: false,
                    cfg_test,
                    attributes: self.walk.function_attributes(items),
                });
                let outer = std::mem::replace(&mut self.module, path);
                let folder = self.folder.join(given.as_deref().unwrap_or(name));
                let outer_folder = std::mem::replace(&mut self.folder, folder);
                for item in items {
                    self.visit_item(item);
                }
                self.module = outer;
                self.folder = outer_folder;
            }
            None => {
                let file = match given {
                    Some(given) => self.path.parent().map(|parent| parent.join(given)),
                    None => [
                        self.folder.join(format!("{name}.rs")),
                        self.folder.join(name).join("mod.rs"),
                    ]
                    .into_iter()
                    .find(|file| file.is_file()),
                };
                let Some(file) = file else {
                    return;
                };
                let folder = if file.file_name().is_some_and(|file| file == "mod.rs") {
                    file.parent().map(Path::to_path_buf).unwrap_or_default()
                } else {
                    file.with_extension("")
                };
                self.children.push(Child {
                    path: file,
                    folder,
                    module: path,
                    cfg_test,
                });
            }
        }
    }

    fn function(&mut self, ident: &syn::Ident, attributes: &[syn::Attribute], span: Span) {
        let from = attributes
            .iter()
            .map(|attribute| start(attribute.span()))
            .min();
        let whole = range(span);
        self.file.functions.push(Function {
            name_at: start(ident.span()),
            range: (from.map_or(whole.0, |from| from.min(whole.0)), whole.1),
            attributes: written_attributes(attributes),
        });
    }

    fn named(path: &syn::Path) -> Option<Named> {
        let last = path.segments.last()?;
        let arguments = match &last.arguments {
            syn::PathArguments::AngleBracketed(given) => given
                .args
                .iter()
                .filter_map(|argument| match argument {
                    syn::GenericArgument::Type(syn::Type::Path(of)) => of
                        .path
                        .segments
                        .last()
                        .map(|segment| start(segment.ident.span())),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        };
        Some(Named {
            at: start(last.ident.span()),
            arguments,
        })
    }

    fn expand(&self, path: &syn::Path) -> Vec<String> {
        let written: Vec<String> = path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect();
        match written
            .first()
            .and_then(|first| self.file.imports.get(first))
        {
            Some(imported) => imported.iter().chain(&written[1..]).cloned().collect(),
            None => written,
        }
    }

    fn argument(expression: &syn::Expr) -> Argument {
        match expression {
            syn::Expr::Reference(of) => Self::argument(&of.expr),
            syn::Expr::Paren(of) => Self::argument(&of.expr),
            syn::Expr::Group(of) => Self::argument(&of.expr),
            syn::Expr::Lit(_) => literal(expression).map_or(Argument::Other, Argument::Literal),
            syn::Expr::Macro(of) if of.mac.path.is_ident("format") => {
                match Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated
                    .parse2(of.mac.tokens.clone())
                    .ok()
                    .and_then(|parts| parts.first().and_then(literal))
                {
                    Some(template) => Argument::Interpolated(holes(&template)),
                    None => Argument::Other,
                }
            }
            syn::Expr::Path(of) => of.path.segments.last().map_or(Argument::Other, |last| {
                Argument::Path(start(last.ident.span()))
            }),
            _ => Argument::Other,
        }
    }

    fn read_macro(&mut self, used: &syn::Macro) {
        let Some(last) = used.path.segments.last() else {
            return;
        };
        let name = last.ident.to_string();
        let at = start(used.path.span());
        self.file.macros.push(Macro {
            at,
            name_at: start(last.ident.span()),
        });
        if matches!(name.as_str(), "include" | "include_str" | "include_bytes") {
            let named = syn::parse2::<syn::LitStr>(used.tokens.clone()).ok();
            let given = named.and_then(|named| Some(self.path.parent()?.join(named.value())));
            if let Some(absent) = given.as_ref().filter(|path| !path.exists()) {
                self.file
                    .absent_includes
                    .extend(relative(self.walk.root, absent));
            }
            if let Some((file, lines)) = given.and_then(|path| {
                let path = path.canonicalize().ok()?;
                let content = std::fs::read(&path).ok()?;
                let lines = String::from_utf8_lossy(&content).lines().count().max(1);
                Some((relative(self.walk.root, &path)?, lines))
            }) {
                self.file.includes.push((at, file, lines));
            }
        }
        self.tokens(used.tokens.clone());
    }

    /// The expressions that the arguments of a macro hold, where they read as a list of them.
    fn tokens(&mut self, tokens: TokenStream) {
        if let Ok(parts) = Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated.parse2(tokens)
        {
            for part in &parts {
                self.visit_expr(part);
            }
        }
    }
}

/// The template of a `format!` call with `{}` for each placeholder.
fn holes(template: &str) -> String {
    let mut found = String::new();
    let mut characters = template.chars().peekable();
    while let Some(character) = characters.next() {
        match character {
            '{' if characters.peek() == Some(&'{') => {
                characters.next();
                found.push('{');
            }
            '}' if characters.peek() == Some(&'}') => {
                characters.next();
                found.push('}');
            }
            '{' => {
                characters.by_ref().take_while(|next| *next != '}').count();
                found.push_str("{}");
            }
            other => found.push(other),
        }
    }
    found
}

impl<'ast> Visit<'ast> for Reader<'_, '_> {
    fn visit_item(&mut self, item: &'ast syn::Item) {
        let attributes: &[syn::Attribute] = match item {
            syn::Item::Const(item) => &item.attrs,
            syn::Item::Enum(item) => &item.attrs,
            syn::Item::Fn(item) => &item.attrs,
            syn::Item::Impl(item) => &item.attrs,
            syn::Item::Macro(item) => &item.attrs,
            syn::Item::Mod(item) => &item.attrs,
            syn::Item::Static(item) => &item.attrs,
            syn::Item::Struct(item) => &item.attrs,
            syn::Item::Trait(item) => &item.attrs,
            syn::Item::Type(item) => &item.attrs,
            syn::Item::Union(item) => &item.attrs,
            syn::Item::Use(item) => &item.attrs,
            _ => &[],
        };
        if !self.built(attributes, item.span()) {
            return;
        }
        let declared = match item {
            syn::Item::Struct(item) => Some(&item.ident),
            syn::Item::Enum(item) => Some(&item.ident),
            syn::Item::Union(item) => Some(&item.ident),
            _ => None,
        };
        if let Some(ident) = declared {
            self.file.types.push(Type {
                name_at: start(ident.span()),
                range: range(item.span()),
                derives: derives(attributes),
            });
        }
        if let syn::Item::Const(constant) = item {
            if let Some(value) = literal(&constant.expr) {
                self.file
                    .constants
                    .insert(start(constant.ident.span()), value);
            }
        }
        match item {
            syn::Item::Mod(module) => self.module(module),
            syn::Item::Use(_) => self.file.uses.push(range(item.span())),
            syn::Item::Macro(used) if used.mac.path.is_ident("macro_rules") => {}
            _ => visit::visit_item(self, item),
        }
    }

    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        self.function(&item.sig.ident, &item.attrs, item.span());
        visit::visit_item_fn(self, item);
    }

    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let self_at = match &*item.self_ty {
            syn::Type::Path(of) => of.path.segments.last().map(|last| start(last.ident.span())),
            _ => None,
        };
        let members = item
            .items
            .iter()
            .filter_map(|member| match member {
                syn::ImplItem::Fn(function) if self.walk.built(&function.attrs) => {
                    Some(function.sig.ident.to_string())
                }
                syn::ImplItem::Const(constant) => Some(constant.ident.to_string()),
                _ => None,
            })
            .collect();
        self.file.impls.push(Impl {
            range: range(item.span()),
            self_at,
            implemented: item.trait_.as_ref().and_then(|(path, _)| Self::named(path)),
            members,
        });
        visit::visit_item_impl(self, item);
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        if self.built(&item.attrs, item.span()) {
            self.function(&item.sig.ident, &item.attrs, item.span());
            visit::visit_impl_item_fn(self, item);
        }
    }

    fn visit_item_trait(&mut self, item: &'ast syn::ItemTrait) {
        for member in &item.items {
            if let syn::TraitItem::Fn(function) = member {
                self.file.trait_methods.push(TraitMethod {
                    trait_at: start(item.ident.span()),
                    name: function.sig.ident.to_string(),
                    body: function.default.as_ref().map(|body| range(body.span())),
                });
            }
        }
        visit::visit_item_trait(self, item);
    }

    fn visit_stmt(&mut self, statement: &'ast syn::Stmt) {
        let attributes: &[syn::Attribute] = match statement {
            syn::Stmt::Local(local) => &local.attrs,
            syn::Stmt::Macro(used) => &used.attrs,
            _ => &[],
        };
        if self.built(attributes, statement.span()) {
            visit::visit_stmt(self, statement);
        }
    }

    fn visit_macro(&mut self, used: &'ast syn::Macro) {
        self.read_macro(used);
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let syn::Expr::Path(function) = &*call.func {
            if let Some(last) = function.path.segments.last() {
                let type_arguments = Self::named(&function.path)
                    .map(|named| named.arguments)
                    .unwrap_or_default();
                self.file.calls.push(Call {
                    at: start(last.ident.span()),
                    written: self.expand(&function.path),
                    arguments: call.args.iter().map(Self::argument).collect(),
                    type_arguments,
                });
            }
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        let type_arguments = call
            .turbofish
            .iter()
            .flat_map(|given| &given.args)
            .filter_map(|argument| match argument {
                syn::GenericArgument::Type(syn::Type::Path(of)) => {
                    of.path.segments.last().map(|last| start(last.ident.span()))
                }
                _ => None,
            })
            .collect();
        self.file.calls.push(Call {
            at: start(call.method.span()),
            written: Vec::new(),
            arguments: call.args.iter().map(Self::argument).collect(),
            type_arguments,
        });
        visit::visit_expr_method_call(self, call);
    }

    fn visit_expr_struct(&mut self, creation: &'ast syn::ExprStruct) {
        if let Some(last) = creation.path.segments.last() {
            self.file.creations.push(Creation {
                at: start(creation.span()),
                type_at: start(last.ident.span()),
            });
        }
        visit::visit_expr_struct(self, creation);
    }
}
