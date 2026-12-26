//! Tries each axiom of `rattle/native_ffi` on the real function. Rattle takes them on trust, so only this can find a false one.
//!
//! `native_ffi.verdict.axioms` is what the verdict printed. Each `ensures` in it has a check in Rust here, beside its own
//! text, so neither changes without the other. Each function also promises to return, whatever it is given.
#![cfg(unix)]

mod axioms;
mod guarded;
mod provider;
mod tls;
#[cfg(target_os = "linux")]
mod udp;
#[cfg(not(target_os = "linux"))]
mod udp {
    pub const TRIED: &[&str] = &[
        "native_udp::foreign::setup",
        "native_udp::foreign::send",
        "native_udp::foreign::receive",
    ];

    #[test]
    #[ignore = "udp.c needs Linux's UDP_SEGMENT and UDP_GRO, so nothing tries the 3 axioms of native_udp here"]
    fn contracts_hold() {}
}

use std::collections::BTreeSet;

/// A clause of an axiom, or a false one that looks as good, and whether it holds of one call.
struct Clause<Call> {
    text: &'static str,
    holds: fn(&Call) -> bool,
}

/// Checks that the clauses are the axiom's own, that they hold of all calls, and that some call shows that each planted
/// one is false.
fn check<Call>(axiom: &str, clauses: &[Clause<Call>], planted: &[Clause<Call>], calls: &[Call])
where
    Call: std::fmt::Debug,
{
    let written: Vec<String> = clauses.iter().map(|it| it.text.to_owned()).collect();
    assert_eq!(
        axioms::clauses(axiom),
        written,
        "{axiom} has other clauses than its test"
    );
    for Clause { text, holds } in clauses {
        for call in calls {
            assert!(
                holds(call),
                "{axiom} says `{text}`, which is false of {call:?}"
            );
        }
    }
    for Clause { text, holds } in planted {
        assert!(
            !calls.iter().all(holds),
            "no call shows that `{text}` is false"
        );
    }
}

#[test]
fn every_axiom_is_tried() {
    let tried: BTreeSet<&str> = [tls::TRIED, provider::TRIED, udp::TRIED]
        .concat()
        .into_iter()
        .collect();
    let listed = axioms::names();
    assert_eq!(
        listed.iter().map(String::as_str).collect::<BTreeSet<_>>(),
        tried
    );
}
