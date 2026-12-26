//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq-mux, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/moq_mux_fmp4/mir/cases.txt");

record::agree! { CASES, moq_mux_fmp4: write_cases segment_cases remux_cases scale_cases init_cases pass_cases stream_cases catalog_cases sets_cases sizes_cases muxer_cases }
