//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote. Both run the same
//! source, and here it calls only the safe functions.

mod filterbank {
    pub use aac_dsp_spike::{Scratch, Sequence, Shape, analyze, synthesize};
}

mod planes {
    pub use aac_dsp_spike::interleave;
}

mod qmf {
    pub use aac_dsp_spike::{QmfScratch, join, split};
}

#[path = "../../../rattle/aac_dsp_spike/src/cases.rt"]
#[rustfmt::skip]
mod cases;

const CASES: &str = include_str!("../../../rattle/aac_dsp_spike/mir/cases.txt");

#[test]
fn filterbank_cases() {
    record::each_set(aac_dsp_spike::allow_avx2, || {
        record::replay(CASES, "filterbank_cases", cases::filterbank_cases);
    });
}

#[test]
fn qmf_cases() {
    record::each_set(aac_dsp_spike::allow_avx2, || {
        record::replay(CASES, "qmf_cases", cases::qmf_cases);
    });
}

#[test]
fn no_other_function_has_cases() {
    record::has_only(CASES, &["filterbank_cases", "qmf_cases"]);
}
