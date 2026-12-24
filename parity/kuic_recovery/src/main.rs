//! Compares a port with its original, or records what that answers. `parity/words.rs` has what it is told.

fn main() {
    parity_kuic_recovery::harness::run(&[("kuic_recovery", parity_kuic_recovery::SCRIPTS)]);
}
