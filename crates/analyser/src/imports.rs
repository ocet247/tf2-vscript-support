use ::db::File;
use petgraph::{algo::tarjan_scc, graph::DiGraph};
use rustc_hash::{FxHashMap, FxHashSet};
use sq_3_parser::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, CallExpression, Expr, ExpressionWrapper, HasName, LiteralExpressionKind},
};

use crate::db::VScriptDatabase;

/// Salsa input holding every known script. Reverse lookups need to enumerate
/// files, and salsa has to know when that set changes.
#[salsa::input]
#[derive(Debug)]
pub struct Workspace {
    #[returns(ref)]
    pub files: Vec<File>,
}

/// Where an included script's symbols land, relative to the includer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IncludeScope {
    /// `IncludeScript("a")`, `(.., null)`, `(.., this)`: the includer's own scope.
    Inherit,
    /// `IncludeScript("a", getroottable())`.
    Root,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Import {
    pub file: File,
    pub scope: IncludeScope,
}

/// Same file twice: the later run overrides the earlier one, so move it to the end.
fn push(out: &mut Vec<Import>, mut new: Import) {
    if let Some(pos) = out.iter().position(|i| i.file == new.file) {
        let old = out.remove(pos);
        new.scope = compose(old.scope, new.scope);
    }
    out.push(new);
}

const fn compose(outer: IncludeScope, inner: IncludeScope) -> IncludeScope {
    if matches!(outer, IncludeScope::Root) || matches!(inner, IncludeScope::Root) {
        IncludeScope::Root
    } else {
        IncludeScope::Inherit
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Include {
    pub file: File,
    pub scope: IncludeScope,
    pub range: TextRange,
}

fn callee_name(call: &CallExpression) -> Option<String> {
    match call.callee()?.expression()? {
        Expr::Name(n) => Some(n.identifier()?.text().to_owned()),
        Expr::RootAccess(r) => Some(r.name()?.identifier()?.text().to_owned()),
        _ => None,
    }
}

/// Includes inside function bodies don't run at load time, so they can't
/// affect what later siblings see. The analyser's typed path still handles them.
fn in_deferred_code(node: &SyntaxNode) -> bool {
    node.ancestors().skip(1).any(|n| {
        let k = n.kind();
        ast::FunctionExpression::can_cast(k)
            || ast::LambdaExpression::can_cast(k)
            || ast::FunctionStatement::can_cast(k)
            || ast::LocalFunctionDeclaration::can_cast(k)
            || ast::Method::can_cast(k)
            || ast::Constructor::can_cast(k)
    })
}

/// `None` = target we can't resolve syntactically (left to the analyser).
fn classify_scope(arg: Option<Expr>, is_do: bool) -> Option<IncludeScope> {
    match arg {
        None if is_do => None,
        None | Some(Expr::This(_)) => Some(IncludeScope::Inherit),
        Some(Expr::Literal(l)) if matches!(l.token(), Some((LiteralExpressionKind::Null, _))) => {
            Some(IncludeScope::Inherit)
        }
        Some(Expr::Call(c))
            if callee_name(&c).as_deref() == Some("getroottable")
                && c.arguments().next().is_none() =>
        {
            Some(IncludeScope::Root)
        }
        Some(_) => None,
    }
}

/// Target of `IncludeScript("x", ...)` / `DoIncludeScript("x", ...)`, if the path is a literal.
fn literal_target(db: &dyn VScriptDatabase, call: &CallExpression) -> Option<File> {
    if !matches!(
        callee_name(call).as_deref(),
        Some("IncludeScript" | "DoIncludeScript")
    ) {
        return None;
    }

    let Expr::Literal(lit) = call.arguments().next()? else {
        return None;
    };
    let (kind, token) = lit.token()?;
    let raw = token.text();
    let text = match kind {
        LiteralExpressionKind::String => {
            let s = raw.strip_prefix('"').unwrap_or(raw);
            s.strip_suffix('"').unwrap_or(s).to_owned()
        }
        LiteralExpressionKind::VerbatimString => {
            let s = raw.strip_prefix("@\"").unwrap_or(raw);
            s.strip_suffix('"').unwrap_or(s).replace("\"\"", "\\\"")
        }
        _ => return None,
    };

    db.get_script(&text).ok()
}

/// Every literal include in `file`, including ones inside function bodies.
/// A superset of what actually runs; only used to rule out cycles.
#[salsa::tracked(returns(ref))]
pub fn literal_includes(db: &dyn VScriptDatabase, file: File) -> Vec<File> {
    crate::parse(db, file)
        .source_file()
        .syntax()
        .descendants()
        .filter_map(CallExpression::cast)
        .filter_map(|call| literal_target(db, &call))
        .collect()
}

/// Every file reachable from `file` through literal includes. Never calls `analysis`.
#[salsa::tracked(returns(ref))]
pub fn include_reach(db: &dyn VScriptDatabase, file: File) -> FxHashSet<File> {
    let mut seen = FxHashSet::default();
    let mut stack = literal_includes(db, file).clone();
    while let Some(next) = stack.pop() {
        if seen.insert(next) {
            stack.extend(literal_includes(db, next).iter().copied());
        }
    }
    seen
}

/// Would `from` importing `to` make `analysis(from)` depend on itself?
pub fn would_cycle(db: &dyn VScriptDatabase, from: File, to: File) -> bool {
    from == to || include_reach(db, to).contains(&from)
}

#[salsa::tracked(returns(ref))]
pub fn direct_includes(db: &dyn VScriptDatabase, file: File) -> Vec<Include> {
    let parse = crate::parse(db, file);
    let root = parse.source_file();
    let mut out = Vec::new();

    for call in root.syntax().descendants().filter_map(CallExpression::cast) {
        if in_deferred_code(call.syntax()) {
            continue;
        }
        let is_do = match callee_name(&call).as_deref() {
            Some("IncludeScript") => false,
            Some("DoIncludeScript") => true,
            _ => continue,
        };

        let mut args = call.arguments();
        let Some(Expr::Literal(lit)) = args.next() else {
            continue;
        };
        let Some((kind, token)) = lit.token() else {
            continue;
        };

        let raw = token.text();
        let text = match kind {
            LiteralExpressionKind::String => {
                let s = raw.strip_prefix('"').unwrap_or(raw);
                s.strip_suffix('"').unwrap_or(s).to_owned()
            }
            LiteralExpressionKind::VerbatimString => {
                let s = raw.strip_prefix("@\"").unwrap_or(raw);
                s.strip_suffix('"').unwrap_or(s).replace("\"\"", "\\\"")
            }
            _ => continue,
        };

        let Ok(target) = db.get_script(&text) else {
            continue;
        };
        let Some(scope) = classify_scope(args.next(), is_do) else {
            continue;
        };

        out.push(Include {
            file: target,
            scope,
            range: lit.syntax().text_range(),
        });
    }

    out
}

/// `file` and everything it transitively includes, dependencies first.
fn closure(
    db: &dyn VScriptDatabase,
    file: File,
    scope: IncludeScope,
    stack: &mut Vec<File>,
    out: &mut Vec<Import>,
) {
    stack.push(file);
    for inc in direct_includes(db, file) {
        if !stack.contains(&inc.file) {
            closure(db, inc.file, compose(scope, inc.scope), stack, out);
        }
    }
    stack.pop();
    push(out, Import { file, scope });
}

pub fn closure_of(db: &dyn VScriptDatabase, file: File) -> Vec<File> {
    let mut out = Vec::new();
    closure(db, file, IncludeScope::Inherit, &mut Vec::new(), &mut out);
    out.into_iter().map(|i| i.file).collect()
}

#[salsa::tracked(returns(ref))]
pub fn reverse_index(db: &dyn VScriptDatabase) -> FxHashMap<File, Vec<(File, usize)>> {
    let mut map: FxHashMap<File, Vec<(File, usize)>> = FxHashMap::default();
    for &f in db.workspace().files(db) {
        for (i, inc) in direct_includes(db, f).iter().enumerate() {
            map.entry(inc.file).or_default().push((f, i));
        }
    }
    map
}

fn context(db: &dyn VScriptDatabase, node: File, visiting: &mut Vec<File>) -> Vec<Import> {
    let mut out = Vec::new();
    if visiting.contains(&node) {
        return out;
    }
    visiting.push(node);

    for &(parent, idx) in reverse_index(db).get(&node).into_iter().flatten() {
        let sibs = direct_includes(db, parent);
        let via = sibs[idx].scope;
        let keep = |i: &Import| via == IncludeScope::Inherit || i.scope == IncludeScope::Root;

        for i in context(db, parent, visiting).into_iter().filter(keep) {
            push(&mut out, i);
        }
        for sib in &sibs[..idx] {
            let mut tmp = Vec::new();
            closure(db, sib.file, sib.scope, &mut vec![parent], &mut tmp);
            for i in tmp.into_iter().filter(keep) {
                push(&mut out, i);
            }
        }
    }

    visiting.pop();
    out
}

#[salsa::tracked(returns(ref))]
pub fn raw_imports(db: &dyn VScriptDatabase, file: File) -> Vec<Import> {
    let mut out = Vec::new();
    for i in context(db, file, &mut Vec::new()) {
        push(&mut out, i);
    }
    for inc in direct_includes(db, file) {
        if !closure_of(db, inc.file).contains(&file) {
            closure(db, inc.file, inc.scope, &mut vec![file], &mut out);
        }
    }
    out.retain(|i| i.file != file && !closure_of(db, i.file).contains(&file));
    out
}

#[salsa::tracked(returns(ref))]
pub fn cycle_groups(db: &dyn VScriptDatabase) -> FxHashMap<File, usize> {
    let files = db.workspace().files(db);
    let mut g = DiGraph::<File, ()>::new();
    let ix: FxHashMap<File, _> = files.iter().map(|&f| (f, g.add_node(f))).collect();
    for &f in files {
        for i in raw_imports(db, f) {
            if let Some(&t) = ix.get(&i.file) {
                g.add_edge(ix[&f], t, ());
            }
        }
    }

    let mut out = FxHashMap::default();
    for (n, comp) in tarjan_scc(&g).into_iter().enumerate() {
        if comp.len() > 1 {
            for node in comp {
                out.insert(g[node], n);
            }
        }
    }
    out
}

/// Implicit std libs for `file`, root-scoped. Each lib sees only the libs before it.
fn std_libs(db: &dyn VScriptDatabase, file: File) -> Vec<Import> {
    if Some(file) == db.builtins_lib() {
        return Vec::new();
    }

    let (squirrel, vscript, folded) = (db.squirrel_lib(), db.vscript_lib(), db.folded_lib());
    let mut libs = Vec::new();

    if let Some(l) = squirrel
        && l != file
    {
        libs.push(l);
    }
    if let Some(l) = vscript
        && l != file
        && Some(file) != squirrel
    {
        libs.push(l);
    }
    // Include by default for now
    if let Some(l) = folded
        && l != file
        && Some(file) != squirrel
        && Some(file) != vscript
    {
        libs.push(l);
    }

    libs.into_iter()
        .map(|file| Import {
            file,
            scope: IncludeScope::Root,
        })
        .collect()
}

#[salsa::tracked(returns(ref))]
pub fn import_list(db: &dyn VScriptDatabase, file: File) -> Vec<Import> {
    let groups = cycle_groups(db);
    let raw = raw_imports(db, file);

    let user: Vec<Import> = match groups.get(&file) {
        None => raw.clone(),
        Some(&mine) => {
            let files = db.workspace().files(db);
            let rank = |f: File| files.iter().position(|&x| x == f).unwrap_or(usize::MAX);
            raw.iter()
                .copied()
                .filter(|i| groups.get(&i.file) != Some(&mine) || rank(i.file) < rank(file))
                .collect()
        }
    };

    // Libs go first so user code overrides them. If the user also includes a lib
    // explicitly, drop that entry: `push` semantics would otherwise move the lib
    // after earlier user imports and let it shadow them.
    let libs = std_libs(db, file);
    let mut out = libs.clone();
    out.extend(
        user.into_iter()
            .filter(|i| !libs.iter().any(|l| l.file == i.file)),
    );
    out
}

#[salsa::tracked(returns(ref))]
pub fn dependents_index(db: &dyn VScriptDatabase) -> FxHashMap<File, Vec<File>> {
    let mut map: FxHashMap<File, Vec<File>> = FxHashMap::default();
    for &f in db.workspace().files(db) {
        for i in import_list(db, f) {
            map.entry(i.file).or_default().push(f);
        }
    }
    map
}

pub fn dependents(db: &dyn VScriptDatabase, file: File) -> Vec<File> {
    dependents_index(db).get(&file).cloned().unwrap_or_default()
}
