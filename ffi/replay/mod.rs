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

/// Runs the recorded inputs of each script. Miri runs some.
pub fn recorded() {
    let auth = include_str!("../../rattle/moq_auth/mir/cases.txt");
    let mux = include_str!("../../rattle/moq_mux_core/mir/cases.txt");
    let scripts = ["claims", "text", "grant", "wire", "lease"].map(|it| (auth, it));
    let more = ["annexb", "av1", "fmp4", "times"].map(|it| (mux, it));
    for (cases, script) in scripts.into_iter().chain(more) {
        record::replay(cases, &format!("{script}_cases"), |input| {
            answer(script, input).iter().fold(1, |hash, it| {
                hash.wrapping_mul(31).wrapping_add((*it).into())
            })
        });
    }
}
