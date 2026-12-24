//! What moq-net's own priority queue and the translation of its port cost, for `just priority-sim`. Between them is moq's
//! file on our stand-ins for `kio` and `slab`.

use parity_priority::{real, stand_ins};
use std::fmt;
use swole::bench;

#[derive(Clone, Copy, Debug)]
enum By {
    Moq,
    StandIns,
    Port,
}

#[derive(Clone, Copy)]
struct Case {
    /// How many are open at once.
    streams: usize,
    by: By,
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}/{:?}", self.streams, self.by)
    }
}

fn all() -> Vec<Case> {
    let each = |streams| [By::Moq, By::StandIns, By::Port].map(|by| Case { streams, by });
    [16, 200, 1000].into_iter().flat_map(each).collect()
}

/// Opens as many streams, and then 1,000 more, each of which closes the oldest.
#[bench(args = all())]
fn churn(case: Case) -> u64 {
    let steps = case.streams as u64 + 1000;
    match case.by {
        By::Moq => real::cases::churn(case.streams, steps),
        By::StandIns => stand_ins::cases::churn(case.streams, steps),
        By::Port => moq_priority::churn(case.streams, steps),
    }
}

fn main() {
    swole::main();
}
