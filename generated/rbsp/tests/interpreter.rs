//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote. Both run the same
//! source, and here it calls only the safe functions.

mod start_code {
    pub use rbsp::find;
}

#[path = "../../../rattle/rbsp/src/cases.rt"]
#[rustfmt::skip]
mod cases;

const CASES: &str = include_str!("../../../rattle/rbsp/mir/cases.txt");

#[test]
fn start_code_cases() {
    record::each_set(rbsp::allow_avx2, || {
        record::replay(CASES, "start_code_cases", cases::start_code_cases);
    });
}

#[test]
fn no_other_function_has_cases() {
    record::has_only(CASES, &["start_code_cases"]);
}
