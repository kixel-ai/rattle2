//! What a run reads of the checkout besides its crates: which files the MIR and the answers of a program come from, the text that
//! says so, and the files of its foreign code. The binary reads them.

use crate::Digest;
use crate::manifest::Manifest;
use crate::plan::Crate;
use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};

#[cfg(test)]
mod test;

/// Our own files and folders in rattle/ that print a program, and run the interpreter.
pub const PRINTING: [&str; 5] = [
    "print.sh",
    "interpret.sh",
    "steps.py",
    "mirtext",
    "interpret",
];

/// The folders of a crate that Rattle sees.
pub const PARTS: [&str; 4] = ["src", "specs", "lemmas", "proofs"];

/// Files of a crate that its proof, its inputs and its MIR don't come from.
const OTHERS: [&str; 5] = [
    "api.json",
    "bugs.py",
    "snek.toml",
    "LICENSE",
    mir2llvm::AXIOMS,
];

/// A file in rattle/, by its path in the checkout.
pub struct Listed {
    pub path: String,
    /// The folder in rattle/ of the crate that it is a part of, and its path in that.
    pub of: Option<(String, String)>,
}

impl Listed {
    /// A crate inside of another one's folder is no part of it.
    pub fn new(manifest: &Manifest, path: String) -> Self {
        let inside = path.strip_prefix("rattle/");
        let parts = manifest
            .crates()
            .filter_map(|it| Some((it, inside?.strip_prefix(it)?.strip_prefix('/')?)));
        let of = parts.max_by_key(|it| it.0.len());
        let of = of.map(|it| (it.0.to_owned(), it.1.to_owned()));
        Listed { path, of }
    }
}

/// A program whose MIR and answers we keep.
pub struct Program<'a> {
    pub folder: &'a str,
    /// The folders of the crates that it is proved with, and then its own.
    pub chain: &'a [String],
    /// Whether it has a `cases.py`, instead of the one for all.
    pub has_cases: bool,
    /// What only the program of each of these crates has.
    pub of_programs: &'a BTreeMap<String, BTreeSet<String>>,
}

impl Program<'_> {
    /// Whether the MIR or the answers can change with this file.
    pub fn comes_from(&self, file: &Listed) -> bool {
        let inside = file.path.strip_prefix("rattle/").unwrap_or(&file.path);
        if inside == "cases.py" {
            return !self.has_cases;
        }
        if is_in(inside, &PRINTING) {
            return true;
        }
        let Some((own, part)) = file.of.as_ref().filter(|it| self.chain.contains(&it.0)) else {
            return false;
        };
        // Of a crate below, only what a step sees of a library.
        if own != self.folder {
            let of_program = self.of_programs.get(own);
            return is_in(part, &PARTS) && !of_program.is_some_and(|it| it.contains(part));
        }
        let is_other = OTHERS.contains(&part.as_str())
            || [".md", ".c"].iter().any(|it| part.ends_with(it))
            || is_in(part, &["mir"]);
        !is_other
    }
}

/// Whether this path is one of these or below one.
fn is_in(path: &str, places: &[&str]) -> bool {
    let rest = places.iter().filter_map(|it| path.strip_prefix(it));
    rest.into_iter()
        .any(|it| it.is_empty() || it.starts_with('/'))
}

/// What the manifests say that decides a program's MIR and answers, and nothing of the rest.
pub fn settings(manifest: &Manifest, folder: &str) -> Digest {
    let rattle = &manifest.root().rattle;
    let mut parts = vec![
        rattle.commit.clone(),
        rattle.compiler.to_string(),
        rattle.stdlib.sha256.to_string(),
    ];
    for it in manifest.chain(folder).unwrap_or_default() {
        let chain = manifest.chain(&it).unwrap_or_default().join(" ");
        parts.extend([it, chain]);
    }
    if let Some(it) = manifest.wanted(folder) {
        parts.extend([&it.exports, &it.interpreted, &it.shown].map(|it| it.join(" ")));
        parts.extend(it.calls);
    }
    Digest::of_parts(parts.iter().map(|it| it.as_bytes()))
}

/// The `sources.sha256` of a program, with these files that it comes from.
pub fn text<'a>(settings: Digest, files: impl Iterator<Item = (&'a str, Digest)>) -> String {
    let lines = [("snek.toml", settings)].into_iter().chain(files);
    lines
        .map(|(path, digest)| format!("{digest}  {path}\n"))
        .collect()
}

/// Those of the files that Git lists which foreign code comes from, by the paths that its crate names, and which of those paths have
/// no file.
pub fn of_image<'a, 'b>(
    listed: &'a BTreeSet<String>,
    paths: &[&'b str],
) -> (Vec<&'a str>, Vec<&'b str>) {
    let files = listed.iter().map(String::as_str);
    let files = files.filter(|it| is_in(it, paths)).collect::<Vec<_>>();
    let missing = paths
        .iter()
        .filter(|path| !files.iter().any(|it| is_in(it, &[path])));
    (files.clone(), missing.copied().collect())
}

/// Whether the last of these is a program that calls foreign code and doesn't say which, so its proof would lack what it assumes.
pub fn lacks_image(crates: &[Crate], has_image: bool) -> bool {
    let is_program = crates
        .last()
        .is_some_and(|it| it.files.contains_key("src/main.rt"));
    is_program && crates.iter().any(|it| it.is_foreign) && !has_image
}

/// What a run then says of it.
pub const LACKS_IMAGE: &str =
    "not proved: it calls foreign code, and its snek.toml has no [foreign]\n";
