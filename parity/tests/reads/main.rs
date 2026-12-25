//! Compares what `rattle/snek_reads` makes of what a run read with what `snek` does: a crate from its files, the programs that are left
//! out, the files of an image, and the `sources.sha256` of each program.

extern crate alloc;

#[path = "../maker/checkout.rs"]
#[allow(dead_code, reason = "the test of what makes the plan uses the rest")]
mod checkout;
mod made;
mod ours;
mod question;
#[path = "../../../snek/src/simulate.rs"]
#[allow(dead_code, reason = "`snek`'s own tests use the rest")]
mod simulate;

// `simulate.rs` finds these in `snek`, whose tests it belongs to.
use snek::{Digest, answers, ledger, plan, session};
