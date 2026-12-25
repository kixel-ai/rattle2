//! The Rust that `mir2rs` calls in place of a Rattle crate that only stands in for it. The `[rs.stand-ins]` of a `snek.toml` names the module.
//!
//! A proof trusts what the Rattle crate's contract says of this Rust. Tests compare the two.

pub mod clock;
pub mod codec;
pub mod provider;
