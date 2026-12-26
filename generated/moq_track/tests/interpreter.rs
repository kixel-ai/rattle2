//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq-net's own cache and track, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/moq_track/mir/cases.txt");

record::agree! { CASES, moq_track: ahead_cases asked_cases datagram_cases heads_cases late_cases moves_cases engine_cases quiet_cases cache_cases wanted_cases }
