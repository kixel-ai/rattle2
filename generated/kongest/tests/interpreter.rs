//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote. Both run the same
//! source, and here it calls only the safe functions.

use kongest::{Bbr3, Cubic, Delivery, Losses, Metrics, Pacer, Packet, Path, Time};

#[path = "../../../rattle/kongest/facade/src/cases.rt"]
#[rustfmt::skip]
mod cases;

const CASES: &str = include_str!("../../../rattle/kongest/facade/mir/cases.txt");

record::agree! { CASES, cases: kongest_cases }
