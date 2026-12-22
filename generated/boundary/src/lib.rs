//! `boundary`, which `mir2rs` translated from MIR that Rattle proved. Only tests check the translation.

#[rustfmt::skip]
mod api;
#[rustfmt::skip]
mod mir;
mod rt;

pub use api::*;
