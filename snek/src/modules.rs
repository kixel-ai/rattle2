//! Which files of a crate only its program has, when it is a library too.

use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

#[cfg(test)]
mod test;

/// Those of these files that nothing in the library names, by their paths in the crate's folder, which start with `src/`.
///
/// It takes too few, as it goes by names alone. If it ever took one too many, the library wouldn't compile without it.
pub fn of_program(files: &BTreeMap<String, String>) -> BTreeSet<String> {
    let mut left: BTreeMap<_, _> = files.iter().filter(|it| it.0.ends_with(".rt")).collect();
    let root = "src/lib.rt".to_owned();
    let (Some(library), true) = (left.remove(&root), files.contains_key("src/main.rt")) else {
        return BTreeSet::new();
    };
    let mut reached = Vec::from([library]);
    while let Some(text) = reached.pop() {
        // A comment can name any file.
        let code = text.lines().map(|it| it.split("//").next().unwrap_or(it));
        let text = &code.collect::<Vec<_>>().join("\n");
        let modules: BTreeSet<_> = words(text)
            .zip(words(text).skip(1))
            .filter(|it| it.0 == "mod")
            .map(|it| it.1)
            .collect();
        left.retain(|path, own| {
            let mut parts = path.trim_end_matches(".rt").rsplit('/');
            let name = match parts.next() {
                Some("mod") => parts.next(),
                it => it,
            };
            // `#[path]` and `include!` have the name of the file.
            let file = path.rsplit('/').next().unwrap_or(path);
            let is_named = name.is_some_and(|it| modules.contains(it)) || text.contains(file);
            if is_named {
                reached.push(*own);
            }
            !is_named
        });
    }
    left.into_keys().cloned().collect()
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|it: char| !it.is_alphanumeric() && it != '_')
        .filter(|it| !it.is_empty())
}
