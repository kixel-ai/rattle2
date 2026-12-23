//! A type parameter is linear unless it has the bound `Drop`. Rattle names each value that this loses, and we give the
//! bound to the parameters in that value's type, to their associated types, or to the `impl Trait` that it is.

mod origin;

use crate::edit::Edit;
use crate::log::{self, Problem};
use crate::view::{Source, View};
use crate::{Outcome, files};
use origin::Functions;
use ra_ap_syntax::ast::{self, AstNode, HasGenericParams, HasName, HasTypeBounds};
use ra_ap_syntax::{SyntaxKind, SyntaxNode};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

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

/// The type parameters, each with what has it. The innermost item's are first.
fn parameters(nodes: &[SyntaxNode]) -> Vec<(ast::AnyHasGenericParams, ast::TypeParam)> {
    let mut all = Vec::new();
    for generics in nodes
        .iter()
        .filter_map(|it| ast::AnyHasGenericParams::cast(it.clone()))
    {
        let list = generics.generic_param_list().into_iter();
        for parameter in list.flat_map(|it| it.generic_params()) {
            if let ast::GenericParam::TypeParam(it) = parameter {
                all.push((generics.clone(), it));
            }
        }
        // What is in an item can't use the parameters of a function around it.
        let is_member = |it: SyntaxNode| it.kind() == SyntaxKind::ASSOC_ITEM_LIST;
        if !generics.syntax().parent().is_some_and(is_member) {
            break;
        }
    }
    all
}

/// The type parameters that lack the bound, by name.
fn linear(view: &View, nodes: &[SyntaxNode]) -> Vec<(String, Edit)> {
    let mut all: Vec<(String, Edit)> = Vec::new();
    for (generics, parameter) in parameters(nodes) {
        let Some(name) = parameter.name() else {
            continue;
        };
        let text = name.text().to_string();
        let clauses = generics
            .where_clause()
            .into_iter()
            .flat_map(|it| it.predicates());
        let mut clauses = clauses.filter(|it| {
            it.ty()
                .is_some_and(|it| it.syntax().text() == text.as_str())
        });
        if has_drop(parameter.type_bound_list()) || clauses.any(|it| has_drop(it.type_bound_list()))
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

/// The bounds for the type that Rattle says lacks one, as it writes it.
fn fix_named(
    view: &View,
    file: &Path,
    nodes: &[SyntaxNode],
    name: &str,
    functions: &Functions,
) -> Result<Vec<(PathBuf, Edit)>, String> {
    let here = |it: Edit| vec![(file.to_owned(), it)];
    if let Some(function) = name
        .strip_prefix("{the impl Trait of ")
        .and_then(|it| it.strip_suffix('}'))
    {
        let function = function.rsplit("::").next().unwrap_or(function);
        return functions
            .bound(function, true)?
            .map(|it| vec![it])
            .ok_or_else(|| format!("`{function}` isn't in this crate"));
    }
    if let Some(argument) = name.strip_prefix("impl-") {
        let (of, associated) = match argument.split_once("::") {
            Some((of, name)) => (of, Some(name)),
            None => (argument, None),
        };
        return origin::of_argument(view, nodes, of, associated).map(here);
    }
    if let Some((parameter, associated)) = name.split_once("::") {
        return origin::associated(view, nodes, parameter, associated).map(here);
    }
    let edits = linear(view, nodes).into_iter().filter(|it| it.0 == name);
    let edits: Vec<_> = edits.flat_map(|it| here(it.1)).collect();
    if edits.is_empty() {
        Err(format!("`{name}` is no type parameter there"))
    } else {
        Ok(edits)
    }
}

/// The bounds for a value that is lost, from its type if we see it.
fn fix_lost(view: &View, position: usize) -> Result<Vec<Edit>, String> {
    let nodes = around(view, position);
    let linear = linear(view, &nodes);
    let of = |names: &[String]| -> Vec<Edit> {
        linear
            .iter()
            .filter(|it| names.contains(&it.0))
            .map(|it| it.1.clone())
            .collect()
    };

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

/// The edits for a problem in this file, each with its own file.
fn fix(
    source: &Source,
    file: &Path,
    problem: &Problem,
    functions: &Functions,
) -> Result<Vec<(PathBuf, Edit)>, String> {
    let missing = "it isn't in the file";
    let place = value_place(problem);
    let position = log::position(source.text, place).ok_or(missing)?;
    // The code in a macro's call is in a view of its own, and those come after the file's.
    let view = source
        .views
        .iter()
        .rev()
        .find(|it| !around(it, position).is_empty())
        .ok_or(missing)?;
    let nodes = around(view, position);

    // `W<T>` doesn't implement `Drop`, since `T` doesn't implement `Drop`
    if let Some((before, _)) = problem.message.rsplit_once(MISSING) {
        let name = before.trim_end_matches('`').rsplit('`').next();
        return fix_named(view, file, &nodes, name.unwrap_or_default(), functions);
    }
    let is_parameter =
        |it: &SyntaxNode| matches!(it.kind(), SyntaxKind::PARAM | SyntaxKind::SELF_PARAM);
    if !nodes.iter().any(is_parameter) {
        let end = log::position(source.text, &problem.place).unwrap_or(position);
        let bounds = origin::bounds(view, file, position, end, functions)?;
        if !bounds.is_empty() {
            return Ok(bounds);
        }
    }
    let edits = fix_lost(view, position)?;
    Ok(edits.into_iter().map(|it| (file.to_owned(), it)).collect())
}

fn value_place(problem: &Problem) -> &log::Place {
    let value = problem.value.as_ref();
    value
        .filter(|it| it.file == problem.place.file)
        .unwrap_or(&problem.place)
}

/// The .rt files below a folder, each after its text.
fn texts_below(folder: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let mut texts = Vec::new();
    for path in files::below(folder)? {
        if path.extension().is_some_and(|it| it == "rt") {
            texts.push((files::read(&path)?, path));
        }
    }
    Ok(texts)
}

/// `others` are the folders of the crates that this one uses.
pub fn run(folder: &Path, others: &[&str], log: &str) -> Result<Outcome, String> {
    let mut problems = log::problems(log, &log::crate_of(folder)?);
    problems.retain(is_about_drop);

    // What a function returns is lost where it is called, maybe in another file.
    let texts = texts_below(folder)?;
    let mut sources = Vec::new();
    for (text, path) in &texts {
        sources.push((
            path,
            Source::parse(text).map_err(|it| files::at(path, text, &it))?,
        ));
    }
    let mut functions = Functions::default();
    for (path, source) in &sources {
        functions.add(source, path);
    }
    for path in others {
        for (text, _) in texts_below(Path::new(path))? {
            functions.add_other(&text);
        }
    }

    let mut edits: BTreeMap<PathBuf, Vec<Edit>> = BTreeMap::new();
    let mut left = Vec::new();
    for (path, source) in &sources {
        for problem in problems
            .iter()
            .filter(|it| log::is_file(&it.place, folder, path))
        {
            match fix(source, path, problem, &functions) {
                Ok(fixes) => fixes
                    .into_iter()
                    .for_each(|(file, it)| edits.entry(file).or_default().push(it)),
                Err(why) => {
                    let line = value_place(problem).line;
                    left.push(format!(
                        "{}:{line}: {}: {why}",
                        path.display(),
                        problem.message
                    ));
                }
            }
        }
    }
    let mut outcome = files::change(folder, |path, _| {
        let mut edits = edits.remove(path).unwrap_or_default();
        edits.sort_by_key(|it| it.range.start);
        // Two bounds at one place would run together, so the second one waits for Rattle to ask again.
        edits.dedup_by_key(|it| it.range.start);
        Ok((edits, Vec::new()))
    })?;
    outcome.left = left;
    Ok(outcome)
}

#[cfg(test)]
mod test;
