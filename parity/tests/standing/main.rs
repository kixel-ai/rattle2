//! Compares what `rattle/snek_standing` says of claims, records and axioms with what `snek` says of them.
//!
//! `snek` trusts its own plan, and the Rattle checks it. So the two agree, but that the Rattle says `proven` or `conditional` only of
//! a plan that is the one that `snek` makes for these crates as they are now and in this role, and shows any other as a wrong one.
//! What it takes a crate for comes from the bytes of its files, of which both say the same.

extern crate alloc;

mod axioms;
mod checkout;
#[path = "../plan/crates.rs"]
#[allow(dead_code, reason = "the plan's test uses the rest")]
mod crates;
mod history;
mod liars;
mod ours;
mod question;
#[path = "../schedule/run.rs"]
#[allow(dead_code, reason = "the schedule's test uses the rest")]
mod run;
#[path = "../schedule/scan.rs"]
#[allow(dead_code, reason = "the schedule's test uses the rest")]
mod scan;
#[path = "../../../snek/src/simulate.rs"]
#[allow(dead_code, reason = "`snek`'s own tests use the rest")]
mod simulate;
mod sources;
mod spoiled;
#[path = "../ledger/transcript.rs"]
#[allow(dead_code, reason = "the ledger's test uses the rest")]
mod transcript;

// `simulate.rs` finds these in `snek`, whose tests it belongs to.
use snek::{Digest, answers, ledger, plan, session};
