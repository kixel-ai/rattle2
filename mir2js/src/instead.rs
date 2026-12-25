//! MIR of our own in place of some of Rattle's, for what a flat array of slots can't hold. Each function does what the contract of
//! Rattle's own asks. Nothing proves that, so tests check it. All that calls these still comes from Rattle's MIR.
//!
//! - **`Block`**, a node of a `BTreeMap`, keeps its keys and then its values in one block of bytes. Here a block has one type of
//!   value over and over, so ours has a block for the keys and one for the values. Both pointers stay at the first slot, and
//!   `slots` goes on from there itself, so `move_start` has nothing to do. `shortcut` is a distance between the two, which only
//!   `slots` wants. The garbage collector does what `free` is for.
//! - **`swap`** goes through a large value's bytes. Ours moves the value, as Rattle's does with a small one.

use rattle_ir::proof::hash_of;
use rattle_ir::syntax::Program;
use rattle_ir::types::Result;
use rattle_ir::{parse, plant};
use std::fmt::Debug;

const TEXT: &str = include_str!("instead.mir");

/// Rattle's functions that can see into a `Block` have paths that start with this.
const OF_BLOCK: &str = "std::collections::btree_map::block::impl-";

/// The items of Rattle's that `instead.mir` was written for, by the start of a hash of each, and those that can stay beside it.
/// Once Rattle changes one, its contract needs another look.
const KNOWN: [(&str, &str); 16] = [
    ("core::mem::swap", "e84e8670bf22af53"),
    (
        "std::collections::btree_map::block::Block",
        "70ec6cea7cc1addd",
    ),
    (
        "std::collections::btree_map::block::impl-Block-K-V-2::slots",
        "88cf9d04c96b5b5e",
    ),
    (
        "std::collections::btree_map::block::impl-Block-K-V::empty",
        "082a150259f694c3",
    ),
    (
        "std::collections::btree_map::block::impl-Block-K-V::free",
        "42ff0e8d5ad170bb",
    ),
    (
        "std::collections::btree_map::block::impl-Block-K-V::move_start",
        "691eb45c150f4a7b",
    ),
    (
        "std::collections::btree_map::block::impl-Block-K-V::new",
        "faececba1a0475e0",
    ),
    (
        "std::collections::btree_map::block::impl-Block-K-V::shortcut",
        "edb13e36b25e116e",
    ),
    (
        "std::collections::btree_map::block::impl-Block-K-V::slots_mut",
        "9d90a1acf37b51fe",
    ),
    (
        "std::collections::btree_map::block::impl-Block-K-V::slots_mut_by",
        "99bfa220e38cbaf7",
    ),
    (
        "std::collections::btree_map::block::impl-Block-K-V::try_new",
        "c7dc59f719bc7357",
    ),
    // It does nothing.
    (
        "std::collections::btree_map::block::impl-Drop-for-Block-K-V::drop",
        "e08d98f0176d78d8",
    ),
    (
        "std::collections::btree_map::shifting::lower",
        "4c09c8db47ec1d1a",
    ),
    (
        "std::collections::btree_map::shifting::lower_chunks",
        "66a5a1a4d84d94d9",
    ),
    (
        "std::collections::btree_map::shifting::raise",
        "b8cddb268d019669",
    ),
    (
        "std::collections::btree_map::shifting::raise_chunks",
        "e987b00f153a6d2a",
    ),
];

/// Refuses an item that isn't one of [`KNOWN`].
fn check(path: &str, item: &impl Debug) -> Result<()> {
    let own = &hash_of(format!("{item:?}").as_bytes())[..16];
    match KNOWN.contains(&(path, own)) {
        true => Ok(()),
        false => Err(format!(
            "Rattle's {path} is {own}, which `instead.mir` isn't written for"
        )),
    }
}

/// Puts ours in the place of Rattle's, where a program has those.
pub fn put(program: &mut Program) -> Result<()> {
    // Some of a node's keys and values that move over each other in the wrong direction.
    let text =
        plant!(TEXT.to_string(), "js-shift" => TEXT.replace("(_11, _10, _9)", "(_10, _11, _9)"));
    let ours = parse::parse(&text)?;
    for (path, own) in &program.functions {
        if path.starts_with(OF_BLOCK) || ours.functions.contains_key(path) {
            check(path, own)?;
        }
    }
    for (path, item) in ours.definitions {
        if let Some(own) = program.definitions.get_mut(&path) {
            check(&path, own)?;
            *own = item;
        }
    }
    for (path, item) in ours.functions {
        if let Some(own) = program.functions.get_mut(&path) {
            *own = item;
        }
    }
    Ok(())
}
