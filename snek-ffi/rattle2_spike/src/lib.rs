//! What the README calls from Python. `api.json` is its `Api`, as the collector would have it, since this wrapper isn't Rattle's.

/// Adds up the bytes.
pub fn sum(bytes: &[u8]) -> u64 {
    // Rattle proved this conversion too. It takes any slice of up to 2^56 bytes, and so any that fits in memory.
    let bytes = spike::Summable::try_from(bytes).expect("fewer than 2^56 bytes");
    spike::sum_of(bytes)
}
