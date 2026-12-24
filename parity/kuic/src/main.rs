//! Compares `rattle/kuic_base` and `rattle/kuic_buffer` with the files of `kuic` that they port, or records what those answer.
//! `parity/words.rs` has what it is told.

use parity_kuic::{BASE, BUFFER, harness};

fn main() {
    harness::run(&[("kuic_base", BASE), ("kuic_buffer", BUFFER)]);
}
