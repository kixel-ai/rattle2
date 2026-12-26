//! What a translator to a target whose memory has types needs, as `mir2js` and `mir2wasmgc` do. MIR's pointers have no type.
//!
//! - [`flow`] gives each unrelated use of a local a variable of its own.
//! - [`vars`] finds what each pointer leads to.
//! - [`facts`] knows how a number of bytes came about.
//! - [`instead`] has MIR in place of what mixes types in one block of memory.
//! - [`fold`] finds the functions that do the same.

#![cfg_attr(
    not(test),
    deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)
)]

pub mod facts;
pub mod flow;
pub mod fold;
pub mod instead;
pub mod vars;
