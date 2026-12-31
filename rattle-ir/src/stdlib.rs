//! What defines the proven standard library on every host, for each `sources.sha256`.
//!
//! The bundles of two hosts are different bytes, and a new one of either proves nothing else. So a program's sources have the pinned
//! commit and this, and never a bundle's hash. That is in the key of each step, and `snek toolchain` checks it.

use crate::proof::hash_of_parts;
use std::collections::{BTreeMap, BTreeSet};

#[cfg(test)]
mod test;

type Result<T> = std::result::Result<T, String>;

/// The standard library in the dependency order used by the proven planner.
pub const LIBRARY: [(&str, &[&str]); 8] = [
    ("core", &[]),
    ("os", &["core"]),
    ("access", &["core", "os"]),
    ("global", &["core"]),
    ("alloc", &["core", "global"]),
    ("heap", &["core", "access", "os"]),
    ("std", &["core", "access", "alloc", "global", "heap", "os"]),
    ("arena", &["core"]),
];

/// The crates visible to every user crate without a manifest dependency.
pub const IMPLICIT: [&str; 3] = ["core", "std", "arena"];

/// Every bundled crate, including those that are not dependencies of `std`.
pub fn names() -> [&'static str; LIBRARY.len()] {
    LIBRARY.map(|(name, _)| name)
}

/// The function of `rattle/steps.py` that makes all of it.
const MAKES: &str = "make_stdlib";

/// How the script starts that. All that it does for a bundle has to be below that function, or this hash would miss it.
const STARTS: &str = "        case [\"stdlib\"]:\n            make_stdlib(pool)\n        case ";

/// The hash for this `rattle/steps.py`. `snek` and `mir2rs` each bring their own, so it is the same in every repository.
pub fn digest(steps: &str) -> Result<String> {
    of(steps, &LIBRARY)
}

fn of(steps: &str, library: &[(&str, &[&str])]) -> Result<String> {
    let mut parts = vec!["snek stdlib 1".to_owned()];
    parts.push(library.len().to_string());
    for (name, deps) in library {
        parts.push(format!("{name}: {}", deps.join(" ")));
    }
    for (name, text) in used(steps)? {
        parts.extend([name.to_owned(), text]);
    }
    Ok(hash_of_parts(&parts))
}

/// The definitions of the script that make the standard library, by their names. That is each one whose name is a word in another of
/// them, also in a comment inside or a string but not in its own docstring. So it can have too many and not too few.
fn used(steps: &str) -> Result<BTreeMap<&str, String>> {
    if steps.matches(STARTS).count() != 1 {
        return Err(format!(
            "rattle/steps.py doesn't make the standard library with `{MAKES}` alone"
        ));
    }
    let all = definitions(steps)?;
    let mut found = BTreeMap::new();
    let mut next = BTreeSet::from([MAKES]);
    while let Some(name) = next.pop_first() {
        let text = all.get(name).ok_or_else(|| format!("no `{name}`"))?;
        found.insert(name, text.clone());
        for word in words(&undocumented(text)) {
            if let Some((name, _)) = all.get_key_value(word)
                && !found.contains_key(name)
            {
                next.insert(name);
            }
        }
    }
    Ok(found)
}

/// A definition without its docstring, which is the string that its body starts with and does nothing.
fn undocumented(text: &str) -> String {
    let without = || {
        let (head, body) = text.split_once(":\n")?;
        let (_, rest) = body
            .trim_start()
            .strip_prefix("\"\"\"")?
            .split_once("\"\"\"")?;
        Some(format!("{head}:\n{rest}"))
    };
    without().unwrap_or_else(|| text.to_owned())
}

/// Each definition and import at the top of the script. A line that starts none is of the one before it, but for the text that
/// comes before all.
fn definitions(steps: &str) -> Result<BTreeMap<&str, String>> {
    let mut all = BTreeMap::<&str, String>::new();
    let (mut current, mut above) = (Vec::new(), String::new());
    // A comment there does nothing, and may be about what comes after it.
    for line in steps
        .split_inclusive('\n')
        .filter(|it| !it.starts_with('#'))
    {
        if line.starts_with('@') {
            above.push_str(line);
            current.clear();
            continue;
        }
        let names = defined(line);
        if !names.is_empty() {
            for name in &names {
                let old = all.insert(name, above.clone());
                if old.is_some() {
                    return Err(format!("rattle/steps.py defines `{name}` twice"));
                }
            }
            above.clear();
            current = names;
        }
        if !above.is_empty() {
            return Err(
                "rattle/steps.py has a decorator that isn't right above what it is for".into(),
            );
        }
        for name in &current {
            all.entry(name).or_default().push_str(line);
        }
    }
    Ok(all)
}

/// The names that a line defines at the top of a module.
fn defined(line: &str) -> Vec<&str> {
    for keyword in ["def ", "class "] {
        if let Some(rest) = line.strip_prefix(keyword) {
            return words(rest).take(1).collect();
        }
    }
    if line.starts_with("import ") || line.starts_with("from ") {
        // Such as `Path` of `from pathlib import Path`, and `path` of `import os.path as path`.
        let last = line.rsplit("import ").next().unwrap_or(line);
        return last.split(',').filter_map(|it| words(it).last()).collect();
    }
    match line.split_once(" = ") {
        Some((name, _)) if !name.is_empty() && name.chars().all(is_of_word) => vec![name],
        _ => Vec::new(),
    }
}

/// The names in a text, but for the members of others, such as `run` in `subprocess.run`.
fn words(text: &str) -> impl Iterator<Item = &str> {
    let mut before = None;
    text.split_inclusive(|it| !is_of_word(it))
        .filter_map(move |it| {
            let word = it.trim_end_matches(|it| !is_of_word(it));
            let is_member = before == Some('.') && !word.is_empty();
            before = it.chars().last();
            (!word.is_empty() && !is_member).then_some(word)
        })
}

fn is_of_word(it: char) -> bool {
    it.is_alphanumeric() || it == '_'
}
