//! Replay the allocator steps and byte comparisons against the interpreter.
const CASES: &str = include_str!("../../../rattle/mir2llvm_wasm_rt/mir/cases.txt");

#[test]
fn interpreter_cases() {
    record::has_only(CASES, &["interpreter_cases"]);
    record::replay(
        CASES,
        "interpreter_cases",
        mir2llvm_wasm_rt::interpreter_cases,
    );
}
