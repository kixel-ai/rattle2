//! Reads what `rattle/mirtext` writes of a proven crate: its MIR, and what its public items ask of a caller. Each of our
//! translators starts from this.
//!
//! Only tests check this. Rattle's proof ends at the MIR.
//!
//! - [`proof`] finds the package for a crate's folder, and [`pkg`] reads it to the [`syntax`] of MIR and the [`interface`].
//! - [`parse`] reads MIR that somebody wrote by hand.
//! - [`types`] fills in every generic argument, and [`layout`] says where a type's parts lie in memory.
//! - [`typed`] finds what the pointers of a program lead to, for a target whose memory has types.
//! - [`join`] makes one program of two that share crates.
//! - [`arms`] says which arms of a `with_witness` can be reached.
//! - [`marks`] says which statement each mark of `rattle/lines` is of, and [`lines`] where that is written.
//! - [`mono`] is the whole program with nothing generic left, and what each function in it may do. Backends read this alone.
//! - [`export`] says what the public functions of that take and give, and [`binding`] which of them cross to C and from it.
//! - [`surface`] says which types in a signature can cross to another language.

#![cfg_attr(
    not(test),
    deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)
)]

pub mod arms;
pub mod binding;
pub mod export;
pub mod interface;
mod join;
pub mod layout;
pub mod lines;
pub mod marks;
pub mod mono;
pub mod parse;
pub mod pkg;
pub mod proof;
pub mod surface;
pub mod syntax;
pub mod typed;
pub mod types;
mod words;
