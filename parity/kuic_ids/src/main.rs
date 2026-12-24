//! Compares a port with its original, or records what that answers. `parity/words.rs` has what it is told.

fn main() {
    parity_kuic_ids::harness::run(&[("kuic_ids", parity_kuic_ids::SCRIPTS)]);
}
