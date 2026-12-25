//! Reads what `rattle/mirtext` prints of a proven crate: its MIR, and what its public items ask of a caller. Each of our
//! translators starts from this.
//!
//! Only tests check this. Rattle's proof ends at the MIR.
//!
//! - [`proof`] finds both texts for a crate's folder, and refuses those of two proofs.
//! - [`parse`] reads the MIR to the [`syntax`].
//! - [`types`] fills in every generic argument, and [`layout`] says where a type's parts lie in memory.
//! - [`typed`] finds what the pointers of a program lead to, for a target whose memory has types.
//! - [`join`] makes one program of two that share crates.
//! - [`arms`] says which arms of a `with_witness` can be reached.
//! - [`marks`] says which statement each mark of `rattle/lines` is of, and [`lines`] where that is written.
//! - [`interface`] reads the public items, and [`surface`] the types in their signatures.

#![cfg_attr(
    not(test),
    deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)
)]

#[macro_use]
pub mod planted;

pub mod arms;
pub mod interface;
mod join;
pub mod layout;
pub mod lines;
pub mod marks;
pub mod parse;
pub mod proof;
pub mod surface;
pub mod syntax;
pub mod typed;
pub mod types;
