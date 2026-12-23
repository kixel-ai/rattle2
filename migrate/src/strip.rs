//! A `.rt` file has no condition but `cfg(test)`, always runs a `debug_assert!`, and has neither lints nor `Sized`.
//!
//! Tests go too, with the files that only they name, since most need what Rattle doesn't have.

use crate::Outcome;
use crate::cfg::{Conditions, Target};
use crate::conditions;
use crate::edit::{self, Edit};
use crate::files;
use crate::layout;
use crate::modules;
use crate::view::{Source, SyntaxProblem};
use ra_ap_syntax::ast::{self, AstNode};
use ra_ap_syntax::{Direction, SyntaxKind, TextRange};
use std::collections::{BTreeMap, BTreeSet};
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
            off: names(&["windows", "miri", "debug_assertions", "test"]),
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

/// What to delete of a list of bounds so that it has neither `Sized`, which each type is in Rattle, nor `?Sized`,
/// which it refuses.
fn sized(list: &ast::TypeBoundList) -> Vec<TextRange> {
    let bounds: Vec<_> = list.bounds().map(|it| it.syntax().clone()).collect();
    let is_sized: Vec<_> = bounds
        .iter()
        .map(|it| it.text() == "Sized" || it.text() == "?Sized")
        .collect();
    let range = |it: usize| bounds[it].text_range();
    let Some(last) = is_sized.iter().rposition(|it| !it) else {
        // Elsewhere a bound has to be there, so Rattle names those.
        let parent = list.syntax().parent().map(|it| it.kind());
        if !matches!(
            parent,
            Some(SyntaxKind::TRAIT | SyntaxKind::TYPE_PARAM | SyntaxKind::TYPE_ALIAS)
        ) {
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

    let all = files::below(from)?;
    let is_rust = |it: &&PathBuf| it.extension().is_some_and(|it| it == "rs");
    let sources: BTreeSet<_> = all.iter().filter(is_rust).cloned().collect();
    let roots = modules::roots(from, &sources);
    let before = modules::reach(&roots, |path, is_folder| {
        modules::declared(&files::read(path)?, path, is_folder, &sources)
    })?;
    // `None` is a file whose `#![cfg]` is false.
    let mut resolved: BTreeMap<PathBuf, Option<String>> = BTreeMap::new();
    let resolve = |path: &Path| {
        let text = files::read(path)?;
        let text = conditions::run(&text, &options).map_err(|it| files::at(path, &text, &it))?;
        text.map(|it| without_lints_and_sized(&it).map_err(|error| files::at(path, &it, &error)))
            .transpose()
    };
    let after = modules::reach(&roots, |path, is_folder| {
        let text = resolve(path)?;
        let declared = text
            .as_ref()
            .map(|it| modules::declared(it, path, is_folder, &sources))
            .transpose()?;
        resolved.insert(path.to_owned(), text);
        Ok(declared.unwrap_or_default())
    })?;

    let (mut new, mut left) = (Vec::new(), Vec::new());
    for path in &all {
        let inside = path.strip_prefix(from).expect("it is below that folder");
        if !sources.contains(path) {
            new.push((path, to.join(inside), None));
            continue;
        }
        if before.contains_key(path) && !after.contains_key(path) {
            left.push(format!(
                "{}: only a module that goes has it",
                path.display()
            ));
            continue;
        }
        let text = match resolved.get(path) {
            Some(text) => text.clone(),
            // Nothing that we know of has it.
            None => resolve(path)?,
        };
        let Some(mut text) = text else {
            left.push(format!("{}: its `#![cfg]` is false", path.display()));
            continue;
        };
        if let Some(&is_folder) = after.get(path) {
            let gone = modules::declared(&text, path, is_folder, &sources)?
                .into_iter()
                .filter(|it| resolved.get(&it.file) == Some(&None))
                .flat_map(|it| it.removal);
            let edits = gone.map(|it| Edit::delete(it).tidy()).collect();
            text = edit::apply(&text, edits).map_err(|it| format!("{}: {it}", path.display()))?;
        }
        new.push((path, to.join(place(inside)), Some(text)));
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
