//! Compares `rattle/kuic_base` with the files of `kuic` that it ports.

mod api;
#[allow(dead_code, reason = "kuic uses all of it")]
#[path = "../../../.tmp/kuic/coding.rs"]
mod coding;
mod harness;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/range_set/mod.rs"]
mod range_set;
#[allow(unused_labels, reason = "Rattle names goals by them")]
#[path = "../../../rattle/kuic_base/src/script.rt"]
mod script;
#[path = "../../../.tmp/kuic/varint.rs"]
mod varint;

// kuic's files name it so.
pub(crate) use varint::VarInt;

use harness::Script;

fn main() {
    harness::run(&[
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
    ]);
}
