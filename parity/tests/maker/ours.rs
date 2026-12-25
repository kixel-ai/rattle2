//! Every crate here, in every mode.

use crate::plan::{Crate, Mode, Printing};
use crate::simulate::{file, foreign, logic, tools};
use crate::world::{Added, World};
use crate::{modes, printing};
use snek::Digest;
use snek::manifest::Manifest;
use snek::modules;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// The checkout, wherever it was built.
fn root() -> PathBuf {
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

/// A crate as it is in this checkout.
fn crate_in(folder: &str) -> Crate {
    let at = root().join("rattle").join(folder);
    let mut files = BTreeMap::new();
    for part in ["src", "specs", "lemmas", "proofs"] {
        read(&at, part, &mut files);
    }
    let sources: BTreeMap<_, _> = files
        .iter()
        .filter(|it| it.0.starts_with("src/"))
        .map(|it| (it.0.clone(), String::from_utf8_lossy(it.1).into_owned()))
        .collect();
    Crate {
        folder: format!("rattle/{folder}"),
        files: files
            .iter()
            .map(|it| (it.0.clone(), Digest::of(it.1)))
            .collect(),
        below: Vec::new(),
        // What tells is in the shell. Both are told the same.
        is_foreign: sources.values().any(|it| it.contains("extern \"C\"")),
        of_program: modules::of_program(&sources),
    }
}

/// All of ours, with nothing to plan yet.
fn ours() -> (World, BTreeMap<String, Crate>) {
    let mut entries = BTreeMap::new();
    find(&root().join("rattle"), "", &mut entries);
    let crates = entries.keys().map(|it| (it.clone(), crate_in(it)));
    let crates = crates.collect();
    let world = World {
        logic: logic(),
        tools: tools(),
        root: fs::read_to_string(root().join("snek.toml")).expect("the root's"),
        entries,
        is_asked: false,
        added: Vec::new(),
    };
    (world, crates)
}

/// This crate after those that it uses.
fn chain(manifest: &Manifest, crates: &BTreeMap<String, Crate>, folder: &str) -> Vec<Crate> {
    let chain = manifest.chain(folder).expect("its chain");
    chain.iter().map(|it| crates[it].clone()).collect()
}

/// What is printed of it, if we keep anything.
fn printed(manifest: &Manifest, folder: &str) -> Option<Printing> {
    let wanted = manifest.wanted(folder)?;
    let cases = file(folder);
    Some(Printing { wanted, cases })
}

/// One plan of all of them, as `snek status` has it. So what one claims is there with the steps of all others.
#[test]
fn both_make_one_plan_for_all_crates() {
    let (mut world, crates) = ours();
    let manifest = world.manifest();
    world.is_asked = true;
    for folder in crates.keys() {
        let mut foreign = foreign();
        let mode = match manifest.foreign(folder) {
            Some(it) => {
                foreign.image = it.image.clone();
                foreign.axioms = (it.axioms.clone(), None);
                foreign.stack = it.stack;
                Mode::Linked(foreign)
            }
            None => Mode::Prove { executable: None },
        };
        world.added.push(Added {
            crates: chain(&manifest, &crates, folder),
            has_own: false,
            mode,
            printing: None,
        });
    }
    let made = world.compare();
    assert!(made.are_planned.iter().all(|it| *it));
    // Each crate has a claim of its own.
    for folder in crates.keys() {
        let folder = format!("rattle/{folder}");
        assert!(made.plan.aims().iter().any(|it| it.folder == folder));
    }
}

#[test]
fn both_plan_each_crate_in_every_mode() {
    let (world, crates) = ours();
    let manifest = world.manifest();
    // Whether each mode takes some crate here.
    let mut taken = vec![false; modes(&foreign()).len()];
    for folder in crates.keys() {
        let mut world = world.clone();
        let used = manifest.chain(folder).expect("its chain");
        world.entries.retain(|it, _| used.contains(it));
        for mode in modes(&foreign()) {
            for printing in [None, Some(printed(&manifest, folder).unwrap_or(printing()))] {
                world.added.push(Added {
                    crates: chain(&manifest, &crates, folder),
                    has_own: false,
                    mode: mode.clone(),
                    printing,
                });
            }
        }
        let made = world.compare();
        for (index, is_planned) in made.are_planned.iter().enumerate() {
            taken[index / 2] |= is_planned;
        }
    }
    assert!(taken.iter().all(|it| *it), "{taken:?}");
}
