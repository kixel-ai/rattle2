//! What `snek parity` and `snek record` ask of a harness.

pub enum Work {
    /// Compare this many random inputs of each kind.
    Compare(u64),
    /// Print inputs, and what the original answers to them.
    Record,
}

/// The crate and the work of `compare CRATE COUNT` or `record CRATE`.
pub fn asked() -> (String, Work) {
    let words: Vec<_> = std::env::args().skip(1).collect();
    let words: Vec<_> = words.iter().map(String::as_str).collect();
    match words[..] {
        ["compare", name, count] => {
            let count = count.parse().expect("COUNT");
            (name.to_owned(), Work::Compare(count))
        }
        ["record", name] => (name.to_owned(), Work::Record),
        _ => panic!("`compare CRATE COUNT` or `record CRATE`, not {words:?}"),
    }
}
