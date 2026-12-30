//! Replays the wide helper interpreter cases against the translated LLVM module.

const CASES: &str = include_str!("../../../rattle/mir2llvm_wide/mir/cases.txt");

fn answer(bytes: &[u8]) -> u64 {
    let seed = bytes.first().copied().unwrap_or(0);
    let of = (u128::from(seed) << 120) | 12345;
    let by = if seed == 127 { (1u128 << 75) | 97 } else { 97 };
    let signed = of.cast_signed();
    let divisor = if seed == 255 { -97 } else { by.cast_signed() };
    let shift = u32::from(seed) % 128;
    let mut flag = 0;
    let results = [
        mir2llvm_wide::__multi3(of, by),
        mir2llvm_wide::__muloti4(signed, divisor, &mut flag),
        u128::from(flag.cast_unsigned()),
        mir2llvm_wide::__ashlti3(of, shift),
        mir2llvm_wide::__lshrti3(of, shift),
        mir2llvm_wide::__ashrti3(of, shift),
        mir2llvm_wide::__udivti3(of, by),
        mir2llvm_wide::__umodti3(of, by),
        mir2llvm_wide::__divti3(signed, divisor).cast_unsigned(),
        mir2llvm_wide::__modti3(signed, divisor).cast_unsigned(),
        u128::from(mir2llvm_wide::__floatuntidf(of).to_bits()),
        u128::from(mir2llvm_wide::__floatuntisf(of).to_bits()),
        u128::from(mir2llvm_wide::__floattidf(signed).to_bits()),
        u128::from(mir2llvm_wide::__floattisf(signed).to_bits()),
        u128::from(mir2llvm_wide::roundeven(if seed == 0 { 3.5 } else { -0.5 }).to_bits()),
        u128::from(mir2llvm_wide::roundevenf(if seed == 0 { -2.5 } else { 1.5 }).to_bits()),
    ];
    results.into_iter().fold(0u64, |hash, value| {
        hash.wrapping_mul(31)
            .wrapping_add((value >> 64) as u64)
            .wrapping_mul(31)
            .wrapping_add(value as u64)
    })
}

#[test]
fn interpreter_cases() {
    record::replay(CASES, "interpreter_cases", answer);
}

#[test]
fn no_other_function_has_cases() {
    record::has_only(CASES, &["interpreter_cases"]);
}
