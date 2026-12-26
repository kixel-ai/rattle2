//! What 1024 spectral lines cost in each book, as `books.rs` says.

use parity_aac::books::{Work, cases, run, work};
use swole::bench;

#[bench(args = cases(), setup = work)]
fn lines(it: &mut Work) -> i32 {
    run(it)
}

fn main() {
    swole::main();
}
