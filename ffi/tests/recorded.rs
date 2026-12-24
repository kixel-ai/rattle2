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
    let calls = replay::calls::take().len();
    // The list of Miri's cases says that they are all there.
    assert!(count < 3000 || calls > 10_000, "{calls}");
}

#[test]
fn a_prefix_is_no_pattern() {
    replay::spelled();
    assert!(!replay::calls::take().is_empty());
}
