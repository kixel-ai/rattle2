//! Writes the C ABI of a proven crate: a header, and the Rust glue under it.
//!
//! Rattle's proof covers the MIR of the crate. All that this writes is only tested.

pub mod abi;
pub mod header;
pub mod ir;
pub mod name;
