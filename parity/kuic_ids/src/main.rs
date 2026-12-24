//! Compares as many random inputs as it is told, or records answers. See the library.

fn main() {
    parity_kuic_ids::harness::run(parity_kuic_ids::SCRIPTS, std::env::args().nth(1).as_deref());
}
