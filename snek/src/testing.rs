//! What `snek test` decides: which crates each target tests, what each is made of, and what passed. The hash of all that a pass
//! depends on is its key, and what has a key's pass isn't tested again.
//!
//! The text of most of these files is in every key, as anything there can decide what passes. [`targets`] isn't, since a key has
//! the settings of its target instead.

use alloc::string::String;
use alloc::vec::Vec;

pub mod cargo;
pub mod targets;
pub mod verdict;
pub mod workspace;

/// Why something can't be tested, or a pass can't count. It's never the answer of a test.
#[derive(Debug, PartialEq, Eq)]
pub struct Error(pub String);

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

impl core::error::Error for Error {}

/// The hash of these lists, which no others have.
pub fn key(lists: &[Vec<Vec<u8>>]) -> crate::Digest {
    let lists: Vec<_> = lists
        .iter()
        .map(|it| crate::Digest::of_parts(it.iter().map(Vec::as_slice)))
        .collect();
    crate::Digest::of_parts(lists.iter().map(|it| -> &[u8] { it.as_bytes() }))
}
