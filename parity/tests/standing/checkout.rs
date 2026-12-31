//! The crates of this checkout, as `snek` reads them.

use crate::plan::Crate;
use rattle_ir::modules;
use snek::Digest;
use snek::manifest::{self, Manifest};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// The checkout, wherever it was built.
pub fn root() -> PathBuf {
    let here = std::env::var_os("CARGO_MANIFEST_DIR").expect("a test that Cargo runs");
    Path::new(&here).parent().expect("above parity/").to_owned()
}

fn find(folder: &Path, name: &str, found: &mut BTreeMap<String, String>) {
    if let Ok(text) = fs::read_to_string(folder.join("snek.toml")) {
        found.insert(name.to_owned(), text);
    }
    for entry in fs::read_dir(folder).expect("a folder") {
        let entry = entry.expect("an entry");
        let part = entry.file_name().into_string().expect("UTF-8");
        if entry.file_type().expect("a kind").is_dir() && part != "mir" {
            let name = format!("{name}/{part}");
            find(&entry.path(), name.trim_start_matches('/'), found);
        }
    }
}

/// All files below a part of a crate, with their texts.
fn read(folder: &Path, part: &str, files: &mut BTreeMap<String, Vec<u8>>) {
    let Ok(entries) = fs::read_dir(folder.join(part)) else {
        return;
    };
    for entry in entries {
        let entry = entry.expect("an entry");
        let name = entry.file_name().into_string().expect("UTF-8");
        let path = format!("{part}/{name}");
        if entry.file_type().expect("a kind").is_dir() {
            read(folder, &path, files);
        } else {
            files.insert(path, fs::read(entry.path()).expect("a file"));
        }
    }
}

/// All files of the crate in this folder that Rattle sees, with their texts.
pub fn files(folder: &str) -> BTreeMap<String, Vec<u8>> {
    let mut at = root().join("rattle").join(folder);
    let own = fs::read_to_string(at.join("snek.toml")).expect("a manifest");
    let own: manifest::Entry = toml::from_str(&own).expect("a crate's");
    if own.generated.is_some() {
        at = root().join(".tmp/ffi-glue/rattle").join(folder);
        assert!(at.is_dir(), "`snek fetch` writes {}", at.display());
    }
    let mut files = BTreeMap::new();
    for part in ["src", "specs", "lemmas", "proofs"] {
        read(&at, part, &mut files);
    }
    files
}

/// A crate as it is in this checkout.
fn crate_in(folder: &str) -> Crate {
    let files = files(folder);
    let sources = files.iter().filter(|it| it.0.starts_with("src/"));
    let sources: BTreeMap<_, _> = sources.map(|it| (it.0.clone(), it.1.clone())).collect();
    Crate {
        folder: format!("rattle/{folder}"),
        name: manifest::normalize_name(folder).expect("a crate name"),
        files: files
            .iter()
            .map(|it| (it.0.clone(), Digest::of(it.1)))
            .collect(),
        below: Vec::new(),
        is_foreign: sources.values().any(|it| modules::may_declare_foreign(it)),
        of_program: modules::of_program(&sources),
    }
}

/// This crate after those that it uses.
pub fn chain(manifest: &Manifest, crates: &BTreeMap<String, Crate>, folder: &str) -> Vec<Crate> {
    let chain = manifest.chain(folder).expect("its chain");
    chain
        .into_iter()
        .map(|it| {
            // This simulation reads only the checkout. Keep the pin in the plan as
            // a library. test_runner.sh compares the two runners on the real files.
            if manifest.outside(&it).is_some() {
                let library = crate::simulate::library(manifest::name_of(&it));
                Crate {
                    folder: it,
                    ..library
                }
            } else {
                crates[&it].clone()
            }
        })
        .collect()
}

/// The `snek.toml` of the checkout.
pub fn root_file() -> String {
    fs::read_to_string(root().join("snek.toml")).expect("the root's")
}

/// Each folder in rattle/ that has a `snek.toml`, with that.
pub fn entries() -> BTreeMap<String, String> {
    let mut entries = BTreeMap::new();
    find(&root().join("rattle"), "", &mut entries);
    entries
}

/// All of these as crates, by their folders.
pub fn crates(entries: &BTreeMap<String, String>) -> BTreeMap<String, Crate> {
    let crates = entries.keys().map(|it| (it.clone(), crate_in(it)));
    crates.collect()
}

/// What these say together.
pub fn manifest(root: &str, entries: &BTreeMap<String, String>) -> Manifest {
    let root = toml::from_str(root).expect("the root's file");
    let entries = entries.iter();
    let entries = entries.map(|it| (it.0.clone(), toml::from_str(it.1).expect("a crate's")));
    Manifest::new(root, entries.collect::<Vec<_>>()).expect("a manifest")
}

/// Says of each of these which it uses, as `snek` does of those that it plans together.
pub fn fill(manifest: &Manifest, crates: &mut [Crate]) {
    let mut before = Vec::new();
    let last = crates.len().saturating_sub(1);
    for (index, one) in crates.iter_mut().enumerate() {
        let folder = one.folder.strip_prefix("rattle/").unwrap_or(&one.folder);
        let folder = (index != last).then_some(folder);
        one.below = folder
            .and_then(|it| manifest.library_below(it))
            .map(|chain| {
                chain
                    .into_iter()
                    .filter(|it| Some(it.as_str()) != folder)
                    .map(|it| manifest::name_of(&it).to_owned())
                    .collect()
            })
            .filter(|it: &Vec<String>| it.iter().all(|it| before.contains(it)))
            .unwrap_or(before.clone());
        before.push(one.name().to_owned());
    }
}
