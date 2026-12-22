//! A type parameter is linear unless it has the bound `Drop`. Rattle names each value that this loses, and we give the
//! bound to the parameters in that value's type.

use crate::edit::Edit;
use crate::log::{self, Problem};
use crate::view::{Source, View};
use crate::{Outcome, files};
use ra_ap_syntax::ast::{self, AstNode, HasGenericParams, HasName, HasTypeBounds};
use ra_ap_syntax::{SyntaxKind, SyntaxNode};
use std::path::Path;

const MISSING: &str = " doesn't implement `Drop`";

/// Whether an error is one of ours.
fn is_about_drop(problem: &Problem) -> bool {
    problem.message.contains(MISSING) || problem.message.contains("a value that can't be dropped")
}

/// The nodes around a position, the innermost first.
fn around(view: &View, position: usize) -> Vec<SyntaxNode> {
    let has = |it: &SyntaxNode| view.range_of(it).is_some_and(|it| it.contains(&position));
    let mut nodes: Vec<_> = view.nodes().filter(has).collect();
    nodes.reverse();
    nodes
}

fn has_drop(bounds: Option<ast::TypeBoundList>) -> bool {
    let is_drop =
        |it: ast::TypeBound| matches!(it.syntax().text().to_string().as_str(), "Drop" | "Copy");
    bounds.is_some_and(|it| it.bounds().any(is_drop))
}

/// Puts the bound before the first lifetime, or else at the end.
fn add_to(view: &View, list: &ast::TypeBoundList) -> Option<Edit> {
    if let Some(lifetime) = list
        .bounds()
        .find(|it| it.syntax().text().to_string().starts_with('\''))
    {
        return Some(Edit::insert(
            view.range_of(lifetime.syntax())?.start,
            "Drop + ",
        ));
    }
    Some(Edit::insert(
        view.range_of(list.bounds().last()?.syntax())?.end,
        " + Drop",
    ))
}

/// The type parameters that lack the bound, by name. The innermost item's are first.
fn linear(view: &View, nodes: &[SyntaxNode]) -> Vec<(String, Edit)> {
    let mut all: Vec<(String, Edit)> = Vec::new();
    for generics in nodes
        .iter()
        .filter_map(|it| ast::AnyHasGenericParams::cast(it.clone()))
    {
        for parameter in generics
            .generic_param_list()
            .into_iter()
            .flat_map(|it| it.generic_params())
        {
            let ast::GenericParam::TypeParam(parameter) = parameter else {
                continue;
            };
            let Some(name) = parameter.name() else {
                continue;
            };
            let text = name.text().to_string();
            let clauses = generics
                .where_clause()
                .into_iter()
                .flat_map(|it| it.predicates());
            let clauses = clauses.filter(|it| {
                it.ty()
                    .is_some_and(|it| it.syntax().text() == text.as_str())
            });
            if has_drop(parameter.type_bound_list())
                || clauses.into_iter().any(|it| has_drop(it.type_bound_list()))
            {
                continue;
            }
            let edit = match parameter
                .type_bound_list()
                .filter(|it| it.bounds().next().is_some())
            {
                Some(list) => add_to(view, &list),
                None => view
                    .range_of(name.syntax())
                    .map(|it| Edit::insert(it.end, ": Drop")),
            };
            all.extend(edit.map(|it| (text, it)));
        }
        // What is in an item can't use the parameters of a function around it.
        let is_member = |it: SyntaxNode| it.kind() == SyntaxKind::ASSOC_ITEM_LIST;
        if !generics.syntax().parent().is_some_and(is_member) {
            break;
        }
    }
    all
}

fn names_in(ty: &SyntaxNode) -> Vec<String> {
    let paths = ty
        .descendants()
        .filter_map(ast::Path::cast)
        .filter_map(|it| it.first_segment()?.name_ref());
    paths.map(|it| it.text().to_string()).collect()
}

/// `impl Trait` in a parameter's type.
fn impl_traits(view: &View, ty: &SyntaxNode) -> Vec<Edit> {
    let lists = ty
        .descendants()
        .filter_map(ast::ImplTraitType::cast)
        .filter_map(|it| it.type_bound_list());
    lists
        .filter(|it| !has_drop(Some(it.clone())))
        .filter_map(|it| add_to(view, &it))
        .collect()
}

fn fix(view: &View, position: usize, problem: &Problem) -> Result<Vec<Edit>, String> {
    let nodes = around(view, position);
    let linear = linear(view, &nodes);
    let of = |names: &[String]| -> Vec<Edit> {
        linear
            .iter()
            .filter(|it| names.contains(&it.0))
            .map(|it| it.1.clone())
            .collect()
    };

    // `W<T>` doesn't implement `Drop`, since `T` doesn't implement `Drop`
    if let Some((before, _)) = problem.message.rsplit_once(MISSING) {
        let name = before
            .trim_end_matches('`')
            .rsplit('`')
            .next()
            .unwrap_or_default()
            .to_owned();
        let edits = of(std::slice::from_ref(&name));
        return if edits.is_empty() {
            Err(format!("`{name}` is no type parameter there"))
        } else {
            Ok(edits)
        };
    }

    if let Some(ty) = nodes
        .iter()
        .find_map(|it| ast::Param::cast(it.clone()))
        .and_then(|it| it.ty())
    {
        let mut edits = of(&names_in(ty.syntax()));
        edits.extend(impl_traits(view, ty.syntax()));
        return if edits.is_empty() {
            Err("its type has no parameter that lacks `Drop`".into())
        } else {
            Ok(edits)
        };
    }
    if nodes.iter().any(|it| it.kind() == SyntaxKind::SELF_PARAM) {
        let names = nodes
            .iter()
            .find_map(|it| ast::Impl::cast(it.clone()))
            .and_then(|it| it.self_ty());
        let edits = names
            .map(|it| of(&names_in(it.syntax())))
            .unwrap_or_default();
        return if edits.is_empty() {
            Err("`Self` has no parameter that lacks `Drop`".into())
        } else {
            Ok(edits)
        };
    }
    // We don't know a variable's type. It can only be about the parameters in scope.
    match linear.as_slice() {
        [(_, edit)] => Ok(vec![edit.clone()]),
        [] => Err("no type parameter in scope lacks `Drop`".into()),
        many => {
            let names: Vec<_> = many.iter().map(|it| it.0.as_str()).collect();
            Err(format!("it may be about any of {}", names.join(", ")))
        }
    }
}

/// The edits for one file, and what is left.
fn fixes(source: &Source, problems: &[&Problem]) -> (Vec<Edit>, Vec<(usize, String)>) {
    let (mut edits, mut left) = (Vec::new(), Vec::new());
    for problem in problems {
        let place = problem
            .value
            .as_ref()
            .filter(|it| it.file == problem.place.file)
            .unwrap_or(&problem.place);
        let fixed = match log::position(source.text, place) {
            // The code in a macro's call is in a view of its own, and those come after the file's.
            Some(position) => {
                let view = source
                    .views
                    .iter()
                    .rev()
                    .find(|it| !around(it, position).is_empty());
                view.ok_or("it isn't in the file".into())
                    .and_then(|it| fix(it, position, problem))
            }
            None => Err("it isn't in the file".to_owned()),
        };
        match fixed {
            Ok(new) => edits.extend(new),
            Err(why) => left.push((place.line, format!("{}: {why}", problem.message))),
        }
    }
    edits.sort_by_key(|it: &Edit| it.range.start);
    edits.dedup();
    (edits, left)
}

pub fn run(folder: &Path, log: &str) -> Result<Outcome, String> {
    let problems: Vec<_> = log::problems(log)
        .into_iter()
        .filter(is_about_drop)
        .collect();
    files::change(folder, |path, source| {
        let here: Vec<_> = problems
            .iter()
            .filter(|it| log::is_file(&it.place, folder, path))
            .collect();
        let (edits, left) = fixes(source, &here);
        Ok((
            edits,
            left.into_iter()
                .map(|(line, it)| format!("{}:{line}: {it}", path.display()))
                .collect(),
        ))
    })
}

#[cfg(test)]
mod test;
