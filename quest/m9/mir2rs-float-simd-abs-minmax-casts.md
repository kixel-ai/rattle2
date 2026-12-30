# [M] Lower float SIMD abs, IEEE/Rattle-exact Min/Max, and float-int casts in mir2rs

## Goal

Lower float SIMD `Unary::Abs(Mode::Strict)`, IEEE/Rattle-exact float `Binary::Min`/`Binary::Max`, and float↔int / `Cast::Bits` SIMD casts in [`mir2rs/src/body.rs`](/mir2rs/src/body.rs) and [`mir2rs-rt/src/simd.rs`](/mir2rs-rt/src/simd.rs) across x86-64 (SSE2/SSE4.1/AVX2), AArch64 NEON, and `wasm32 +simd128` with bit-exact lane differential tests, assembly/non-fallback assertions, and preserved Rust 1.91 MSRV, `--cfg mir2rs_scalar`, Miri, and 32-bit/debug safety.

Non-goals: `EachLane(Unary::ToWhole(..))` (tracked in [`lower-float-rounding-and-cold-path.md`](/quest/m21/lower-float-rounding-and-cold-path.md)), `Neg`/`Sqrt`/`Minimum`/`Maximum`/`CopySign`/`f32↔f64`, or modifying float SIMD comparisons (already lowered in PR `#767`).

## Plan

Decided 2026-12-30 (`/quest-import` triage for [`#788`](https://github.com/kixel-ai/snek/issues/788)):
- ✅ Complete the remaining `mir2rs` float-vector scalar fallbacks left after PR `#767` (float `abs`, IEEE/Rattle-exact float `Min`/`Max`, and float↔int/`Cast::Bits` casts) in one focused `[M]` quest, gating each family independently with bit-exact lane differential tests and assembly assertions (rejected: leaving them scalar, which keeps `kodecs-opus` `pcm16` and `mlp.rt` on scalar loops across `crates.io` and `wasm32`; using raw `vminnmq`/`_mm_min_ps`/`f32x4_min`, which violate Rattle float `Min`/`Max` `±0.0` tie and NaN semantics).

Verified baseline on `main` (PR `#767` already lowered float comparisons `Eq`/`Ne`/`Lt`/`Le`/`Gt`/`Ge` in `mir2rs-rt/src/simd.rs` and added `f32x4_orders`..`f64x4_orders` in [`rattle/boundary/src/lanes.rt:158-192`](/rattle/boundary/src/lanes.rt#L158-L192) plus assembly checks in [`mir2rs/tests/sets.rs:446-531`](/mir2rs/tests/sets.rs#L446-L531)):
- **Float `Unary::Abs(Mode::Strict)`:** `in_registers` ([`mir2rs/src/body.rs:986-1055`](/mir2rs/src/body.rs#L986-L1055)) only matches `Unary::Abs(Mode::Wrapping)` on `Scalar::Number(_)` at [`mir2rs/src/body.rs:998`](/mir2rs/src/body.rs#L998), whereas float abs in MIR is `Unary::Abs(Mode::Strict)` ([`mir2rs/src/ops.rs:142`](/mir2rs/src/ops.rs#L142)). In [`mir2rs-rt/src/simd.rs:1463-1470`](/mir2rs-rt/src/simd.rs#L1463-L1470), `simd::abs` computes `Max(a, Sub(0, a))`, which falls back to scalar for floats and would mishandle `-0.0` and `-NaN` sign bits.
- **Float `Binary::Min` / `Binary::Max`:** [`mir2rs/src/body.rs:1035`](/mir2rs/src/body.rs#L1035) explicitly rejects `Scalar::Float(_)` for `Binary::Min | Binary::Max`. Rattle's exact semantics ([`mir2rs-rt/src/rt.rs:520-527`](/mir2rs-rt/src/rt.rs#L520-L527), [`mir2llvm/src/code.rs:910-918`](/mir2llvm/src/code.rs#L910-L918)) return the non-NaN operand and break `±0.0` ties by returning the **first** operand (`min(+0.0, -0.0) == +0.0`, `min(-0.0, +0.0) == -0.0`). Raw NEON `vminnmq_f32`/`f64`, SSE `_mm_min_ps`/`pd`, and wasm32 `f32x4_min`/`f32x4_pmin` all violate this rule.
- **Float↔int SIMD casts & `Cast::Bits`:** [`mir2rs/src/body.rs:1043-1053`](/mir2rs/src/body.rs#L1043-L1053) only matches `Cast::Exact | Cast::Truncating` on `(Scalar::Number, Scalar::Number)`, omitting `Cast::Rounding` (decoded from `rounding_cast.*` at [`rattle-ir/src/words.rs:117`](/rattle-ir/src/words.rs#L117) and handled for casts to float at [`mir2rs/src/ops.rs:322`](/mir2rs/src/ops.rs#L322)), `Cast::Saturating`, and `Cast::Bits`; [`mir2rs-rt/src/simd.rs:1474-1510`](/mir2rs-rt/src/simd.rs#L1474-L1510) returns scalar `from_fn` whenever `is_float(T::KIND) || is_float(U::KIND)` (and calls `std::process::abort()` at [`mir2rs-rt/src/simd.rs:1504`](/mir2rs-rt/src/simd.rs#L1504) if an integer cast returns `None`). Scalar `ops::cast` ([`mir2rs/src/ops.rs:302-338`](/mir2rs/src/ops.rs#L302-L338)) uses `rt::float_to_int!` ([`mir2rs-rt/src/rt.rs:238-251`](/mir2rs-rt/src/rt.rs#L238-L251)) to enforce bounds checks on `Cast::Exact | Cast::Truncating` float→int whenever `debug_assertions` is enabled or on 32-bit targets.

Implementation steps (gate each family independently with bit-exact lane tests against the scalar oracle before enabling hardware paths):

1. **Lower float `Unary::Abs(Mode::Strict)` ([`mir2rs/src/body.rs:998`](/mir2rs/src/body.rs#L998), [`mir2rs-rt/src/simd.rs:1463-1470`](/mir2rs-rt/src/simd.rs#L1463-L1470)):**
   - Match `(Rvalue::Unary(op @ Unary::Abs(Mode::Strict), _, operand), Scalar::Float(_))` in `in_registers` and emit `simd::abs`.
   - In `mir2rs-rt/src/simd.rs`, add float `abs` lowering across all three arch modules (`x86_64` SSE2/AVX2 at `L164`, `aarch64` NEON at `L610`, `wasm32 +simd128` at `L935`): sign-bit mask (`& 0x7fff_ffff` / `& 0x7fff_ffff_ffff_ffff`) on x86-64, `vabsq_f32`/`vabsq_f64` on NEON, and `f32x4_abs`/`f64x2_abs` on wasm32 — preserving NaN payload bits and turning `-0.0` into `+0.0` while keeping integer `simd::abs` unchanged.

2. **Lower IEEE/Rattle-exact float `Binary::Min` and `Binary::Max` ([`mir2rs/src/body.rs:1035`](/mir2rs/src/body.rs#L1035), [`mir2rs-rt/src/simd.rs:1372-1394`](/mir2rs-rt/src/simd.rs#L1372-L1394)):**
   - Remove the `Scalar::Float(_)` early return at [`mir2rs/src/body.rs:1035`](/mir2rs/src/body.rs#L1035).
   - Lower float `Op::Min` and `Op::Max` via branchless hardware comparison (reusing PR `#767`'s float compare ops) + bitwise blend: `takes_second = (a != a) | (a > b)` for `Min` and `(a != a) | (a < b)` for `Max`, selecting `b` where `takes_second` is all-ones and `a` otherwise. Verify exact bit identity with [`mir2rs-rt/src/rt.rs:520-527`](/mir2rs-rt/src/rt.rs#L520-L527) and [`mir2llvm/src/code.rs:910-918`](/mir2llvm/src/code.rs#L910-L918) across all three ISAs (never raw `_mm_min_ps`/`vminnmq`/`f32x4_min`/`f32x4_pmin`).

3. **Lower float↔int SIMD casts and `Cast::Bits` ([`mir2rs/src/body.rs:1043-1053`](/mir2rs/src/body.rs#L1043-L1053), [`mir2rs-rt/src/simd.rs:1474-1510`](/mir2rs-rt/src/simd.rs#L1474-L1510)):**
   - Define the exact MIR-boundary behavior for `Cast::Exact`, `Cast::Truncating`, `Cast::Saturating`, `Cast::Rounding`, and `Cast::Bits` first, and ensure float cast fallbacks return scalar `core::array::from_fn` rather than reaching the integer-only `std::process::abort()` at [`mir2rs-rt/src/simd.rs:1504`](/mir2rs-rt/src/simd.rs#L1504).
   - Lower integer→float casts matching both `Cast::Exact` and `Cast::Rounding` ([`rattle-ir/src/words.rs:117`](/rattle-ir/src/words.rs#L117), [`mir2rs/src/ops.rs:322`](/mir2rs/src/ops.rs#L322)) in `in_registers` (`i8`/`i16`/`i32` -> `f32` via integer widen + hardware convert; `u32` -> `f32` handling x86-64 SSE2/AVX2 unsigned bias cleanly with exact rounding).
   - Lower `Cast::Saturating` float→int (`f32` -> `i32`/`u32`, handling NaN -> `0` and clamping overflow/underflow around x86 `_mm_cvttps_epi32`; NEON `vcvtq_s32_f32`/`vcvtq_u32_f32` and wasm32 `i32x4_trunc_sat_f32x4`/`u32x4_trunc_sat_f32x4` saturate natively).
   - Lower `Cast::Bits` (`f32 <-> u32`, `f64 <-> u64`) zero-cost in registers.
   - **Critical safety invariant:** for `Cast::Exact | Cast::Truncating` float→int, preserve [`rt::float_to_int!`](/mir2rs-rt/src/rt.rs#L238-L251)'s bounds checks whenever `debug_assertions` is active or on 32-bit targets (restrict any unchecked hardware fast path strictly to `all(target_pointer_width = "64", not(debug_assertions))`).

4. **Differential tests, assembly/non-fallback assertions, and interpreter parity:**
   - Extend [`mir2rs-rt/src/test/simd.rs`](/mir2rs-rt/src/test/simd.rs) (`operators_on_floats` `L173`, `casts` `L357`, `absolute_values` `L524`, `registers_are_used_where_the_target_has_them` `L625`) with exhaustive bit-level lane differential tests against the scalar oracle covering `-0.0`/`+0.0` (both operand orders), `±∞`, subnormals, quiet and signaling NaNs (both operand orders and sign bits), boundary integer/float values, and out-of-range float→int inputs across all supported lane widths, asserting the fallback closure is never invoked where the target provides instructions.
   - Extend [`mir2rs/tests/sets.rs`](/mir2rs/tests/sets.rs) (following `comparisons_of_floats_are_an_instruction_for_each_register` at `L446-531`) to verify native packed SIMD mnemonics and zero scalar fallback across x86-64 (SSE2 + AVX2), AArch64 NEON, and `wasm32 +simd128`.
   - Extend [`rattle/boundary/src/lanes.rt`](/rattle/boundary/src/lanes.rt) with float `abs`, `simd_min`/`simd_max` edge pairs, and float↔int / `Cast::Bits` SIMD casts and refresh `rattle/boundary` MIR (`just mir --upload boundary`) for interpreter parity.
   - Verify [`mir2rs/tests/lints.rs`](/mir2rs/tests/lints.rs) (Rust 1.91 MSRV at [`mir2rs-rt/clippy.toml:2`](/mir2rs-rt/clippy.toml#L2), `#[deny(clippy::undocumented_unsafe_blocks)]`), `--cfg mir2rs_scalar`, Miri, `wasm32 +simd128`, `x86_64`, `aarch64`, and `just ci`. Do not claim an end-to-end speedup without alternating pinned benchmarks on real callers (such as `kodecs-opus`).

5. **Verification (proven vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged (`rattle/boundary` re-proved for the expanded vector cases).
   - **Tested only:** `mir2rs-rt` bit-exact differential tests, `mir2rs/tests/sets.rs` assembly checks, `rattle/boundary` interpreter replay, `mir2rs/tests/lints.rs` MSRV 1.91 checks, `--cfg mir2rs_scalar`, Miri, `wasm32 +simd128`, `x86_64`, `aarch64`, and `just ci`.

## Closes

- [mir2rs: lower float SIMD abs, IEEE/Rattle-exact Min/Max, and float<->int casts to hardware SIMD](https://github.com/kixel-ai/snek/issues/788)

## Related

- [Lower float rounding and cold-path SIMD operations](/quest/m21/lower-float-rounding-and-cold-path.md) - tracks `EachLane(Unary::ToWhole(..))`

## Hosts

- linux - runs `mir2rs`, `mir2rs-rt`, Miri, `wasm32 +simd128`, and `just ci`
- x86_64 - verifies SSE2/SSE4.1/AVX2 lowering and assembly checks
- aarch64 - verifies NEON lowering and assembly checks
