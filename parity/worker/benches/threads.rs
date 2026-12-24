//! How long a chat message takes to reach all readers, with each worker on a thread of its own, for `just rs-bench
//! worker --wall`. Up to 16 messages overlap, so this is throughput and not latency.

use parity_worker::{DESIGNS, Shape, read, run, sides};
use std::time::Duration;
use swole::{Iterations, bench};

const READERS: usize = 2048;

fn shapes() -> Vec<Shape> {
    let shape = |design| {
        [1, 4, 16].map(|workers| Shape {
            design,
            workers,
            readers: READERS,
        })
    };
    DESIGNS.into_iter().flat_map(shape).collect()
}

/// One message to 2048 readers.
#[bench(args = shapes())]
fn threads(shape: Shape, iterations: Iterations) -> Duration {
    let groups = iterations.get();
    let all = sides(shape.design, shape.workers, shape.readers, groups as usize);
    run(
        all,
        shape.readers,
        groups,
        |_, _| Ok(()),
        || (),
        |(), bytes| read(bytes),
        |()| (),
    )
    .0
}

fn main() {
    swole::main();
}
