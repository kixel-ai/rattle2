//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq-net, kixel-net and kio, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/moq_wire/mir/cases.txt");

record::agree! { CASES, moq_wire: lite_cases ietf_cases message_cases clock_cases ledger_cases paths_cases times_cases codes_cases objects_cases options_cases ranges_cases requests_cases adverts_cases sessions_cases announces_cases }
