//! Rust's `rangemap`, with what `rangemap-port` does.

#[path = "../../../../generated/rangemap/tests/upstream/mod.rs"]
mod original;

fn main() {
    parity_size::answer(|_, rest| Some(original::cases(rest).to_le_bytes().to_vec()));
}
