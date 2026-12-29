//! The calls of each file with what their arguments state, and the calls that build an axum
//! `Router`.

use std::rc::Rc;

use proc_macro2::{Span, TokenStream};
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};

use crate::address::{Piece, Template, Var};
use crate::index::Position;
use crate::units::Code;

fn start(span: Span) -> Position {
    (span.start().line, span.start().column)
}

#[derive(Clone, Default)]
pub struct Argument {
    /// The text that the argument states, where it can be read.
    pub template: Option<Template>,
    /// The last name of a path, or the text of a literal, as in `Method::POST` and `"POST"`.
    pub word: Option<String>,
}

pub struct Site {
    pub file: String,
    /// The place of the name of the called function.
    pub at: Position,
    /// The symbol of the function that holds the call.
    pub function: Option<String>,
    pub in_loop: bool,
    pub arguments: Vec<Argument>,
    /// The method calls of the chain that the call stands in, with their first arguments.
    pub chain: Rc<Vec<(String, Argument)>>,
    /// The path before the name of the called function, as written.
    pub qualifier: Vec<String>,
}

/// What a router belongs to, which decides the prefixes of its routes.
#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Owner {
    Free,
    Function(String),
    Local {
        function: Option<String>,
        name: String,
    },
    Inline(usize),
}

pub enum Handler {
    /// The places of the names of the handler's path, the handler's own name last.
    Named(Vec<Position>),
    Closure,
}

pub struct Route {
    pub file: String,
    pub at: Position,
    pub owner: Owner,
    pub path: Option<String>,
    /// The method and handler pairs, or none for what the builder cannot read.
    pub handlers: Vec<Option<(Vec<String>, Handler)>>,
}

/// A `.nest` or `.merge`: the routes of `target` are served by `holder` under `prefix`.
pub struct Include {
    pub file: String,
    pub at: Position,
    pub holder: Owner,
    pub target: Owner,
    /// None where the prefix cannot be read.
    pub prefix: Option<String>,
    /// The places of the names of the path of the function that makes the router.
    pub named: Vec<Position>,
}

#[derive(Default)]
pub struct Calls {
    pub sites: Vec<Site>,
    pub routes: Vec<Route>,
    pub includes: Vec<Include>,
    inline: usize,
}

const VERBS: [&str; 5] = ["get", "post", "put", "patch", "delete"];

impl Calls {
    pub fn read(&mut self, code: &Code, file: &str, parsed: &syn::File, axum: bool) {
        let mut reader = Reader {
            code,
            file,
            axum,
            found: self,
            function: None,
            owner: Owner::Free,
            locals: Vec::new(),
            parameters: Vec::new(),
            loops: 0,
        };
        reader.visit_file(parsed);
    }
}

struct Reader<'a> {
    code: &'a Code<'a>,
    file: &'a str,
    axum: bool,
    found: &'a mut Calls,
    function: Option<String>,
    owner: Owner,
    locals: Vec<(String, Option<Template>)>,
    parameters: Vec<Option<String>>,
    loops: usize,
}

/// The name by which a function is known to its callers.
pub fn function_key(code: &Code, file: &str, at: Position) -> Option<String> {
    let symbol = code.index.symbol_at(file, at)?;
    Some(if symbol.starts_with("local ") {
        format!("{file} {symbol}")
    } else {
        symbol.to_string()
    })
}

fn bare(expression: &syn::Expr) -> &syn::Expr {
    match expression {
        syn::Expr::Reference(of) => bare(&of.expr),
        syn::Expr::Paren(of) => bare(&of.expr),
        syn::Expr::Group(of) => bare(&of.expr),
        other => other,
    }
}

fn segments(path: &syn::Path) -> Vec<Position> {
    path.segments
        .iter()
        .map(|segment| start(segment.ident.span()))
        .collect()
}

fn expressions(tokens: TokenStream) -> Vec<syn::Expr> {
    Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated
        .parse2(tokens)
        .map(|parts| parts.into_iter().collect())
        .unwrap_or_default()
}

impl Reader<'_> {
    fn in_axum(&self, at: Position, receiver: Option<&str>) -> bool {
        self.code
            .index
            .symbol_at(self.file, at)
            .and_then(|symbol| self.code.index.symbol(symbol))
            .is_some_and(|symbol| {
                symbol.package == "axum"
                    && receiver.is_none_or(|wanted| {
                        symbol.receiver().last().is_some_and(|last| last == wanted)
                    })
            })
    }

    fn constant(&self, at: Position) -> Option<String> {
        let symbol = self.code.index.symbol_at(self.file, at)?;
        match self.code.index.definitions.get(symbol) {
            Some(defined) => defined.iter().find_map(|(file, at)| {
                self.code
                    .sources
                    .files
                    .get(file)?
                    .constants
                    .get(at)
                    .cloned()
            }),
            None => self
                .code
                .sources
                .files
                .get(self.file)?
                .constants
                .get(&at)
                .cloned(),
        }
    }

    fn variable(&self, name: &str) -> Var {
        let mut var = Var {
            name: Some(name.to_string()),
            base: Some(name.to_string()),
            ..Var::default()
        };
        match self.locals.iter().rev().find(|(local, _)| local == name) {
            Some((_, bound)) => var.bound = bound.clone(),
            None => {
                var.parameter = self
                    .parameters
                    .iter()
                    .position(|parameter| parameter.as_deref() == Some(name));
            }
        }
        var
    }

    /// What a name that a `format!` template captures stands for. The template gives it no place
    /// in the index, so a constant is found by its name, where all constants of the name agree.
    fn captured(&self, name: &str) -> Piece {
        let var = self.variable(name);
        let local = self.locals.iter().any(|(local, _)| local == name);
        if local || var.parameter.is_some() {
            return Piece::Var(var);
        }
        let mut values = self.code.sources.files.iter().flat_map(|(file, source)| {
            source.constants.iter().filter_map(move |(at, value)| {
                let symbol = self.code.index.symbol_at(file, *at)?;
                (self.code.index.symbol(symbol)?.name() == name).then_some(value)
            })
        });
        match values.next() {
            Some(value) if values.all(|other| other == value) => Piece::Text(value.clone()),
            _ => Piece::Var(var),
        }
    }

    fn template(&self, expression: &syn::Expr) -> Option<Template> {
        match bare(expression) {
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(text),
                ..
            }) => Some(vec![Piece::Text(text.value())]),
            syn::Expr::Path(of) => {
                let last = of.path.segments.last()?;
                if let Some(value) = self.constant(start(last.ident.span())) {
                    return Some(vec![Piece::Text(value)]);
                }
                let name = of.path.get_ident()?.to_string();
                Some(vec![Piece::Var(self.variable(&name))])
            }
            syn::Expr::Field(of) => {
                let syn::Member::Named(name) = &of.member else {
                    return None;
                };
                Some(vec![Piece::Var(Var {
                    base: Some(name.to_string()),
                    ..Var::default()
                })])
            }
            syn::Expr::MethodCall(call) => {
                let same = [
                    "to_string",
                    "to_owned",
                    "as_str",
                    "as_ref",
                    "into",
                    "clone",
                    "parse",
                    "unwrap",
                    "expect",
                ];
                same.iter()
                    .any(|name| call.method == name)
                    .then(|| self.template(&call.receiver))
                    .flatten()
            }
            syn::Expr::Call(call) => {
                let syn::Expr::Path(function) = &*call.func else {
                    return None;
                };
                let name = &function.path.segments.last()?.ident;
                (name == "from" || name == "from_static")
                    .then(|| call.args.first())
                    .flatten()
                    .and_then(|given| self.template(given))
            }
            syn::Expr::Macro(of) if of.mac.path.is_ident("format") => {
                self.formatted(&expressions(of.mac.tokens.clone()))
            }
            _ => None,
        }
    }

    fn formatted(&self, parts: &[syn::Expr]) -> Option<Template> {
        let syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(text),
            ..
        }) = parts.first()?
        else {
            return None;
        };
        let mut positional = Vec::new();
        let mut named = Vec::new();
        for part in &parts[1..] {
            match part {
                syn::Expr::Assign(assign) => {
                    if let syn::Expr::Path(name) = &*assign.left {
                        named.push((name.path.get_ident()?.to_string(), &*assign.right));
                    }
                }
                other => positional.push(other),
            }
        }
        let mut positional = positional.into_iter();
        let template = text.value();
        let mut pieces = Vec::new();
        let mut fixed = String::new();
        let mut characters = template.chars().peekable();
        while let Some(character) = characters.next() {
            match character {
                '{' | '}' if characters.peek() == Some(&character) => {
                    characters.next();
                    fixed.push(character);
                }
                '{' => {
                    let inside: String = characters
                        .by_ref()
                        .take_while(|next| *next != '}')
                        .collect();
                    let name = inside.split(':').next().unwrap_or_default();
                    let filler = if name.is_empty() {
                        positional.next()
                    } else if let Ok(at) = name.parse::<usize>() {
                        parts.get(at + 1)
                    } else {
                        named
                            .iter()
                            .find(|(known, _)| known == name)
                            .map(|(_, filler)| *filler)
                    };
                    let piece = match filler {
                        Some(filler) => self.filled(filler),
                        None => self.captured(name),
                    };
                    if !fixed.is_empty() {
                        pieces.push(Piece::Text(std::mem::take(&mut fixed)));
                    }
                    pieces.push(piece);
                }
                other => fixed.push(other),
            }
        }
        if !fixed.is_empty() {
            pieces.push(Piece::Text(fixed));
        }
        Some(pieces)
    }

    fn filled(&self, filler: &syn::Expr) -> Piece {
        match bare(filler) {
            syn::Expr::Path(of) => {
                if let Some(last) = of.path.segments.last() {
                    if let Some(value) = self.constant(start(last.ident.span())) {
                        return Piece::Text(value);
                    }
                }
                match of.path.get_ident() {
                    Some(name) => Piece::Var(self.variable(&name.to_string())),
                    None => Piece::Var(Var::default()),
                }
            }
            syn::Expr::Field(of) => Piece::Var(Var {
                base: match &of.member {
                    syn::Member::Named(name) => Some(name.to_string()),
                    syn::Member::Unnamed(_) => None,
                },
                ..Var::default()
            }),
            _ => Piece::Var(Var::default()),
        }
    }

    fn argument(&self, expression: &syn::Expr) -> Argument {
        let word = match bare(expression) {
            syn::Expr::Path(of) => of.path.segments.last().map(|last| last.ident.to_string()),
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(text),
                ..
            }) => Some(text.value()),
            _ => None,
        };
        Argument {
            template: self.template(expression),
            word,
        }
    }

    fn site(
        &mut self,
        at: Position,
        arguments: Vec<Argument>,
        chain: Rc<Vec<(String, Argument)>>,
        qualifier: Vec<String>,
    ) {
        self.found.sites.push(Site {
            file: self.file.to_string(),
            at,
            function: self.function.clone(),
            in_loop: self.loops > 0,
            arguments,
            chain,
            qualifier,
        });
    }

    fn method(&mut self, call: &syn::ExprMethodCall) {
        let at = start(call.method.span());
        let given: Vec<&syn::Expr> = call.args.iter().collect();
        if self.axum && self.in_axum(at, Some("Router")) {
            match (call.method.to_string().as_str(), given.as_slice()) {
                ("route", [path, handlers]) => {
                    let path = self.fixed(path);
                    let handlers = self.method_router(handlers);
                    self.found.routes.push(Route {
                        file: self.file.to_string(),
                        at,
                        owner: self.owner.clone(),
                        path,
                        handlers,
                    });
                }
                ("nest", [prefix, router]) => {
                    let prefix = self.fixed(prefix);
                    self.include(at, prefix, router);
                    return;
                }
                ("merge", [router]) => {
                    self.include(at, Some(String::new()), router);
                    return;
                }
                _ => {}
            }
        }
        for argument in given {
            self.visit_expr(argument);
        }
    }

    fn fixed(&self, expression: &syn::Expr) -> Option<String> {
        match self.template(expression)?.as_slice() {
            [Piece::Text(text)] => Some(text.clone()),
            _ => None,
        }
    }

    fn include(&mut self, at: Position, prefix: Option<String>, router: &syn::Expr) {
        let mut root = bare(router);
        while let syn::Expr::MethodCall(call) = root {
            root = bare(&call.receiver);
        }
        let target = self.root_owner(root);
        let named = match (root, &target) {
            (syn::Expr::Call(call), Some(_)) => match &*call.func {
                syn::Expr::Path(function) => segments(&function.path),
                _ => Vec::new(),
            },
            _ => Vec::new(),
        };
        // Routes that the expression itself adds are served under the prefix too.
        let added = self.adds_routes(router);
        let kept = target.filter(|_| !added);
        let of_root = added.then(|| self.root_owner(root)).flatten();
        let target = kept.unwrap_or_else(|| {
            self.found.inline += 1;
            Owner::Inline(self.found.inline)
        });
        let holder = self.owner.clone();
        self.found.includes.push(Include {
            file: self.file.to_string(),
            at,
            holder,
            target: target.clone(),
            prefix,
            named,
        });
        if let Some(of_root) = of_root {
            self.found.includes.push(Include {
                file: self.file.to_string(),
                at,
                holder: target.clone(),
                target: of_root,
                prefix: Some(String::new()),
                named: Vec::new(),
            });
        }
        let outer = self.owner.clone();
        if matches!(target, Owner::Inline(_)) {
            self.owner = target;
        }
        self.visit_expr(router);
        self.owner = outer;
    }

    /// The owner of the routes of a router that a local or a function of the workspace gives.
    fn root_owner(&self, root: &syn::Expr) -> Option<Owner> {
        match root {
            syn::Expr::Call(call) => {
                let syn::Expr::Path(function) = &*call.func else {
                    return None;
                };
                let last = start(function.path.segments.last()?.ident.span());
                if self.in_axum(last, None) {
                    return None;
                }
                function_key(self.code, self.file, last).map(Owner::Function)
            }
            syn::Expr::Path(of) => of.path.get_ident().map(|name| Owner::Local {
                function: self.function.clone(),
                name: name.to_string(),
            }),
            _ => None,
        }
    }

    fn adds_routes(&self, router: &syn::Expr) -> bool {
        let mut chain = bare(router);
        while let syn::Expr::MethodCall(call) = chain {
            let adds = ["route", "nest", "merge"]
                .iter()
                .any(|name| call.method == name);
            if adds && self.in_axum(start(call.method.span()), Some("Router")) {
                return true;
            }
            chain = bare(&call.receiver);
        }
        false
    }

    fn method_router(&self, expression: &syn::Expr) -> Vec<Option<(Vec<String>, Handler)>> {
        match bare(expression) {
            syn::Expr::Call(call) => {
                let syn::Expr::Path(function) = &*call.func else {
                    return vec![None];
                };
                match function.path.segments.last() {
                    Some(last) if self.in_axum(start(last.ident.span()), None) => {
                        self.handled(&last.ident.to_string(), call.args.iter().collect())
                    }
                    _ => vec![None],
                }
            }
            syn::Expr::MethodCall(call) => {
                let mut found = self.method_router(&call.receiver);
                if self.in_axum(start(call.method.span()), Some("MethodRouter")) {
                    let name = call.method.to_string();
                    if name == "merge" {
                        found.extend(call.args.iter().flat_map(|of| self.method_router(of)));
                    } else {
                        found.extend(self.handled(&name, call.args.iter().collect()));
                    }
                }
                found
            }
            _ => vec![None],
        }
    }

    fn handled(
        &self,
        name: &str,
        arguments: Vec<&syn::Expr>,
    ) -> Vec<Option<(Vec<String>, Handler)>> {
        let (verbs, handler) = match (name, arguments.as_slice()) {
            ("on", [filter, handler]) => (filters(filter), *handler),
            (verb, [handler]) if VERBS.contains(&verb) => {
                (Some(vec![verb.to_uppercase()]), *handler)
            }
            _ => return Vec::new(),
        };
        let handler = match bare(handler) {
            syn::Expr::Path(of) => Some(Handler::Named(segments(&of.path))),
            syn::Expr::Closure(_) => Some(Handler::Closure),
            _ => None,
        };
        vec![verbs.zip(handler)]
    }

    fn body(&mut self, signature: &syn::Signature, body: &syn::Block) {
        let key = function_key(self.code, self.file, start(signature.ident.span()));
        let parameters = signature
            .inputs
            .iter()
            .filter_map(|input| match input {
                syn::FnArg::Typed(typed) => Some(match &*typed.pat {
                    syn::Pat::Ident(name) => Some(name.ident.to_string()),
                    _ => None,
                }),
                syn::FnArg::Receiver(_) => None,
            })
            .collect();
        let owner = key.clone().map_or(Owner::Free, Owner::Function);
        let function = std::mem::replace(&mut self.function, key);
        let parameters = std::mem::replace(&mut self.parameters, parameters);
        let owner = std::mem::replace(&mut self.owner, owner);
        let locals = std::mem::take(&mut self.locals);
        let loops = std::mem::take(&mut self.loops);
        self.visit_block(body);
        self.function = function;
        self.parameters = parameters;
        self.owner = owner;
        self.locals = locals;
        self.loops = loops;
    }

    fn owned_by(&mut self, name: &str, value: &syn::Expr) {
        let local = Owner::Local {
            function: self.function.clone(),
            name: name.to_string(),
        };
        let outer = std::mem::replace(&mut self.owner, local);
        self.visit_expr(value);
        self.owner = outer;
    }
}

/// The methods of a `MethodFilter`, such as `MethodFilter::GET.or(MethodFilter::POST)`.
fn filters(expression: &syn::Expr) -> Option<Vec<String>> {
    match bare(expression) {
        syn::Expr::Path(of) => {
            let name = of.path.segments.last()?.ident.to_string();
            name.chars()
                .all(|character| character.is_ascii_uppercase())
                .then(|| vec![name])
        }
        syn::Expr::MethodCall(call) if call.method == "or" => {
            let mut found = filters(&call.receiver)?;
            found.extend(filters(call.args.first()?)?);
            Some(found)
        }
        _ => None,
    }
}

impl<'ast> Visit<'ast> for Reader<'_> {
    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        self.body(&item.sig, &item.block);
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        self.body(&item.sig, &item.block);
    }

    fn visit_trait_item_fn(&mut self, item: &'ast syn::TraitItemFn) {
        if let Some(body) = &item.default {
            self.body(&item.sig, body);
        }
    }

    fn visit_block(&mut self, block: &'ast syn::Block) {
        let known = self.locals.len();
        visit::visit_block(self, block);
        self.locals.truncate(known);
    }

    fn visit_local(&mut self, local: &'ast syn::Local) {
        let pattern = match &local.pat {
            syn::Pat::Type(typed) => &*typed.pat,
            other => other,
        };
        let name = match pattern {
            syn::Pat::Ident(name) => Some(name.ident.to_string()),
            _ => None,
        };
        let Some(init) = &local.init else {
            self.locals.extend(name.map(|name| (name, None)));
            return;
        };
        match &name {
            Some(name) => self.owned_by(name, &init.expr),
            None => self.visit_expr(&init.expr),
        }
        if let Some((_, otherwise)) = &init.diverge {
            self.visit_expr(otherwise);
        }
        if let Some(name) = name {
            let value = self.template(&init.expr);
            self.locals.push((name, value));
        }
    }

    fn visit_expr_assign(&mut self, assign: &'ast syn::ExprAssign) {
        let name = match &*assign.left {
            syn::Expr::Path(of) => of.path.get_ident().map(ToString::to_string),
            _ => None,
        };
        match name {
            Some(name) => {
                self.owned_by(&name, &assign.right);
                if let Some(local) = self.locals.iter_mut().rev().find(|(one, _)| *one == name) {
                    local.1 = None;
                }
            }
            None => visit::visit_expr_assign(self, assign),
        }
    }

    fn visit_expr_for_loop(&mut self, looped: &'ast syn::ExprForLoop) {
        self.visit_expr(&looped.expr);
        self.loops += 1;
        self.visit_block(&looped.body);
        self.loops -= 1;
    }

    fn visit_expr_while(&mut self, looped: &'ast syn::ExprWhile) {
        self.loops += 1;
        visit::visit_expr_while(self, looped);
        self.loops -= 1;
    }

    fn visit_expr_loop(&mut self, looped: &'ast syn::ExprLoop) {
        self.loops += 1;
        visit::visit_expr_loop(self, looped);
        self.loops -= 1;
    }

    fn visit_macro(&mut self, used: &'ast syn::Macro) {
        for part in &expressions(used.tokens.clone()) {
            self.visit_expr(part);
        }
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let syn::Expr::Path(function) = &*call.func {
            if let Some(last) = function.path.segments.last() {
                let mut qualifier: Vec<String> = function
                    .path
                    .segments
                    .iter()
                    .map(|segment| segment.ident.to_string())
                    .collect();
                qualifier.pop();
                let arguments = call.args.iter().map(|one| self.argument(one)).collect();
                self.site(
                    start(last.ident.span()),
                    arguments,
                    Rc::default(),
                    qualifier,
                );
            }
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        let mut calls = vec![call];
        let mut base = &*call.receiver;
        while let syn::Expr::MethodCall(inner) = base {
            calls.push(inner);
            base = &inner.receiver;
        }
        calls.reverse();
        let arguments: Vec<Vec<Argument>> = calls
            .iter()
            .map(|call| call.args.iter().map(|one| self.argument(one)).collect())
            .collect();
        let chain: Rc<Vec<(String, Argument)>> = Rc::new(
            calls
                .iter()
                .zip(&arguments)
                .map(|(call, given)| {
                    let first = given.first().cloned().unwrap_or_default();
                    (call.method.to_string(), first)
                })
                .collect(),
        );
        self.visit_expr(base);
        for (call, arguments) in calls.into_iter().zip(arguments) {
            self.site(
                start(call.method.span()),
                arguments,
                chain.clone(),
                Vec::new(),
            );
            self.method(call);
        }
    }
}
