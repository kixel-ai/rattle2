//! The files of `kuic` that `rattle/kuic_base` and `rattle/kuic_buffer` port, and the scripts that run them. They are a
//! library because `benches` would build them for `kuic`'s own tests, which aren't here.

mod api;
#[allow(unused_labels, reason = "Rattle names goals by them")]
#[path = "../../../rattle/kuic_buffer/src/script.rt"]
pub mod buffer_script;
pub mod buffers;
#[allow(dead_code, reason = "kuic uses all of it")]
#[path = "../../../.tmp/kuic/moq/rs/kuic/src/coding.rs"]
mod coding;
pub mod harness;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/moq/rs/kuic/src/range_set/mod.rs"]
mod range_set;
#[allow(unused_labels, reason = "Rattle names goals by them")]
#[path = "../../../rattle/kuic_base/src/script.rt"]
pub mod script;
#[path = "../../../.tmp/kuic/moq/rs/kuic/src/varint.rs"]
mod varint;

// kuic's files name it so.
pub(crate) use varint::VarInt;

use harness::Script;

pub const BASE: &[Script] = &[
    Script {
        name: "sets",
        kuic: script::sets_cases,
        port: kuic_base::sets_cases,
        distinct: 90,
    },
    Script {
        name: "varint",
        kuic: script::varint_cases,
        port: kuic_base::varint_cases,
        distinct: 90,
    },
    Script {
        name: "codec",
        kuic: script::codec_cases,
        port: kuic_base::codec_cases,
        distinct: 90,
    },
];

pub const BUFFER: &[Script] = &[
    Script {
        name: "assembler",
        kuic: buffer_script::assembler_cases,
        port: kuic_buffer::assembler_cases,
        distinct: 90,
    },
    Script {
        name: "send_buffer",
        kuic: buffer_script::send_buffer_cases,
        port: kuic_buffer::send_buffer_cases,
        distinct: 90,
    },
];
