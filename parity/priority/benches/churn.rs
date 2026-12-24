//! What moq-net's own priority queue and the translation of its port cost, for `just rs-bench moq_priority`.

use std::fmt;
use swole::bench;

#[derive(Clone, Copy)]
struct Case {
    /// How many are open at once.
    streams: usize,
    name: &'static str,
    churn: fn(usize, u64) -> u64,
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}/{}", self.streams, self.name)
    }
}

fn all() -> Vec<Case> {
    let both: [(_, fn(usize, u64) -> u64); 2] = [
        ("moq", parity_priority::cases::churn),
        ("port", port::churn),
    ];
    let each = |streams| {
        both.map(|(name, churn)| Case {
            streams,
            name,
            churn,
        })
    };
    [16, 200, 1000].into_iter().flat_map(each).collect()
}

/// Opens as many streams, and then 1,000 more, each of which closes the oldest.
#[bench(args = all())]
fn churn(case: Case) -> u64 {
    (case.churn)(case.streams, case.streams as u64 + 1000)
}

fn main() {
    swole::main();
}
