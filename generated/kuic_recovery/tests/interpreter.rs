//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq's own `kuic`, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/kuic_recovery/mir/cases.txt");

record::agree! { CASES, kuic_recovery: number_cases sent_cases lost_cases queue_cases key_cases clock_cases frequency_cases mtu_cases path_cases bandwidth_cases map_cases own_cases }
