//! A `.rt` file has no condition but `cfg(test)`, and always runs a `debug_assert!`.

use crate::Outcome;
use crate::cfg::{Conditions, Target};
use crate::conditions;
use crate::edit::{self, Edit};
use crate::files;
use crate::layout;
use crate::view::{Source, SyntaxProblem};
use ra_ap_syntax::SyntaxKind;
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

fn without_lints(text: &str) -> Result<String, SyntaxProblem> {
    let source = Source::parse(text)?;
    let mut edits = Vec::new();
    for view in &source.views {
        for node in view.nodes().filter(|it| it.kind() == SyntaxKind::ATTR) {
            let range = view
                .range_of(&node)
                .expect("a view gives nodes of the file");
            let written = text[range.clone()].trim_start_matches(['#', '!', '[', ' ']);
            let is = |name: &str| {
                written
                    .strip_prefix(name)
                    .is_some_and(|rest| rest.trim_start().starts_with(['(', ']', '=']))
            };
            if is("path") {
                let message =
                    "a .rt file can't have `#[path]`, so move the module to its own place"
                        .to_owned();
                return Err(SyntaxProblem {
                    position: range.start,
                    message,
                });
            }
            if LINTS.iter().any(|it| is(it)) {
                edits.push(Edit::delete(layout::lines(text, range)).tidy());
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
        let resolved = without_lints(&resolved).map_err(|it| files::at(&path, &resolved, &it))?;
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
