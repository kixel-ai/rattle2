//! A type is linear unless it says that it can be dropped: `#[derive(Drop)]` on each type that is neither `Copy` nor has
//! a `Drop` of its own.

use crate::edit::Edit;
use crate::view::Source;
use crate::{Outcome, files, layout};
use ra_ap_syntax::ast::{self, AstNode, HasAttrs, HasGenericParams, HasName};
use ra_ap_syntax::{SyntaxKind, SyntaxNode};
use std::collections::BTreeSet;
use std::path::Path;

/// The names of the types in this file that have an `impl Drop for`.
fn with_impls(source: &Source) -> BTreeSet<String> {
    let mut all = BTreeSet::new();
    for view in &source.views {
        for node in view.nodes() {
            if let Some(it) = ast::Impl::cast(node)
                && it.trait_().is_some_and(|it| {
                    matches!(
                        it.syntax().text().to_string().as_str(),
                        "Drop" | "std::ops::Drop" | "ops::Drop"
                    )
                })
                && let Some(ast::Type::PathType(of)) = it.self_ty()
                && let Some(name) = of
                    .path()
                    .and_then(|it| it.segment())
                    .and_then(|it| it.name_ref())
            {
                all.insert(name.text().to_string());
            }
        }
    }
    all
}

fn derives(node: &SyntaxNode) -> Vec<(SyntaxNode, Vec<String>)> {
    let attributes = ast::AnyHasAttrs::cast(node.clone())
        .map(|it| it.attrs().collect::<Vec<_>>())
        .unwrap_or_default();
    let mut all = Vec::new();
    for it in attributes {
        let text = it.syntax().text().to_string();
        if let Some(list) = text
            .trim_start_matches("#[")
            .trim_start()
            .strip_prefix("derive(")
        {
            let names = list
                .trim_end_matches([')', ']', ' ', '\n'])
                .split(',')
                .map(|it| it.trim().to_owned())
                .filter(|it| !it.is_empty());
            all.push((it.syntax().clone(), names.collect()));
        }
    }
    all
}

pub fn run(folder: &Path) -> Result<Outcome, String> {
    files::change(folder, |_, source| {
        let text = source.text;
        let own = with_impls(source);
        let mut edits = Vec::new();
        for view in &source.views {
            for node in view
                .nodes()
                .filter(|it| matches!(it.kind(), SyntaxKind::STRUCT | SyntaxKind::ENUM))
            {
                let name = match node.kind() {
                    SyntaxKind::STRUCT => ast::Struct::cast(node.clone()).and_then(|it| it.name()),
                    _ => ast::Enum::cast(node.clone()).and_then(|it| it.name()),
                };
                let name = name.map(|it| it.text().to_string()).unwrap_or_default();
                let given = derives(&node);
                let has = |wanted: &str| {
                    given
                        .iter()
                        .any(|it| it.1.iter().any(|it| it.rsplit("::").next() == Some(wanted)))
                };
                // A generic `Copy` type is only `Copy`, and so dropped, where its parameters are.
                let is_generic = ast::AnyHasGenericParams::cast(node.clone())
                    .and_then(|it| it.generic_param_list())
                    .is_some_and(|it| {
                        it.generic_params()
                            .any(|it| matches!(it, ast::GenericParam::TypeParam(_)))
                    });
                if own.contains(&name) || has("Copy") && !is_generic || has("Drop") {
                    continue;
                }
                if let Some((attribute, names)) = given.first() {
                    let Some(range) = view.range_of(attribute) else {
                        continue;
                    };
                    let mut names = names.clone();
                    let at = names
                        .iter()
                        .position(|it| it.rsplit("::").next().is_some_and(|it| it > "Drop"))
                        .unwrap_or(names.len());
                    names.insert(at, "Drop".to_owned());
                    edits.push(Edit::replace(
                        range,
                        format!("#[derive({})]", names.join(", ")),
                    ));
                } else {
                    // before its first attribute, or else its own first token, but after its comments
                    let first = node
                        .children_with_tokens()
                        .find(|it| !layout::is_comment(it) && !layout::is_space(it));
                    let Some(range) = first.and_then(|it| view.range(it.text_range())) else {
                        continue;
                    };
                    let indent = layout::indent(text, range.start).to_owned();
                    let end = if layout::starts_line(text, range.start) {
                        format!("\n{indent}")
                    } else {
                        " ".to_owned()
                    };
                    edits.push(Edit::insert(range.start, format!("#[derive(Drop)]{end}")));
                }
            }
        }
        Ok((edits, Vec::new()))
    })
}

#[cfg(test)]
mod test;
