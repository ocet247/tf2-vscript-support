use ::db::File;
use rustc_hash::{FxHashMap, FxHashSet};
use sq_3_parser::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, CallExpression, Expr, ExpressionWrapper, HasName, LiteralExpressionKind},
};

use crate::db::VScriptDatabase;

/// Salsa input holding every known script. Reverse lookups need to enumerate
/// files, and salsa has to know when that set changes.
#[salsa::input]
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

/// target -> [(includer, index into includer's `direct_includes`)], ordered by `ws`.
#[salsa::tracked(returns(ref))]
pub fn reverse_index(
    db: &dyn VScriptDatabase,
    ws: Workspace,
) -> FxHashMap<File, Vec<(File, usize)>> {
    let mut map: FxHashMap<File, Vec<(File, usize)>> = FxHashMap::default();
    for &f in ws.files(db) {
        for (i, inc) in direct_includes(db, f).iter().enumerate() {
            map.entry(inc.file).or_default().push((f, i));
        }
    }
    map
}

/// `file` and everything it transitively includes, dependencies first.
fn closure(
    db: &dyn VScriptDatabase,
    file: File,
    scope: IncludeScope,
    seen: &mut FxHashSet<File>,
    out: &mut Vec<(IncludeScope, File)>,
) {
    if !seen.insert(file) {
        return;
    }
    for inc in direct_includes(db, file) {
        closure(db, inc.file, compose(scope, inc.scope), seen, out);
    }
    out.push((scope, file));
}

/// Files in `file`'s own include tree (including itself).
pub fn closure_of(db: &dyn VScriptDatabase, file: File) -> Vec<File> {
    let mut out = Vec::new();
    closure(
        db,
        file,
        IncludeScope::Inherit,
        &mut FxHashSet::default(),
        &mut out,
    );
    out.into_iter().map(|(_, f)| f).collect()
}

/// What already ran in `node`'s scope before `node`, for every includer.
fn prelude(
    db: &dyn VScriptDatabase,
    ws: Workspace,
    node: File,
    visiting: &mut FxHashSet<File>,
) -> Vec<(IncludeScope, File)> {
    let mut out = Vec::new();
    if !visiting.insert(node) {
        return out;
    }

    for &(parent, idx) in reverse_index(db, ws).get(&node).into_iter().flatten() {
        let siblings = direct_includes(db, parent);
        let via = siblings[idx].scope;
        // If we're included into the root, only root-scoped things are guaranteed
        // to be in our scope; otherwise we share the parent's scope.
        let keep = |s: IncludeScope| via == IncludeScope::Inherit || s == IncludeScope::Root;

        out.extend(
            prelude(db, ws, parent, visiting)
                .into_iter()
                .filter(|(s, _)| keep(*s)),
        );

        for sib in &siblings[..idx] {
            let mut tmp = Vec::new();
            closure(db, sib.file, sib.scope, &mut FxHashSet::default(), &mut tmp);
            out.extend(tmp.into_iter().filter(|(s, _)| keep(*s)));
        }
    }

    visiting.remove(&node);
    out
}

/// Every file whose members `file` can see (excluding the std libs, which the
/// analyser adds itself), in execution order, deduplicated.
#[salsa::tracked(returns(ref))]
pub fn import_list(
    db: &dyn VScriptDatabase,
    ws: Workspace,
    file: File,
) -> Vec<(IncludeScope, File)> {
    let mut seen = FxHashSet::default();
    seen.insert(file);
    let mut out = Vec::new();

    for (s, f) in prelude(db, ws, file, &mut FxHashSet::default()) {
        if seen.insert(f) {
            out.push((s, f));
        }
    }
    for inc in direct_includes(db, file) {
        closure(db, inc.file, inc.scope, &mut seen, &mut out);
    }

    // Drop anything that itself includes `file`: that would make
    // analysis(file) <-> analysis(f) cyclic.
    out.retain(|&(_, f)| !closure_of(db, f).contains(&file) || f == file);
    out
}

#[salsa::tracked(returns(ref))]
pub fn dependents_index(db: &dyn VScriptDatabase, ws: Workspace) -> FxHashMap<File, Vec<File>> {
    let mut map: FxHashMap<File, Vec<File>> = FxHashMap::default();
    for &f in ws.files(db) {
        for &(_, dep) in import_list(db, ws, f) {
            map.entry(dep).or_default().push(f);
        }
    }
    map
}

/// Files that see `file`'s members: re-check these when `file` changes.
pub fn dependents(db: &dyn VScriptDatabase, ws: Workspace, file: File) -> Vec<File> {
    dependents_index(db, ws)
        .get(&file)
        .cloned()
        .unwrap_or_default()
}
