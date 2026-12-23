//! The files of `kuic` that `rattle/kuic_base` and `rattle/kuic_buffer` port, and the scripts that run them. They are a
//! library because `benches` would build them for `kuic`'s own tests, which aren't here.

mod api;
#[allow(unused_labels, reason = "Rattle names goals by them")]
#[path = "../../../rattle/kuic_buffer/src/script.rt"]
pub mod buffer_script;
pub mod buffers;
#[allow(dead_code, reason = "kuic uses all of it")]
#[path = "../../../.tmp/kuic/coding.rs"]
mod coding;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/range_set/mod.rs"]
mod range_set;
#[allow(unused_labels, reason = "Rattle names goals by them")]
#[path = "../../../rattle/kuic_base/src/script.rt"]
pub mod script;
#[path = "../../../.tmp/kuic/varint.rs"]
mod varint;

// kuic's files name it so.
pub(crate) use varint::VarInt;
