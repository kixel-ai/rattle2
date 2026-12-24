//! What a packet costs in the translation, beside `kuic`'s own code, for `just rs-bench kuic_recovery`.
//!
//! Each flow runs with some packets and with twice as many. The difference is what each packet costs once the flow is steady, with
//! what the script around it does, which is the same on both sides.

use std::fmt;

use parity_kuic_recovery::flow;
use swole::bench;

const PACKETS: u64 = 4096;

#[derive(Clone, Copy)]
enum By {
    Kuic,
    Port,
}

/// What goes on, but for how many packets there are.
#[derive(Clone, Copy)]
enum Flow {
    Sending {
        in_flight: u64,
        /// One in so many is lost, or none.
        lost: u64,
        has_data: bool,
    },
    Receiving,
}

const FLOWS: [(&str, Flow); 5] = [
    ("10 in flight", sending(10, 0, true)),
    ("1000 in flight", sending(1000, 0, true)),
    ("1000 in flight, 1 in 10 lost", sending(1000, 10, true)),
    ("1000 in flight, no data", sending(1000, 0, false)),
    ("received", Flow::Receiving),
];

const fn sending(in_flight: u64, lost: u64, has_data: bool) -> Flow {
    Flow::Sending {
        in_flight,
        lost,
        has_data,
    }
}

#[derive(Clone, Copy)]
struct Case {
    name: &'static str,
    flow: Flow,
    packets: u64,
    by: By,
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let by = match self.by {
            By::Kuic => "kuic",
            By::Port => "port",
        };
        write!(f, "{}/{}/{by}", self.name, self.packets)
    }
}

fn cases() -> impl Iterator<Item = Case> {
    FLOWS.into_iter().flat_map(|(name, flow)| {
        [PACKETS, 2 * PACKETS].into_iter().flat_map(move |packets| {
            [By::Kuic, By::Port].map(|by| Case {
                name,
                flow,
                packets,
                by,
            })
        })
    })
}

#[bench(args = cases().collect::<Vec<_>>())]
fn packets(it: Case) -> u64 {
    match (it.flow, it.by) {
        (Flow::Receiving, By::Kuic) => flow::receiving(it.packets),
        (Flow::Receiving, By::Port) => kuic_recovery::receiving(it.packets),
        (
            Flow::Sending {
                in_flight,
                lost,
                has_data,
            },
            by,
        ) => match by {
            By::Kuic => flow::sending(it.packets, in_flight, lost, has_data),
            By::Port => kuic_recovery::sending(it.packets, in_flight, lost, has_data),
        },
    }
}

fn main() {
    // Both have to do the same work.
    for it in cases() {
        let [kuic, port] = [By::Kuic, By::Port].map(|by| packets(Case { by, ..it }));
        assert_eq!(kuic, port, "{it}");
    }
    swole::main();
}
