//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq-hls, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/hls_export/mir/cases.txt");

record::agree! { CASES, hls_export: export_cases grid_cases listing_cases low_latency_cases master_cases media_cases mpd_cases replace_cases request_cases }
