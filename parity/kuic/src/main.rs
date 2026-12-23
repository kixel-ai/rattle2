//! Compares `rattle/kuic_base` and `rattle/kuic_buffer` with the files of `kuic` that they port.

mod harness;

use harness::Script;
use parity_kuic::{buffer_script, script};

const BASE: &[Script] = &[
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
const BUFFER: &[Script] = &[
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

/// `base` or `buffer`, and then what `harness::run` takes.
fn main() {
    let mut arguments = std::env::args().skip(1);
    let scripts = match arguments.next().as_deref() {
        Some("base") => BASE,
        Some("buffer") => BUFFER,
        it => panic!("`base` or `buffer`, not {it:?}"),
    };
    harness::run(scripts, arguments.next().as_deref());
}
