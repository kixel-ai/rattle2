//! A `.rt` file has no condition but `cfg(test)`, always runs a `debug_assert!`, and has neither lints nor `Sized`.

use crate::Outcome;
use crate::cfg::{Conditions, Target};
use crate::conditions::{self, Condition};
use crate::edit::{self, Edit};
use crate::files;
use crate::layout;
use crate::view::{Source, SyntaxProblem};
use ra_ap_syntax::ast::{self, AstNode};
use ra_ap_syntax::{Direction, SyntaxKind, TextRange};
use std::path::{Path, PathBuf};

/// The lints, which Rattle doesn't have.
const LINTS: [&str; 7] = [
    "allow",
    "deny",
    "expect",
    "forbid",
    "warn",
    "must_use",
    "rustfmt::skip",
];

/// Rattle's one target.
fn target() -> Conditions {
    let names = |list: &[&str]| list.iter().map(|&it| it.to_owned()).collect();
    let values = [
        ("target_os", "linux"),
        ("target_family", "unix"),
        ("target_env", "musl"),
        ("target_arch", "x86_64"),
        ("target_pointer_width", "64"),
        ("target_endian", "little"),
        ("panic", "abort"),
    ];
    let values = values
        .iter()
        .map(|&(name, value)| (name.to_owned(), vec![value.to_owned()]));
    Conditions {
        target: Target {
            on: names(&["unix"]),
            off: names(&["windows", "miri", "debug_assertions"]),
            values: values
                .chain([("target_feature".to_owned(), Vec::new())])
                .collect(),
        },
        features: Default::default(),
    }
}

/// A condition that is neither the target's nor given is an error, since a guess would add or remove code.
fn conditions(options: &[&str]) -> Result<Conditions, String> {
    let mut all = target();
    for option in options.chunks(2) {
        let (is_on, condition) = match option {
            ["--on", it] => (true, *it),
            ["--off", it] => (false, *it),
            _ => return Err(format!("not a condition: {}", option.join(" "))),
        };
        if let Some(name) = condition.strip_prefix("feature=") {
            all.features
                .insert(name.trim_matches('"').to_owned(), is_on);
        } else if condition.contains(['=', '(']) || condition == "test" {
            return Err(format!(
                "`{condition}` is neither a name nor `feature=NAME`"
            ));
        } else {
            let (to, other) = if is_on {
                (&mut all.target.on, &all.target.off)
            } else {
                (&mut all.target.off, &all.target.on)
            };
            if other.contains(condition) {
                return Err(format!("`{condition}` is both on and off"));
            }
            to.insert(condition.to_owned());
        }
    }
    Ok(all)
}

/// Whether an attribute's text, without its brackets, is this one.
fn is(written: &str, name: &str) -> bool {
    written
        .strip_prefix(name)
        .is_some_and(|rest| rest.is_empty() || rest.trim_start().starts_with(['(', ']', '=']))
}

fn is_lint(written: &str) -> bool {
    LINTS.iter().any(|it| is(written, it))
}

/// What to delete of a list of bounds so that it doesn't have `Sized`, which each type is in Rattle.
fn sized(list: &ast::TypeBoundList) -> Vec<TextRange> {
    let bounds: Vec<_> = list.bounds().map(|it| it.syntax().clone()).collect();
    let is_sized: Vec<_> = bounds.iter().map(|it| it.text() == "Sized").collect();
    let range = |it: usize| bounds[it].text_range();
    let Some(last) = is_sized.iter().rposition(|it| !it) else {
        // Elsewhere a bound has to be there, so Rattle names those.
        let parent = list.syntax().parent().map(|it| it.kind());
        if !matches!(parent, Some(SyntaxKind::TRAIT | SyntaxKind::TYPE_PARAM)) {
            return Vec::new();
        }
        let colon = list
            .syntax()
            .siblings_with_tokens(Direction::Prev)
            .find(|it| it.kind() == SyntaxKind::COLON);
        let end = list.syntax().text_range().end();
        return colon
            .map(|it| TextRange::new(it.text_range().start(), end))
            .into_iter()
            .collect();
    };
    let mut ranges: Vec<_> = (0..last)
        .filter(|&it| is_sized[it])
        .map(|it| TextRange::new(range(it).start(), range(it + 1).start()))
        .collect();
    ranges.push(TextRange::new(
        range(last).end(),
        range(bounds.len() - 1).end(),
    ));
    ranges.retain(|it| !it.is_empty());
    ranges
}

fn without_lints_and_sized(text: &str) -> Result<String, SyntaxProblem> {
    let source = Source::parse(text)?;
    let mut edits = Vec::new();
    for view in &source.views {
        for node in view.nodes().filter(|it| it.kind() == SyntaxKind::ATTR) {
            let range = view
                .range_of(&node)
                .expect("a view gives nodes of the file");
            let written = text[range.clone()].trim_start_matches(['#', '!', '[', ' ']);
            if is(written, "path") {
                let message =
                    "a .rt file can't have `#[path]`, so move the module to its own place"
                        .to_owned();
                return Err(SyntaxProblem {
                    position: range.start,
                    message,
                });
            }
            if is_lint(written) {
                edits.push(Edit::delete(layout::lines(text, range)).tidy());
            } else if let Some(Condition::Attributes(predicate, attributes)) =
                conditions::condition(&node)
            {
                // Its condition is about tests, or it would be gone.
                let kept: Vec<_> = attributes.iter().filter(|it| !is_lint(it)).collect();
                if kept.is_empty() {
                    edits.push(Edit::delete(layout::lines(text, range)).tidy());
                } else if kept.len() < attributes.len() {
                    let open = if text[range.start..].starts_with("#!") {
                        "#!["
                    } else {
                        "#["
                    };
                    let kept: Vec<_> = kept.iter().map(|it| it.as_str()).collect();
                    let new = format!("{open}cfg_attr({predicate}, {})]", kept.join(", "));
                    edits.push(Edit::replace(range, new));
                }
            }
        }
        for list in view.nodes().filter_map(ast::TypeBoundList::cast) {
            for range in sized(&list) {
                let range = view.range(range).expect("a view gives nodes of the file");
                edits.push(Edit::delete(range));
            }
        }
    }
    edit::apply(text, edits).map_err(|clash| SyntaxProblem {
        position: clash.first.start,
        message: clash.to_string(),
    })
}

/// The new place of a file. Rattle finds `a/mod.rs`, but no `a/mod.rt`.
fn place(file: &Path) -> PathBuf {
    match (file.file_name().and_then(|it| it.to_str()), file.parent()) {
        (Some("mod.rs"), Some(parent)) if !parent.as_os_str().is_empty() => {
            parent.with_added_extension("rt")
        }
        _ => file.with_extension("rt"),
    }
}

pub fn run(from: &Path, to: &Path, options: &[&str]) -> Result<Outcome, String> {
    if to.exists() {
        return Err(format!("{} is already there", to.display()));
    }
    let conditions = conditions(options)?;
    let options = conditions::Options {
        conditions: &conditions,
        removes_debug_asserts: true,
    };

    let (mut new, mut left) = (Vec::new(), Vec::new());
    for path in files::below(from)? {
        let inside = path.strip_prefix(from).expect("it is below that folder");
        if path.extension().is_none_or(|it| it != "rs") {
            new.push((path.clone(), to.join(inside), None));
            continue;
        }
        let text = files::read(&path)?;
        let Some(resolved) =
            conditions::run(&text, &options).map_err(|it| files::at(&path, &text, &it))?
        else {
            left.push(format!("{}: its `#![cfg]` is false", path.display()));
            continue;
        };
        let resolved =
            without_lints_and_sized(&resolved).map_err(|it| files::at(&path, &resolved, &it))?;
        new.push((path.clone(), to.join(place(inside)), Some(resolved)));
    }
    let mut places: Vec<_> = new.iter().map(|it| &it.1).collect();
    places.sort();
    if let Some(twice) = places.windows(2).find(|it| it[0] == it[1]) {
        return Err(format!("two files would become {}", twice[0].display()));
    }

    for (old, path, text) in &new {
        let folder = path.parent().expect("it is below `to`");
        std::fs::create_dir_all(folder)
            .map_err(|error| format!("{}: {error}", folder.display()))?;
        match text {
            Some(text) => files::write(path, text)?,
            None => std::fs::copy(old, path)
                .map(|_| ())
                .map_err(|error| format!("{}: {error}", old.display()))?,
        }
    }
    Ok(Outcome {
        changes: new.len(),
        left,
    })
}

#[cfg(test)]
pub(crate) mod test;
