//! Compares `rattle/kuic_recovery` with the files of `kuic` that it ports.

#[path = "../../kuic/src/harness.rs"]
mod harness;

use harness::Script;
use parity_kuic_recovery::{own, script};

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
                name: "seal",
                kuic: script::seal_cases,
                port: kuic_recovery::seal_cases,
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
