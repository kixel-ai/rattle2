//! Lowers core MIR into the monomorphic program consumed by the backends.
//!
//! This crate depends only on [`rattle_ir`] so lowering stays independent of typed-memory analysis.

#![cfg_attr(
    not(test),
    deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)
)]

pub mod binding;
pub mod export;
pub mod lines;
pub mod mono;
