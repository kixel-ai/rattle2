//! Every crate here, in every mode.

use crate::checkout::{chain, crates, entries, root_file};
use crate::plan::{Crate, Mode, Printing};
use crate::simulate::{file, foreign, logic, tools};
use crate::world::{Added, World};
use crate::{modes, printing};
use snek::manifest::Manifest;
use std::collections::BTreeMap;

/// All of ours, with nothing to plan yet.
fn ours() -> (World, BTreeMap<String, Crate>) {
    let entries = entries();
    let crates = crates(&entries);
    let world = World {
        logic: logic(),
        tools: tools(),
        root: root_file(),
        entries,
        is_asked: false,
        added: Vec::new(),
    };
    (world, crates)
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
