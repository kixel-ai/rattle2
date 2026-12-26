//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote. Both run the same
//! source, and here it calls only the safe functions.

mod adts {
    pub use aac_bits_spike::parse_adts;
}

mod config {
    pub use aac_bits_spike::{Config, Signal, parse_config};
}

mod error {
    pub use aac_bits_spike::Error;
}

mod huffman {
    pub use aac_bits_spike::spectral;
}

#[path = "../../../rattle/aac_bits_spike/src/cases.rt"]
#[rustfmt::skip]
mod cases;

const CASES: &str = include_str!("../../../rattle/aac_bits_spike/mir/cases.txt");

#[test]
fn config_cases() {
    record::replay(CASES, "config_cases", cases::config_cases);
}

#[test]
fn adts_cases() {
    record::replay(CASES, "adts_cases", cases::adts_cases);
}

#[test]
fn spectral_cases() {
    record::replay(CASES, "spectral_cases", cases::spectral_cases);
}

#[test]
fn no_other_function_has_cases() {
    record::has_only(CASES, &["config_cases", "adts_cases", "spectral_cases"]);
}
