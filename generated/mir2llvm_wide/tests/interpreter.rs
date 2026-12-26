//! Replays the wide helper interpreter cases against the translated LLVM module.

const CASES: &str = include_str!("../../../rattle/mir2llvm_wide/mir/cases.txt");

fn answer(bytes: &[u8]) -> u64 {
    let seed = bytes.first().copied().unwrap_or(0);
    let unsigned = 12_345u128 + u128::from(seed);
    let by = 97u128 + u128::from(seed % 31);
    let signed = -(12_345i128 + i128::from(seed));
    let signed_by = 97i128 + i128::from(seed % 31);
    let quotient = mir2llvm_wide::__udivti3(unsigned, by);
    let rest = mir2llvm_wide::__umodti3(unsigned, by);
    let signed_quotient = mir2llvm_wide::__divti3(signed, signed_by);
    let signed_rest = mir2llvm_wide::__modti3(signed, signed_by);
    let mut failures = 0u64;
    failures |= u64::from(quotient * by + rest != unsigned);
    failures |= u64::from(rest >= by);
    failures |= u64::from(signed_quotient * signed_by + signed_rest != signed);
    failures |= u64::from((signed_rest < 0) != (signed < 0));
    failures |= u64::from(
        (-mir2llvm_wide::__floatuntidf(unsigned)).to_bits()
            != mir2llvm_wide::__floattidf(signed).to_bits(),
    );
    failures |= u64::from(
        (-mir2llvm_wide::__floatuntisf(unsigned)).to_bits()
            != mir2llvm_wide::__floattisf(signed).to_bits(),
    );
    failures |= u64::from(mir2llvm_wide::roundeven(3.5) != 4.0);
    failures |= u64::from(mir2llvm_wide::roundevenf(-2.5) != -2.0);
    failures
}

#[test]
fn interpreter_cases() {
    record::replay(CASES, "interpreter_cases", answer);
}

#[test]
fn no_other_function_has_cases() {
    record::has_only(CASES, &["interpreter_cases"]);
}
