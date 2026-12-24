//! That the exports answer as moq-auth and moq-mux did.

#[expect(
    clippy::field_reassign_with_default,
    clippy::redundant_closure,
    reason = "the file is Rattle too"
)]
#[path = "../../rattle/moq_auth/src/cases.rt"]
mod cases;
#[path = "../../rattle/moq_auth/src/leases.rt"]
mod leases;
#[path = "../replay/mod.rs"]
mod replay;

use replay::api;

#[test]
fn real_crates_agree() {
    let count = replay::recorded();
    assert!(cfg!(miri) || count > 3000, "{count}");
    let calls = replay::calls::take().len();
    assert!(calls > if cfg!(miri) { 100 } else { 10_000 }, "{calls}");
}

#[test]
fn a_prefix_is_no_pattern() {
    replay::spelled();
    assert!(!replay::calls::take().is_empty());
}
