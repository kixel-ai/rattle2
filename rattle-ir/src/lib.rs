//! Reads what `rattle/mirtext` writes of a proven crate: its MIR, and what its public items ask of a caller. Each of our
//! translators starts from this.
//!
//! Only tests check this. Rattle's proof ends at the MIR.
//!
//! - [`proof`] finds the package for a crate's folder, and [`pkg`] reads it to the [`syntax`] of MIR and the [`interface`].
//! - [`parse`] reads MIR that somebody wrote by hand.
//! - [`types`] fills in every generic argument, and [`layout`] says where a type's parts lie in memory.
//! - [`join`] makes one program of two that share crates.
//! - [`arms`] says which arms of a `with_witness` can be reached.
//! - [`marks`] says which statement each mark of `rattle/lines` is of. `rattle_lower::lines` says where that is written.
//! - [`surface`] says which types in a signature can cross to another language, and [`written`] finds the types that signatures name.
//!
//! `mir2rs` and every generated crate build this, so what only other translators need is in `rattle-lower`, which gives the whole
//! program with nothing generic left, and `rattle-typed`, which finds what its pointers lead to.

#![cfg_attr(
    not(test),
    deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)
)]

pub mod arms;
pub mod interface;
mod join;
pub mod layout;
pub mod marks;
pub mod parse;
pub mod pkg;
pub mod proof;
pub mod surface;
pub mod syntax;
pub mod types;
mod words;
pub mod written;
