//! The C functions that `snek ffi` writes for three crates. `../test.sh` calls each from C.

include!(concat!(env!("OUT_DIR"), "/boundary/glue.rs"));
include!(concat!(env!("OUT_DIR"), "/moq_wire/glue.rs"));
include!(concat!(env!("OUT_DIR"), "/slab/glue.rs"));
