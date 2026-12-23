//! The translated `rangemap`, by its cases: sets and maps of both kinds of ranges.

fn main() {
    parity_size::answer(|_, rest| {
        Some(
            translated_rangemap::rangemap_cases(rest)
                .to_le_bytes()
                .to_vec(),
        )
    });
}
