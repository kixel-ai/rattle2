//! Where a value comes from whose type has no name: an `impl Trait` that a function returns, or an iterator that a
//! parameter becomes. Rattle says where such a value is lost, but the bound belongs in a signature.

use super::{add_to, around, has_drop, linear, parameters};
use crate::edit::Edit;
use crate::layout;
use crate::view::{Source, View};
use ra_ap_syntax::ast::{
    self, AstNode, HasArgList, HasGenericArgs, HasGenericParams, HasName, HasTypeBounds,
};
use ra_ap_syntax::{SyntaxKind, SyntaxNode};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// A function of the crate.
struct Function {
    name: String,
    file: PathBuf,
    /// If it returns an `impl Trait`, what gives that the bound, or why there is nothing to add.
    edit: Option<Result<Edit, &'static str>>,
}

/// The functions that a call may be about.
#[derive(Default)]
pub struct Functions {
    own: Vec<Function>,
    /// The names of those in the crates that it uses.
    others: BTreeSet<String>,
}

impl Functions {
    pub fn add(&mut self, source: &Source, file: &Path) {
        for view in &source.views {
            for function in view.nodes().filter_map(ast::Fn::cast) {
                self.own.extend(function.name().map(|it| Function {
                    name: it.text().to_string(),
                    file: file.to_owned(),
                    edit: returned(view, &function),
                }));
            }
        }
    }

    /// Adds what a file of another crate has. That may have contracts, which don't parse as Rust.
    pub fn add_other(&mut self, text: &str) {
        let words: Vec<_> = text
            .split(|it: char| !it.is_alphanumeric() && it != '_')
            .filter(|it| !it.is_empty())
            .collect();
        let names = words.windows(2).filter(|it| it[0] == "fn");
        self.others.extend(names.map(|it| it[1].to_owned()));
    }

    /// The bound for what the function of this name returns, or `None` if the crate has none that returns an
    /// `impl Trait`. Neither Rattle nor we say where the function is, so the name has to be the only one. If Rattle says
    /// that it returns an `impl Trait`, others don't count.
    pub fn bound(&self, name: &str, returns_impl: bool) -> Result<Option<(PathBuf, Edit)>, String> {
        let named = self.own.iter().filter(|it| it.name == name);
        let (returning, plain): (Vec<_>, Vec<_>) = named.partition(|it| it.edit.is_some());
        let Some((Some(edit), file)) = returning.first().map(|it| (&it.edit, &it.file)) else {
            return Ok(None);
        };
        if self.others.contains(name) {
            return Err(format!("a crate that it uses has a function `{name}` too"));
        }
        if returning.len() > 1 || !returns_impl && !plain.is_empty() {
            return Err(format!("it has more than one function `{name}`"));
        }
        match edit {
            Ok(edit) => Ok(Some((file.clone(), edit.clone()))),
            Err(why) => Err(format!("it may be what `{name}` returns, but {why}")),
        }
    }
}

fn returned(view: &View, function: &ast::Fn) -> Option<Result<Edit, &'static str>> {
    // One in another's arguments isn't the value itself.
    let is_outer = |it: &ast::ImplTraitType| {
        let mut above = it.syntax().ancestors().skip(1);
        !above.any(|it| it.kind() == SyntaxKind::IMPL_TRAIT_TYPE)
    };
    let ty = function.ret_type()?.ty()?;
    let traits = ty
        .syntax()
        .descendants()
        .filter_map(ast::ImplTraitType::cast);
    let traits: Vec<_> = traits.filter(is_outer).collect();
    match traits.as_slice() {
        [] => None,
        [one] if has_drop(one.type_bound_list()) => Some(Err("it has the bound")),
        [one] => Some(
            one.type_bound_list()
                .and_then(|it| add_to(view, &it))
                .ok_or("it has no bounds"),
        ),
        _ => Some(Err("it returns more than one `impl Trait`")),
    }
}

fn last_segment(bound: &ast::TypeBound) -> Option<ast::PathSegment> {
    match bound.ty()? {
        ast::Type::PathType(ty) => ty.path()?.segment(),
        _ => None,
    }
}

/// The bound for the trait of this name in a list.
fn bound_for(list: Option<ast::TypeBoundList>, name: &str) -> Option<ast::PathSegment> {
    let segments = list?.bounds().filter_map(|it| last_segment(&it));
    segments
        .into_iter()
        .find(|it| it.name_ref().is_some_and(|it| it.text() == name))
}

/// `Trait<NAME: Drop>`, unless it has that bound, or says which type `NAME` is.
fn in_arguments(view: &View, segment: &ast::PathSegment, name: &str) -> Option<Edit> {
    let last = segment
        .generic_arg_list()
        .and_then(|it| it.generic_args().last());
    let Some(last) = last else {
        let end = view.range_of(segment.name_ref()?.syntax())?.end;
        return Some(Edit::insert(end, format!("<{name}: Drop>")));
    };
    match given(segment, name) {
        Some(it) if has_drop(it.type_bound_list()) => None,
        Some(it) => add_to(view, &it.type_bound_list()?),
        None => Some(Edit::insert(
            view.range_of(last.syntax())?.end,
            format!(", {name}: Drop"),
        )),
    }
}

/// What a bound's arguments say of an associated type.
fn given(segment: &ast::PathSegment, name: &str) -> Option<ast::AssocTypeArg> {
    let arguments = segment.generic_arg_list()?.generic_args();
    arguments
        .into_iter()
        .filter_map(|it| match it {
            ast::GenericArg::AssocTypeArg(it) => Some(it),
            _ => None,
        })
        .find(|it| it.name_ref().is_some_and(|it| it.text() == name))
}

/// `where PARAMETER::NAME: Drop`, on the function or the impl that has the parameter.
pub fn associated(
    view: &View,
    nodes: &[SyntaxNode],
    parameter: &str,
    name: &str,
) -> Result<Edit, String> {
    let ty = format!("{parameter}::{name}");
    let owner = parameters(nodes)
        .into_iter()
        .find(|it| it.1.name().is_some_and(|it| it.text() == parameter))
        .ok_or_else(|| format!("`{parameter}` is no type parameter there"))?
        .0;
    let clause = owner.where_clause();
    let predicates: Vec<_> = clause.iter().flat_map(|it| it.predicates()).collect();
    let own = predicates
        .iter()
        .filter(|it| it.ty().is_some_and(|it| it.syntax().text() == ty.as_str()));
    if own.clone().any(|it| has_drop(it.type_bound_list())) {
        return Err(format!("`{ty}` has the bound"));
    }
    let after = |node: Option<&SyntaxNode>, text: String| {
        let end = node.and_then(|it| view.range_of(it))?.end;
        Some(Edit::insert(end, text))
    };
    let edit = if let Some(list) = own.into_iter().find_map(|it| it.type_bound_list()) {
        add_to(view, &list)
    } else if let Some(last) = predicates.last() {
        after(Some(last.syntax()), format!(", {ty}: Drop"))
    } else if let Some(clause) = clause {
        after(Some(clause.syntax()), format!(" {ty}: Drop"))
    } else {
        let node = owner.syntax();
        let end = if let Some(it) = ast::Fn::cast(node.clone()) {
            let result = it.ret_type().map(|it| it.syntax().clone());
            result.or_else(|| Some(it.param_list()?.syntax().clone()))
        } else {
            ast::Impl::cast(node.clone())
                .and_then(|it| it.self_ty())
                .map(|it| it.syntax().clone())
        };
        after(end.as_ref(), format!(" where {ty}: Drop"))
    };
    edit.ok_or_else(|| format!("`{ty}` needs the bound on a function or an impl"))
}

/// The bound for an argument's `impl TRAIT`, or for its associated type, which Rattle writes `impl-TRAIT::NAME`.
pub fn of_argument(
    view: &View,
    nodes: &[SyntaxNode],
    of: &str,
    name: Option<&str>,
) -> Result<Edit, String> {
    let function = nodes.iter().find_map(|it| ast::Fn::cast(it.clone()));
    let parameters = function
        .and_then(|it| it.param_list())
        .into_iter()
        .flat_map(|it| it.params());
    let mut edits = Vec::new();
    for ty in parameters.filter_map(|it| it.ty()) {
        for it in ty
            .syntax()
            .descendants()
            .filter_map(ast::ImplTraitType::cast)
        {
            let list = it.type_bound_list();
            let Some(segment) = bound_for(list.clone(), of) else {
                continue;
            };
            edits.extend(match name {
                Some(name) => in_arguments(view, &segment, name),
                None if has_drop(list.clone()) => None,
                None => list.and_then(|it| add_to(view, &it)),
            });
        }
    }
    match edits.as_slice() {
        [one] => Ok(one.clone()),
        [] => Err(format!("no argument is an `impl {of}` that lacks it")),
        _ => Err(format!("it may be about any `impl {of}` there")),
    }
}

/// What a value is, whose type has no name.
enum Origin {
    /// The iterator that a parameter of the function is or becomes.
    Parameter(String),
    /// What a function of this name returns.
    Returned(String),
}

/// The methods of an iterator that keep it in the one that they give.
const ADAPTERS: [&str; 18] = [
    "chain",
    "cloned",
    "copied",
    "enumerate",
    "filter",
    "filter_map",
    "flat_map",
    "fuse",
    "inspect",
    "into_iter",
    "map",
    "map_while",
    "peekable",
    "rev",
    "skip",
    "step_by",
    "take",
    "zip",
];

/// The origin of the value of `expr`, which an iterator's methods don't change.
fn origin(expr: &ast::Expr) -> Option<Origin> {
    match expr {
        ast::Expr::ParenExpr(it) => origin(&it.expr()?),
        ast::Expr::PathExpr(it) => {
            let name = it.path()?.as_single_name_ref()?;
            Some(Origin::Parameter(name.text().to_string()))
        }
        ast::Expr::MethodCallExpr(it) => {
            let name = it.name_ref()?.text().to_string();
            if ADAPTERS.contains(&name.as_str()) {
                return origin(&it.receiver()?);
            }
            Some(Origin::Returned(name))
        }
        ast::Expr::CallExpr(it) => {
            it.arg_list()?;
            let ast::Expr::PathExpr(function) = it.expr()? else {
                return None;
            };
            let path = function.path()?;
            let first = path.first_segment()?.name_ref()?;
            if matches!(first.text(), "std" | "core" | "alloc") {
                return None;
            }
            let name = path.segment()?.name_ref()?;
            Some(Origin::Returned(name.text().to_string()))
        }
        _ => None,
    }
}

/// The bound for a parameter that is an iterator or becomes one. It gives `None` if its type isn't generic.
fn of_parameter(view: &View, nodes: &[SyntaxNode], name: &str) -> Result<Option<Edit>, String> {
    let Some(function) = nodes.iter().find_map(|it| ast::Fn::cast(it.clone())) else {
        return Ok(None);
    };
    let is_it = |it: &ast::IdentPat| it.name().is_some_and(|it| it.text() == name);
    let patterns = function
        .syntax()
        .descendants()
        .filter_map(ast::IdentPat::cast);
    if patterns.filter(is_it).count() > 1 {
        return Err(format!("`{name}` is more than one variable"));
    }
    let ty = function
        .param_list()
        .into_iter()
        .flat_map(|it| it.params())
        .find(|it| matches!(it.pat(), Some(ast::Pat::IdentPat(it)) if is_it(&it)))
        .and_then(|it| it.ty());
    match ty {
        Some(ast::Type::ImplTraitType(ty)) => {
            let list = ty.type_bound_list();
            Ok(match bound_for(list.clone(), "IntoIterator") {
                Some(it) => in_arguments(view, &it, "IntoIter"),
                None if has_drop(list.clone()) => None,
                None => list.and_then(|it| add_to(view, &it)),
            })
        }
        Some(ast::Type::PathType(ty)) => {
            let Some(ty) = ty.path().and_then(|it| it.as_single_name_ref()) else {
                return Ok(None);
            };
            let ty = ty.text().to_string();
            let Some((owner, parameter)) = parameters(nodes)
                .into_iter()
                .find(|it| it.1.name().is_some_and(|it| it.text() == ty.as_str()))
            else {
                return Ok(None);
            };
            let predicates = owner
                .where_clause()
                .into_iter()
                .flat_map(|it| it.predicates());
            let lists = predicates
                .filter(|it| it.ty().is_some_and(|it| it.syntax().text() == ty.as_str()))
                .map(|it| it.type_bound_list())
                .chain([parameter.type_bound_list()]);
            let segments = lists.filter_map(|it| bound_for(it, "IntoIterator"));
            let Some(segment) = segments.into_iter().next() else {
                let all = linear(view, nodes);
                return Ok(all.into_iter().find(|it| it.0 == ty).map(|it| it.1));
            };
            if given(&segment, "IntoIter").is_some() {
                return Ok(in_arguments(view, &segment, "IntoIter"));
            }
            associated(view, nodes, &ty, "IntoIter").map(Some)
        }
        _ => Ok(None),
    }
}

/// The bounds for a value that is lost: `position` is where it is, and `end` where it is lost. There are none if we
/// don't know the value's origin.
pub fn bounds(
    view: &View,
    file: &Path,
    position: usize,
    end: usize,
    functions: &Functions,
) -> Result<Vec<(PathBuf, Edit)>, String> {
    let nodes = around(view, position);
    let starts = |it: &&SyntaxNode| view.range_of(it).is_some_and(|it| it.start == position);
    let find = |origin: Origin, nodes: &[SyntaxNode]| match origin {
        Origin::Parameter(name) => {
            of_parameter(view, nodes, &name).map(|it| it.map(|it| (file.to_owned(), it)))
        }
        Origin::Returned(name) => functions.bound(&name, false),
    };

    let mut bounds = Vec::new();
    // Rattle gives it the place after its comments, at its first attribute.
    let is_place = |it: &SyntaxNode| {
        let mut parts = it.children_with_tokens();
        let first = parts.find(|it| !layout::is_comment(it) && !layout::is_space(it));
        let place = first.and_then(|it| view.range(it.text_range()));
        place.is_some_and(|it| it.start == position)
    };
    if nodes
        .iter()
        .any(|it| it.kind() == SyntaxKind::FN && is_place(it))
    {
        // Rattle gives a loop's iterator the function's place. Each loop around the end loses its own.
        let nodes = around(view, end);
        let inside = nodes.iter().take_while(|it| it.kind() != SyntaxKind::FN);
        for it in inside.filter_map(|it| ast::ForExpr::cast(it.clone())) {
            if let Some(origin) = it.iterable().and_then(|it| origin(&it)) {
                bounds.extend(find(origin, &nodes)?);
            }
        }
        return Ok(bounds);
    }

    let has = |it: &ast::Pat| {
        let range = view.range_of(it.syntax());
        range.is_some_and(|it| it.contains(&position))
    };
    let variable = nodes
        .iter()
        .filter_map(|it| ast::LetStmt::cast(it.clone()))
        .find(|it| it.pat().is_some_and(|it| has(&it)));
    if let Some(variable) = variable {
        // A part of a value has another type.
        let is_whole = matches!(variable.pat(), Some(ast::Pat::IdentPat(_)));
        let value = variable.initializer().filter(|_| is_whole);
        if let Some(origin) = value.and_then(|it| origin(&it)) {
            bounds.extend(find(origin, &nodes)?);
        }
        return Ok(bounds);
    }
    // All of the calls `a.b().c()` start at the same place.
    for it in nodes.iter().filter(starts) {
        if let Some(it @ Origin::Returned(_)) =
            ast::Expr::cast(it.clone()).and_then(|it| origin(&it))
        {
            bounds.extend(find(it, &nodes)?);
        }
    }
    bounds.dedup();
    if bounds.len() > 1 {
        return Err("it may be what any of the calls there returns".to_owned());
    }
    Ok(bounds)
}
