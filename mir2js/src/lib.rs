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
//! - [`config`] reads what a crate exports, [`module`] finds each of those, and [`describe`] says what they take and give.
//! - [`library`] is the package that all others import, and [`shell`] what JavaScript calls with a `Vec` or a `String`.

#![cfg_attr(
    not(test),
    deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)
)]

mod body;
mod bounds;
mod config;
mod describe;
mod element;
mod emit;
mod facts;
mod flow;
mod fold;
mod form;
mod instead;
mod library;
mod lines;
mod module;
mod ops;
#[cfg(feature = "planted")]
mod planted;
mod range;
mod runtime;
mod shell;
mod vars;

pub use config::{Exports, OfVec, Output, Package, Source, generate, translate, write};
pub use describe::{Described, Description, Function, Holds, Is, Member, Place};
pub use shell::Piece;
