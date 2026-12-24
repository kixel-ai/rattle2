//! What a relay does for each message that a viewer of a chat track gets, for `just rs-bench worker`.

use moq_net::designs::Design;
use parity_relay::Relay;
use std::fmt;
use swole::bench;

const WORKERS: [usize; 3] = [1, 4, 16];
/// In all, and not for each worker.
const VIEWERS: [usize; 2] = [64, 512];
/// A viewer's records are settled once in so many, so each call has that once.
const FRAMES: usize = 64;

#[derive(Clone, Copy)]
struct Case {
    design: Design,
    workers: usize,
    viewers: usize,
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{}/{}w/{}v",
            self.design.name(),
            self.workers,
            self.viewers
        )
    }
}

fn cases() -> Vec<Case> {
    let mut all = Vec::new();
    for viewers in VIEWERS {
        for design in Design::ALL {
            all.extend(WORKERS.map(|workers| Case {
                design,
                workers,
                viewers,
            }));
        }
    }
    all
}

fn relay(case: Case) -> Relay {
    let mut it = Relay::new(case.design, case.workers, case.viewers);
    it.frames(FRAMES);
    // Else this would count moq-net's own path under another name.
    let expected = if case.design == Design::MoqNet {
        0.0
    } else {
        1.0
    };
    assert_eq!(it.share(FRAMES), expected, "{case}");
    it
}

/// 64 messages to all viewers. The publisher and the viewers aren't counted.
#[bench(args = cases(), setup = relay, items = |case: Case| FRAMES * case.viewers)]
fn chat(it: &mut Relay) {
    it.frames(FRAMES);
}

fn main() {
    swole::main();
}
