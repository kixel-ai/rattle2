//! Compares `rattle/kuic_recovery` with the files of `kuic` that it ports.

#[allow(dead_code, reason = "kuic uses all of it")]
#[path = "../../../.tmp/kuic/cid_generator.rs"]
mod cid_generator;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/cid_queue.rs"]
mod cid_queue;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/coding.rs"]
mod coding;
mod connection;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/frame.rs"]
mod frame;
#[path = "../../kuic/src/harness.rs"]
mod harness;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/limits.rs"]
mod limits;
#[path = "../../../rattle/kuic_recovery/src/own.rt"]
mod own;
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
#[path = "../../../rattle/kuic_recovery/src/script.rt"]
mod script;
#[allow(dead_code, unfulfilled_lint_expectations, reason = "the same")]
#[path = "../../../.tmp/kuic/shared.rs"]
mod shared;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/stream.rs"]
mod stream;
mod surroundings;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/token.rs"]
mod token;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/config/transport/mod.rs"]
mod transport;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/transport_error.rs"]
mod transport_error;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/opened_parameters.rs"]
mod transport_parameters;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/varint.rs"]
mod varint;

// kuic's files name them so.
pub(crate) use connection::api;
pub(crate) use kio::clock::{Instant, Wall};
pub(crate) use kongest as congestion;
pub(crate) use limits::{Limits, LimitsError};
pub(crate) use shared::ConnectionId;
pub(crate) use std::net::SocketAddr;
pub(crate) use std::time::Duration;
pub(crate) use stream::{Dir, Id as StreamId};
pub(crate) use surroundings::*;
pub(crate) use token::ResetToken;
pub(crate) use transport_error::{Code as TransportErrorCode, Error as TransportError};
pub(crate) use varint::VarInt;

use harness::Script;

fn main() {
    let work = std::env::args().nth(1);
    harness::run(
        &[
            Script {
                name: "number",
                kuic: script::number_cases,
                port: kuic_recovery::number_cases,
                distinct: 50,
            },
            Script {
                name: "sent",
                kuic: script::sent_cases,
                port: kuic_recovery::sent_cases,
                distinct: 50,
            },
            Script {
                name: "lost",
                kuic: script::lost_cases,
                port: kuic_recovery::lost_cases,
                distinct: 50,
            },
            Script {
                name: "queue",
                kuic: script::queue_cases,
                port: kuic_recovery::queue_cases,
                distinct: 50,
            },
            Script {
                name: "key",
                kuic: script::key_cases,
                port: kuic_recovery::key_cases,
                distinct: 50,
            },
            Script {
                name: "clock",
                kuic: script::clock_cases,
                port: kuic_recovery::clock_cases,
                distinct: 50,
            },
            Script {
                name: "frequency",
                kuic: script::frequency_cases,
                port: kuic_recovery::frequency_cases,
                distinct: 50,
            },
            Script {
                name: "mtu",
                kuic: script::mtu_cases,
                port: kuic_recovery::mtu_cases,
                distinct: 50,
            },
            Script {
                name: "path",
                kuic: script::path_cases,
                port: kuic_recovery::path_cases,
                distinct: 50,
            },
            Script {
                name: "bandwidth",
                kuic: script::bandwidth_cases,
                port: kuic_recovery::bandwidth_cases,
                distinct: 50,
            },
            Script {
                name: "map",
                kuic: script::map_cases,
                port: kuic_recovery::map_cases,
                distinct: 50,
            },
            Script {
                name: "own",
                kuic: own::own_cases,
                port: kuic_recovery::own_cases,
                distinct: 50,
            },
        ],
        work.as_deref(),
    );
}
