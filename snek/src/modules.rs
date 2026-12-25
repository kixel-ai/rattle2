//! What the sources of a crate say of it: which of them only its program has, when it is a library too, and whether they may call
//! foreign code.
//!
//! Both go by bytes, as Rattle's names and spaces are ASCII.

use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

#[cfg(test)]
mod test;

/// Those of these files that nothing in the library names, by their paths in the crate's folder, which start with `src/`.
///
/// It takes too few, as it goes by names alone. If it ever took one too many, the library wouldn't compile without it.
pub fn of_program(files: &BTreeMap<String, Vec<u8>>) -> BTreeSet<String> {
    let mut left: BTreeMap<_, _> = files.iter().filter(|it| it.0.ends_with(".rt")).collect();
    let root = "src/lib.rt".to_owned();
    let (Some(library), true) = (left.remove(&root), files.contains_key("src/main.rt")) else {
        return BTreeSet::new();
    };
    let mut reached = Vec::from([library]);
    while let Some(text) = reached.pop() {
        let text = &code(text);
        let modules: BTreeSet<_> = words(text)
            .zip(words(text).skip(1))
            .filter(|it| it.0 == b"mod")
            .map(|it| it.1)
            .collect();
        left.retain(|path, own| {
            let mut parts = path.strip_suffix(".rt").unwrap_or(path).rsplit('/');
            let name = match parts.next() {
                Some("mod") => parts.next(),
                it => it,
            };
            // `#[path]` and `include!` have the name of the file.
            let file = path.rsplit('/').next().unwrap_or(path);
            let is_named =
                name.is_some_and(|it| modules.contains(it.as_bytes())) || has(text, file);
            if is_named {
                reached.push(*own);
            }
            !is_named
        });
    }
    left.into_keys().cloned().collect()
}

/// A text without its comments, which can name any file.
fn code(text: &[u8]) -> Vec<u8> {
    let lines = text.split(|it| *it == b'\n').map(|line| {
        let comment = line.windows(2).position(|it| it == b"//");
        line.get(..comment.unwrap_or(line.len())).unwrap_or(line)
    });
    lines.collect::<Vec<_>>().join(&b'\n')
}

fn words(text: &[u8]) -> impl Iterator<Item = &[u8]> {
    text.split(|it| !is_letter(*it)).filter(|it| !it.is_empty())
}

fn has(text: &[u8], name: &str) -> bool {
    text.windows(name.len()).any(|it| it == name.as_bytes())
}

fn is_letter(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// Whether a source has an `extern` that isn't clearly Rattle's own. It may be in a comment, and then the crate only seems to
/// rest on more than it does.
pub fn declares_foreign(source: &[u8]) -> bool {
    const EXTERN: &[u8] = b"extern";
    let mut rest = source;
    while let Some((_, after)) = rest.split_first() {
        if let Some(it) = rest.strip_prefix(EXTERN)
            && !it.first().is_some_and(|it| is_letter(*it))
            && !it.trim_ascii_start().starts_with(b"\"Rattle\"")
        {
            return true;
        }
        rest = after;
    }
    false
}
