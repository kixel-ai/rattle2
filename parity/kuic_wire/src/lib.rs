//! Compares `rattle/kuic_wire` with the files of `kuic` that it ports.

mod api;
#[allow(dead_code, reason = "kuic uses all of it")]
#[path = "../../../.tmp/kuic_wire/moq/rs/kuic/src/coding.rs"]
mod coding;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic_wire/moq/rs/kuic/src/frame.rs"]
mod frame;
#[path = "../../kuic/src/harness.rs"]
pub mod harness;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic_wire/moq/rs/kuic/src/packet.rs"]
mod packet;
#[allow(dead_code, unfulfilled_lint_expectations, reason = "the same")]
#[path = "../../../.tmp/kuic_wire/moq/rs/kuic/src/path.rs"]
mod path;
#[allow(dead_code, unused_imports, reason = "the same")]
#[path = "../../../.tmp/kuic_wire/moq/rs/kuic/src/range_set/mod.rs"]
mod range_set;
#[allow(unused_labels, reason = "Rattle names goals by them")]
#[path = "../../../rattle/kuic_wire/src/script.rt"]
mod script;
#[allow(
    dead_code,
    unfulfilled_lint_expectations,
    reason = "kuic uses all of it"
)]
#[path = "../../../.tmp/kuic_wire/moq/rs/kuic/src/shared.rs"]
mod shared;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic_wire/moq/rs/kuic/src/stream.rs"]
mod stream;
mod surroundings;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic_wire/moq/rs/kuic/src/transport_error.rs"]
mod transport_error;
// With `reserved.rs` at its end.
#[allow(dead_code, reason = "kuic uses all of it")]
#[path = "../../../.tmp/kuic_wire/moq/rs/kuic/src/opened_parameters.rs"]
mod transport_parameters;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic_wire/moq/rs/kuic/src/varint.rs"]
mod varint;

// kuic's files name them so.
pub(crate) use shared::ConnectionId;
pub(crate) use stream::{Dir, Id as StreamId};
pub(crate) use surroundings::*;
pub(crate) use transport_error::{Code as TransportErrorCode, Error as TransportError};
pub(crate) use varint::VarInt;

use harness::Script;

/// What kuic's own code answers, and what the port does.
pub const SCRIPTS: &[Script] = &[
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
];
