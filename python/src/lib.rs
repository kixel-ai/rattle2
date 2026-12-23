//! What Python can call. rust2 writes the binding.

/// Adds up the bytes.
pub fn sum(bytes: &[u8]) -> u64 {
    // Rattle proved this conversion too. It takes any slice of up to 2^56 bytes, and so any that fits in memory.
    let bytes = spike::Summable::try_from(bytes).expect("fewer than 2^56 bytes");
    spike::sum_of(bytes)
}
