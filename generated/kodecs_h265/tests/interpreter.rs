//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of the real `kodecs-h265`, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/kodecs_h265/mir/cases.txt");

record::agree! { CASES, kodecs_h265: stream_cases; stream }
