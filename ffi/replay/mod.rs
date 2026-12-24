//! Runs the scripts that `parity/auth` and `parity/mux` run on the real crates, on what `rattle2-moq` exports. An answer that
//! the real crate gave too shows that the exports mean the same. Each call is kept, for the other languages to repeat.
//!
//! The scripts call `crate::api`, so a crate that uses this has an `api` that is `replay::api`, and `cases` and `leases` that are moq-auth's.

pub mod api;
mod auth;
pub mod calls;
#[expect(
    clippy::manual_is_multiple_of,
    reason = "the file is Rattle too, which has no `is_multiple_of`"
)]
#[path = "../../rattle/moq_mux_core/src/cases.rt"]
mod media;
mod mux;

use crate::{cases, leases};
pub use auth::spelled;

/// What a script answers.
pub fn answer(script: &str, input: &[u8]) -> Vec<u8> {
    match script {
        "claims" => cases::claims(input).into_bytes(),
        "text" => cases::text(input).into_bytes(),
        "grant" => cases::grant(input).into_bytes(),
        "wire" => cases::wire(input).into_bytes(),
        "lease" => leases::lease(input).into_bytes(),
        "annexb" => media::annexb(input),
        "av1" => media::av1(input),
        "fmp4" => media::fmp4(input),
        "times" => media::times(input),
        other => panic!("{other} is new"),
    }
}

pub fn unhex(text: &str) -> Vec<u8> {
    let pairs = text.as_bytes().chunks(2);
    pairs
        .map(|it| std::str::from_utf8(it).expect("ASCII"))
        .map(|it| u8::from_str_radix(it, 16).expect("hexadecimal"))
        .collect()
}

/// Runs each recorded input, and says how many there were.
pub fn recorded() -> usize {
    let files = [
        include_str!("../../rattle/moq_auth/moq.txt"),
        include_str!("../../rattle/moq_mux_core/moq.txt"),
    ];
    let mut count = 0;
    let lines = files.into_iter().flat_map(|it| it.lines().enumerate());
    // Miri takes few of them, and some of each script.
    for (_, line) in lines.filter(|(index, it)| !cfg!(miri) || index % 24 == 5 && it.len() < 300) {
        let parts: Vec<_> = line.split(' ').collect();
        let [script, input, hash] = parts[..] else {
            panic!("{line} hasn't three parts");
        };
        let answer = answer(script, &unhex(input));
        let answer = answer.iter().fold(1_u64, |hash, it| {
            hash.wrapping_mul(31).wrapping_add((*it).into())
        });
        assert_eq!(answer.to_string(), hash, "{line}");
        count += 1;
    }
    count
}
