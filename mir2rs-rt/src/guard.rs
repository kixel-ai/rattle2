#[cfg(all(
    target_arch = "wasm32",
    target_feature = "simd128",
    not(mir2rs_wasm_simd128_lshr_ok)
))]
compile_error!(
    "mir2rs refuses wasm32 +simd128 on this rustc: its LLVM may miscompile vectorized u8/u16 right shifts \
     (https://github.com/kixel-ai/snek/issues/887). Drop +simd128 or upgrade rustc."
);
