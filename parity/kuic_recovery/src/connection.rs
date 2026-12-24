//! The files of `kuic` that only its connection can name, with what they take from the rest of it, and the doors that the scripts use.

#[allow(
    dead_code,
    unused_imports,
    unfulfilled_lint_expectations,
    reason = "kuic uses all of it"
)]
#[path = "../../../.tmp/kuic_recovery/moq/rs/kuic/src/connection/ack_frequency.rs"]
mod ack_frequency;
pub(crate) mod api;
#[allow(
    dead_code,
    unused_imports,
    unfulfilled_lint_expectations,
    reason = "kuic uses all of it"
)]
#[path = "../../../.tmp/kuic_recovery/moq/rs/kuic/src/connection/assembler.rs"]
mod assembler;
#[allow(
    dead_code,
    unused_imports,
    unfulfilled_lint_expectations,
    reason = "kuic uses all of it"
)]
#[path = "../../../.tmp/kuic_recovery/moq/rs/kuic/src/connection/bandwidth_probe.rs"]
mod bandwidth_probe;
#[allow(
    dead_code,
    unused_imports,
    unfulfilled_lint_expectations,
    reason = "kuic uses all of it"
)]
#[path = "../../../.tmp/kuic_recovery/moq/rs/kuic/src/connection/keep_alive.rs"]
mod keep_alive;
#[allow(
    dead_code,
    unused_imports,
    unfulfilled_lint_expectations,
    reason = "kuic uses all of it"
)]
#[path = "../../../.tmp/kuic_recovery/moq/rs/kuic/src/connection/lost_packets.rs"]
mod lost_packets;
#[allow(
    dead_code,
    unused_imports,
    unfulfilled_lint_expectations,
    reason = "kuic uses all of it"
)]
#[path = "../../../.tmp/kuic_recovery/moq/rs/kuic/src/connection/mtud.rs"]
mod mtud;
#[allow(
    dead_code,
    unused_imports,
    unfulfilled_lint_expectations,
    reason = "kuic uses all of it"
)]
#[path = "../../../.tmp/kuic_recovery/moq/rs/kuic/src/connection/packet_crypto.rs"]
mod packet_crypto;
#[allow(
    dead_code,
    unused_imports,
    unfulfilled_lint_expectations,
    reason = "kuic uses all of it"
)]
#[path = "../../../.tmp/kuic_recovery/moq/rs/kuic/src/connection/paths.rs"]
mod paths;
#[allow(
    dead_code,
    unused_imports,
    unfulfilled_lint_expectations,
    reason = "kuic uses all of it"
)]
#[path = "../../../.tmp/kuic_recovery/moq/rs/kuic/src/connection/receive_timestamps.rs"]
mod receive_timestamps;
mod route;
#[allow(
    dead_code,
    unused_imports,
    unfulfilled_lint_expectations,
    reason = "kuic uses all of it"
)]
#[path = "../../../.tmp/kuic_recovery/moq/rs/kuic/src/connection/sent_packets.rs"]
mod sent_packets;
#[allow(
    dead_code,
    unused_imports,
    unfulfilled_lint_expectations,
    reason = "kuic uses all of it"
)]
#[path = "../../../.tmp/kuic_recovery/moq/rs/kuic/src/connection/slots.rs"]
mod slots;
#[allow(
    dead_code,
    unused_imports,
    unfulfilled_lint_expectations,
    reason = "kuic uses all of it"
)]
#[path = "../../../.tmp/kuic_recovery/moq/rs/kuic/src/connection/opened_spaces.rs"]
mod spaces;
#[allow(
    dead_code,
    unused_imports,
    unfulfilled_lint_expectations,
    reason = "kuic uses all of it"
)]
#[path = "../../../.tmp/kuic_recovery/moq/rs/kuic/src/connection/state.rs"]
mod state;
#[allow(
    dead_code,
    unused_imports,
    unfulfilled_lint_expectations,
    reason = "kuic uses all of it"
)]
#[path = "../../../.tmp/kuic_recovery/moq/rs/kuic/src/connection/stats.rs"]
mod stats;
mod streams;
#[allow(
    dead_code,
    unused_imports,
    unfulfilled_lint_expectations,
    reason = "kuic uses all of it"
)]
#[path = "../../../.tmp/kuic_recovery/moq/rs/kuic/src/connection/timer.rs"]
mod timer;

use paths::PathData;
use route::Route;
use spaces::SentPacket;
use stats::PathStats;
use streams::StreamsState;

use crate::Instant;

/// `kuic` drops older probes than its last 32.
const MAX_TRACKED_PROBES: usize = 32;

/// What holds data back.
#[derive(Copy, Clone, Debug)]
enum CongestionLimit {
    Window,
    Pacing { until: Instant },
}

pub(crate) mod qlog {
    pub(crate) struct QlogSink;

    impl From<Option<crate::transport::qlog::Stream>> for QlogSink {
        fn from(_: Option<crate::transport::qlog::Stream>) -> Self {
            Self
        }
    }
}

/// The parts of a connection that the bandwidth probe reads.
struct Conn<R: Route> {
    bandwidth_probe: bandwidth_probe::BandwidthProbe,
    state: Established,
    spaces: spaces::PacketSpaces,
    paths: R::Paths,
    streams: StreamsState,
}

struct Established;

impl Established {
    fn is_established(&self) -> bool {
        true
    }
}
