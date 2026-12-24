//! Compares as many random inputs as it is told, or records answers. See the library.

fn main() {
    parity_kuic_recovery::harness::run(
        parity_kuic_recovery::SCRIPTS,
        std::env::args().nth(1).as_deref(),
    );
}
