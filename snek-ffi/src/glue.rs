//! The crates of Rattle between a library and each language, which `snek ffi` writes and Rattle proves.
//!
//! Git has the small ones whole. Of a large one it has only the `snek.toml`, which then says how to write the rest, the
//! `imports.axioms`, and the hashes in `mir/` of what was proven: `snek` writes the rest again when it proves or fetches it.

use crate::rattle::names::Names;
use crate::{Caller, Files, Library, kotlin, native, python, rattle};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

mod drivers;
pub(crate) use drivers::Drivers;

/// The key of a `snek.toml` whose crate Git doesn't have whole.
const MARK: &str = "generated = ";

/// The folders of a crate that Rattle sees.
const PARTS: [&str; 4] = ["src", "specs", "lemmas", "proofs"];

impl Caller {
    /// What `snek ffi --lang` calls it.
    pub fn word(self) -> &'static str {
        match self {
            Caller::C => "c",
            Caller::Python => "python",
            Caller::JavaScript => "node",
            Caller::Kotlin => "kotlin",
        }
    }
}

/// The crate with the functions that this caller calls.
pub fn crate_of(library: &str, caller: Caller) -> String {
    match caller {
        Caller::C => rattle::crate_of(library),
        Caller::Python => rattle::python::crate_of(library),
        Caller::JavaScript => rattle::node::crate_of(library),
        Caller::Kotlin => kotlin::crate_of(library),
    }
}

/// All files of that crate, and of the one below it if it needs one, by their paths in rattle/.
pub fn crossing(library: &Library, names: &Names, caller: Caller) -> Result<Files, String> {
    let mut files = match caller {
        Caller::C => crate::crossing(library, names),
        Caller::Python => python::crossing(library, names),
        Caller::JavaScript => native::crossing(library, names),
        Caller::Kotlin => kotlin::crossing(library, names),
    }?;
    library
        .sources
        .drivers
        .add(&crate_of(&library.name, caller), &mut files)?;
    Ok(files)
}

/// Whether Rattle sees this file, by its path in rattle/. The others are for `snek`, and Git always has them.
pub fn is_source(path: &str) -> bool {
    let part = path.split('/').nth(1);
    part.is_some_and(|it| PARTS.contains(&it))
}

/// Whether this `snek.toml` is of a crate that Git doesn't have whole.
pub fn is_marked(manifest: &str) -> bool {
    manifest.lines().any(|it| it.starts_with(MARK))
}

/// Has each `snek.toml` say that `snek ffi FROM` writes the rest of its crate.
pub fn mark(files: &mut Files, from: &str, caller: Caller) {
    for (_, text) in files.iter_mut().filter(|it| it.0.ends_with("/snek.toml")) {
        // After the line that says who wrote it, as a key has to come before any table.
        let at = text.find('\n').map_or(0, |it| it + 1);
        let mark = format!(
            "{MARK}{{ from = \"{from}\", lang = \"{}\" }}\n",
            caller.word()
        );
        text.insert_str(at, &mark);
    }
}

/// The files whose text isn't what this `sources.sha256` has the hash of, those that it lacks, and those that nothing writes any more.
/// Without any, the MIR beside it is of these files.
pub fn unattested(files: &Files, sources: &str, crates_dir: &str) -> Vec<String> {
    let crates: BTreeSet<_> = files
        .iter()
        .filter_map(|it| it.0.split('/').next())
        .collect();
    let mut proven = BTreeSet::new();
    let prefix = crates_dir.trim_matches('/');
    for line in sources.lines() {
        let path = line.split_once("  ").and_then(|it| {
            let path = it.1;
            if prefix.is_empty() {
                Some(path)
            } else {
                path.strip_prefix(prefix)?.strip_prefix('/')
            }
        });
        if let Some(path) = path.filter(|it| is_source(it))
            && path.split('/').next().is_some_and(|it| crates.contains(it))
        {
            proven.insert((path, line.split("  ").next().unwrap_or_default().to_owned()));
        }
    }
    let written = files.iter().filter(|it| is_source(&it.0));
    let written = written.map(|(path, text)| (path.as_str(), hash(text)));
    let differ = proven
        .symmetric_difference(&written.collect())
        .map(|it| it.0.to_owned())
        .collect::<BTreeSet<_>>();
    differ.into_iter().collect()
}

fn hash(text: &str) -> String {
    let digits = Sha256::digest(text);
    digits.iter().map(|it| format!("{it:02x}")).collect()
}

#[cfg(test)]
mod test;
