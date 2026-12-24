//! Compares `rattle/kuic_ids` with the files of `kuic` that it ports.

mod api;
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
#[path = "../../kuic/src/harness.rs"]
mod harness;
#[allow(dead_code, reason = "nothing makes a `Rate`")]
#[path = "../../../.tmp/kuic/limits.rs"]
mod limits;
#[allow(unused_labels, reason = "Rattle names goals by them")]
#[path = "../../../rattle/kuic_ids/src/script.rt"]
mod script;
#[allow(
    dead_code,
    unfulfilled_lint_expectations,
    reason = "kuic uses all of it"
)]
#[path = "../../../.tmp/kuic/shared.rs"]
mod shared;
mod surroundings;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/token.rs"]
mod token;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/config/transport/mod.rs"]
mod transport;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/varint.rs"]
mod varint;

// kuic's files name them so.
pub(crate) use kio::clock::{Instant, Wall};
pub(crate) use limits::{Limits, LimitsError};
pub(crate) use shared::ConnectionId;
pub(crate) use std::time::Duration;
pub(crate) use surroundings::*;
pub(crate) use token::ResetToken;
pub(crate) use varint::VarInt;

use harness::Script;

fn main() {
    let work = std::env::args().nth(1);
    harness::run(
        &[
            Script {
                name: "queue",
                kuic: script::queue_cases,
                port: kuic_ids::queue_cases,
                distinct: 50,
            },
            Script {
                name: "state",
                kuic: script::state_cases,
                port: kuic_ids::state_cases,
                distinct: 50,
            },
            Script {
                name: "generator",
                kuic: script::generator_cases,
                port: kuic_ids::generator_cases,
                distinct: 50,
            },
            Script {
                name: "token",
                kuic: script::token_cases,
                port: kuic_ids::token_cases,
                distinct: 50,
            },
            Script {
                name: "setting",
                kuic: script::setting_cases,
                port: kuic_ids::setting_cases,
                distinct: 50,
            },
            Script {
                name: "rate",
                kuic: script::rate_cases,
                port: kuic_ids::rate_cases,
                distinct: 50,
            },
            Script {
                name: "siphash",
                kuic: script::siphash_cases,
                port: kuic_ids::siphash_cases,
                distinct: 50,
            },
        ],
        work.as_deref(),
    );
}
