//! Compares `rattle/kuic_wire` with the files of `kuic` that it ports.

mod api;
#[allow(dead_code, reason = "kuic uses all of it")]
#[path = "../../../.tmp/kuic/coding.rs"]
mod coding;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/frame.rs"]
mod frame;
#[path = "../../kuic/src/harness.rs"]
mod harness;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/packet.rs"]
mod packet;
#[allow(dead_code, unfulfilled_lint_expectations, reason = "the same")]
#[path = "../../../.tmp/kuic/path.rs"]
mod path;
#[allow(dead_code, unused_imports, reason = "the same")]
#[path = "../../../.tmp/kuic/range_set/mod.rs"]
mod range_set;
#[allow(unused_labels, reason = "Rattle names goals by them")]
#[path = "../../../rattle/kuic_wire/src/script.rt"]
mod script;
#[allow(
    dead_code,
    unfulfilled_lint_expectations,
    reason = "kuic uses all of it"
)]
#[path = "../../../.tmp/kuic/shared.rs"]
mod shared;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/stream.rs"]
mod stream;
mod surroundings;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/transport_error.rs"]
mod transport_error;
// With `reserved.rs` at its end.
#[allow(dead_code, reason = "kuic uses all of it")]
#[path = "../../../.tmp/kuic/opened_parameters.rs"]
mod transport_parameters;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/varint.rs"]
mod varint;

// kuic's files name them so.
pub(crate) use shared::ConnectionId;
pub(crate) use stream::{Dir, Id as StreamId};
pub(crate) use surroundings::*;
pub(crate) use transport_error::{Code as TransportErrorCode, Error as TransportError};
pub(crate) use varint::VarInt;

use harness::Script;

fn main() {
    let work = std::env::args().nth(1);
    harness::run(
        &[
            Script {
                name: "frames",
                kuic: script::frames_cases,
                port: kuic_wire::frames_cases,
                distinct: 50,
            },
            Script {
                name: "writes",
                kuic: script::writes_cases,
                port: kuic_wire::writes_cases,
                distinct: 50,
            },
            Script {
                name: "packets",
                kuic: script::packets_cases,
                port: kuic_wire::packets_cases,
                distinct: 50,
            },
            Script {
                name: "parameters",
                kuic: script::parameters_cases,
                port: kuic_wire::parameters_cases,
                distinct: 50,
            },
        ],
        work.as_deref(),
    );
}
