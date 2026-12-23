//! What the programs in `bin/` share. Each does the same with a crate that `mir2rs` translated or with the one it ports, so
//! that `size.sh` can compare how large they get. They read their input, or LLVM would know the answers.

use std::io::{Read, Write};

/// All of stdin.
pub fn input() -> Vec<u8> {
    let mut bytes = Vec::new();
    std::io::stdin().read_to_end(&mut bytes).expect("stdin");
    bytes
}

/// Answers `run` for the input's first byte and the rest of it.
pub fn answer(run: impl FnOnce(u8, &[u8]) -> Option<Vec<u8>>) {
    let input = input();
    let Some((first, rest)) = input.split_first() else {
        return;
    };
    if let Some(answer) = run(*first, rest) {
        std::io::stdout().write_all(&answer).expect("stdout");
    }
}
