//! Translates the MIR that `rattle/mirtext` prints to strict TypeScript, which a bundler can shake.
//!
//! Only tests check this. It refuses what it has no rule for, and names it.
//!
//! - [`form`] says which JavaScript variables hold a value, and which slots of a block of memory.
//! - [`flow`] gives each unrelated use of a local a variable of its own.
//! - [`facts`] knows how a number of bytes came about.
//! - [`vars`] finds what each pointer leads to.
//! - [`bounds`] finds which wide integers are always plain numbers, from what [`range`] says of each operator.
//! - [`body`] writes a function, [`ops`] an operator, and [`emit`] all that the exports need.
//! - [`config`] reads what a crate exports, and [`describe`] says what the exports take and give.

#![cfg_attr(
    not(test),
    deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)
)]

mod body;
mod bounds;
mod config;
mod describe;
mod emit;
mod facts;
mod flow;
mod form;
mod lines;
mod ops;
#[cfg(feature = "planted")]
mod planted;
mod range;
mod runtime;
mod vars;

pub use config::{Output, exports, generate, translate, write};
pub use describe::{Described, Description, Function, Holds, Is, Member, Place};
