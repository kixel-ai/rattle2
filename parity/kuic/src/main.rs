//! Compares `rattle/kuic_base` and `rattle/kuic_buffer` with the files of `kuic` that they port.

use parity_kuic::{BASE, BUFFER, harness};

/// `base` or `buffer`, and then what `harness::run` takes.
fn main() {
    let mut arguments = std::env::args().skip(1);
    let scripts = match arguments.next().as_deref() {
        Some("base") => BASE,
        Some("buffer") => BUFFER,
        it => panic!("`base` or `buffer`, not {it:?}"),
    };
    harness::run(scripts, arguments.next().as_deref());
}
