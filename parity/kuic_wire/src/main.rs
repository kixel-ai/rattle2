//! Compares a port with its original, or records what that answers. `parity/words.rs` has what it is told.

fn main() {
    parity_kuic_wire::harness::run(&[("kuic_wire", parity_kuic_wire::SCRIPTS)]);
}
