//! What a frame costs in each filterbank, as `frames.rs` says.

use parity_aac::frames::{Work, cases, run, work};
use swole::bench;

#[bench(args = cases(), setup = work)]
fn filterbanks(it: &mut Work) -> f32 {
    run(it)
}

fn main() {
    swole::main();
}
