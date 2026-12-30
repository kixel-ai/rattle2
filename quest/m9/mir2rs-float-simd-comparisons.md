# [S] Lower float SIMD comparisons to hardware instructions in mir2rs

## Goal

Close [#727](https://github.com/kixel-ai/snek/issues/727) by lowering floating-point SIMD comparisons (`Op::Eq`, `Op::Ne`, `Op::Lt`, `Op::Le`, `Op::Gt`, `Op::Ge` on `F32`/`F64`) in [`mir2rs-rt/src/simd.rs:1313-1318`](/mir2rs-rt/src/simd.rs#L1313-L1318) to native IEEE-754 hardware SIMD instructions across AArch64 NEON, x86-64 SSE2/AVX2, and `wasm32 +simd128` instead of falling back to scalar `core::array::from_fn` loops — removing `kodecs-opus`'s profiled 1.38x slowdown in `f32x8` PVQ search.

Non-goals: changing integer SIMD comparison semantics, altering `mir2llvm` lowering (already vectorized), or adding new Rattle MIR ops.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit):
- ✅ Lower float SIMD comparisons natively in `mir2rs-rt/src/simd.rs` for all active production targets (NEON, SSE2, AVX2, `wasm32 +simd128`) because `moq-dev/kodecs`'s 14 crates ship to `crates.io` and `wasm32 +simd128` through `mir2rs` and measured a real 1.38x regression in `kodecs-opus` PVQ search (rejected: leaving `mir2rs` float SIMD comparisons scalar).

Implementation steps:

1. **Direct per-op IEEE-754 hardware lowering in [`mir2rs-rt/src/simd.rs`](/mir2rs-rt/src/simd.rs#L1313-L1318):**
   - Do **not** derive `Lt`/`Le`/`Ge` by flipping/inverting `Gt` on floats (which breaks NaN); emit each ordered/unordered comparison op directly so NaN yields all-zeros for `Eq`/`Lt`/`Le`/`Gt`/`Ge` and all-ones (`!eq`) for `Ne`:
     - **AArch64 NEON:** `vceqq_f32`/`vceqq_f64`, `vcltq_f32`/`f64`, `vcleq_f32`/`f64`, `vcgtq_f32`/`f64`, `vcgeq_f32`/`f64`, and `vmvnq_u32(vceqq_*)` (and `u64` equivalent for `f64`) for `Ne`.
     - **x86-64 SSE2:** `_mm_cmpeq_ps`/`pd`, `_mm_cmpneq_ps`/`pd`, `_mm_cmplt_ps`/`pd`, `_mm_cmple_ps`/`pd`, `_mm_cmpgt_ps`/`pd`, `_mm_cmpge_ps`/`pd`.
     - **x86-64 AVX2:** `_mm256_cmp_ps`/`pd` with `_CMP_EQ_OQ`, `_CMP_NEQ_UQ`, `_CMP_LT_OQ`, `_CMP_LE_OQ`, `_CMP_GT_OQ`, `_CMP_GE_OQ`.
     - **`wasm32 +simd128`:** `f32x4_eq`/`ne`/`lt`/`le`/`gt`/`ge` and `f64x2_eq`/`ne`/`lt`/`le`/`gt`/`ge`.
   - Keep the existing scalar fallback only for `--cfg mir2rs_scalar` / unsupported lane counts or targets.
2. **Differential & edge-case tests (`mir2rs` / `mir2rs-rt`):**
   - Test all six ops on both `f32` (`f32x4`, `f32x8`) and `f64` (`f64x2`, `f64x4`) against Rattle's interpreter and scalar reference covering: quiet/signaling NaN in either or both lanes, `-0.0` vs `+0.0`, `±inf`, subnormals, equal values, and mixed-lane masks.
   - Verify no scalar fallback loop remains in optimized assembly/LLVM IR for `f32x8` comparisons on NEON and AVX2, and verify `wasm32 +simd128` and `miri` (including scalar and 32-bit targets) pass.
3. **Verification (proven vs tested):**
   - **Proven:** unchanged 64-bit Rattle MIR proofs.
   - **Tested only:** `mir2rs-rt` / `mir2rs` SIMD unit tests, `just miri`, `wasm32 +simd128` tests, and `just ci` on `x86_64-linux` and `aarch64-linux`.

## Closes

- [mir2rs: float SIMD comparisons (Eq/Ne/Lt/Le/Gt/Ge on F32/F64) fall back to scalar loops](https://github.com/kixel-ai/snek/issues/727)

## Related

- [Lower codec SIMD MIR ops and masked vector loads/stores in mir2llvm and mir2rs](/quest/m21/lower-codec-simd-and-masked-ops.md) - sibling `mir2rs` codec SIMD performance work
- [Lower IEEE float rounding ops and core::hint::cold_path in mir2rs and mir2llvm](/quest/m21/lower-float-rounding-and-cold-path.md) - companion `kodecs-opus` float performance work

## Hosts

- linux - verifies SSE2/AVX2 (`x86_64`), NEON (`aarch64`), `wasm32 +simd128`, and `miri`
- x86_64
- aarch64
