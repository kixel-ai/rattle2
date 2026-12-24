//! The C functions that `snek ffi` writes for three proven crates, and for one written by hand. `../test.sh` calls each from C.

include!(concat!(env!("OUT_DIR"), "/boundary/glue.rs"));
#[cfg(feature = "moq_wire")]
include!(concat!(env!("OUT_DIR"), "/moq_wire/glue.rs"));
#[cfg(feature = "slab")]
include!(concat!(env!("OUT_DIR"), "/slab/glue.rs"));

// The glue names a library's items by its crate's name, and this one has no crate of its own.
extern crate self as lent;
#[path = "lent.rs"]
mod by_hand;
pub use by_hand::{Mark, Marks, Page, Tail, Tally, Word, sum_after};
include!(concat!(env!("OUT_DIR"), "/lent/glue.rs"));
