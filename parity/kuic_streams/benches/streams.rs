//! What a packet costs in the translation, beside `kuic`'s own code, for `just rs-bench kuic_streams`.
//!
//! Each flow runs with some packets and with twice as many. The difference is what each packet costs both endpoints once the flow
//! is steady, with what the script around them does, which is the same on both sides.

use std::fmt;
use std::sync::atomic::Ordering;

use swole::bench;

/// `kuic`'s own endpoints.
#[path = "."]
mod original {
    use kuic::edge;
    #[path = "flow.rs"]
    pub(crate) mod flow;
}

/// Those of the port.
#[path = "."]
mod ported {
    use port as edge;
    #[allow(clippy::duplicate_mod, reason = "each has its own endpoints")]
    #[path = "flow.rs"]
    pub(crate) mod flow;
}

const PACKETS: u64 = 4096;

#[derive(Clone, Copy)]
enum By {
    Kuic,
    Port,
}

#[derive(Clone, Copy)]
pub(crate) enum Work {
    /// So many streams stay open, and take turns.
    Long(u64),
    /// Each packet is a stream of its own.
    Short,
    Datagrams,
}

#[derive(Clone, Copy)]
pub(crate) struct Flow {
    work: Work,
    packets: u64,
    /// How many packets the sender didn't hear of yet.
    in_flight: usize,
    /// One in so many is lost, or none.
    lost: u64,
}

const fn flow(work: Work, in_flight: usize, lost: u64) -> Flow {
    Flow {
        work,
        packets: PACKETS,
        in_flight,
        lost,
    }
}

const FLOWS: [(&str, Flow); 10] = [
    ("1 stream", flow(Work::Long(1), 10, 0)),
    ("1 stream, 1000 in flight", flow(Work::Long(1), 1000, 0)),
    (
        "1 stream, 1000 in flight, 1 in 10 lost",
        flow(Work::Long(1), 1000, 10),
    ),
    ("1000 streams", flow(Work::Long(1000), 10, 0)),
    (
        "1000 streams, 1000 in flight, 1 in 10 lost",
        flow(Work::Long(1000), 1000, 10),
    ),
    ("a stream each", flow(Work::Short, 10, 0)),
    ("a stream each, 1000 in flight", flow(Work::Short, 1000, 0)),
    (
        "a stream each, 1000 in flight, 1 in 10 lost",
        flow(Work::Short, 1000, 10),
    ),
    ("datagrams", flow(Work::Datagrams, 10, 0)),
    (
        "datagrams, 1000 in flight, 1 in 10 lost",
        flow(Work::Datagrams, 1000, 10),
    ),
];

#[derive(Clone, Copy)]
struct Case {
    name: &'static str,
    flow: Flow,
    by: By,
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let by = match self.by {
            By::Kuic => "kuic",
            By::Port => "port",
        };
        write!(f, "{}/{}/{by}", self.name, self.flow.packets)
    }
}

fn cases() -> impl Iterator<Item = Case> {
    FLOWS.into_iter().flat_map(|(name, flow)| {
        [PACKETS, 2 * PACKETS].into_iter().flat_map(move |packets| {
            let flow = Flow { packets, ..flow };
            [By::Kuic, By::Port].map(|by| Case { name, flow, by })
        })
    })
}

#[bench(args = cases().collect::<Vec<_>>())]
fn packets(it: Case) -> (u64, u64) {
    match it.by {
        By::Kuic => original::flow::run(it.flow),
        By::Port => ported::flow::run(it.flow),
    }
}

fn main() {
    // Their windows never fill.
    kuic::edge::COUNTS_SLABS.store(false, Ordering::Relaxed);
    // Both have to do the same work.
    for it in cases() {
        let [kuic, port] = [By::Kuic, By::Port].map(|by| packets(Case { by, ..it }));
        assert_eq!(kuic, port, "{it}");
    }
    swole::main();
}
