# [M] Lower float SIMD comparisons, abs, Min/Max, float↔int casts, and ToWhole rounding in mir2rs

## Goal

Lower floating-point SIMD operations in [`mir2rs`](/mir2rs) ([`mir2rs/src/body.rs`](/mir2rs/src/body.rs)) and [`mir2rs-rt/src/simd.rs`](/mir2rs-rt/src/simd.rs) across x86-64 (SSE2/SSE4.1/AVX2), AArch64 NEON, and `wasm32 +simd128`, eliminating scalar fallbacks for these five float-vector operation families in `kodecs-opus` and other float-vector kernels with lane-exact IEEE/Rattle semantics for NaN, signed zero, ties, and range checks:

1. **Float SIMD comparisons** (`AllOnesIf` for `Eq`, `Ne`, `Lt`, `Le`, `Gt`, `Ge` on `f32`/`f64`).
2. **Float SIMD `abs`** (`Unary::Abs(Mode::Strict)` on `f32`/`f64`).
3. **IEEE/Rattle-exact float SIMD `Binary::Min` and `Binary::Max`** (non-NaN result, breaking `±0.0` ties toward the first operand).
4. **Float ↔ integer SIMD `cast`** (`i8`/`u8`/`i16`/`u16`/`i32`/`u32` → `f32`, saturating `f32` → `i32`/`u32`, guarded `Cast::Exact | Cast::Truncating` float→int, and zero-cost `Cast::Bits` in registers).
5. **Vector float rounding** (`EachLane(Unary::ToWhole(..))` across all five `Rounding` modes where supported by hardware, closing `#729` Part 1).

Non-goals: lowering float SIMD `Neg`, `Sqrt`, `Minimum`/`Maximum`, `CopySign`, or `f32`↔`f64` casts (none of which have `in_registers()`/`register_op()` arms today and remain out of scope for `#727`/`#729`); re-implementing `mir2llvm` scalar/vector `Unary::ToWhole` (already at [`mir2llvm/src/code.rs:689-725`](/mir2llvm/src/code.rs#L689-L725) and [`mir2llvm/src/vector.rs:69-71`](/mir2llvm/src/vector.rs#L69-L71)), `mir2rs` scalar `Unary::ToWhole` (already at [`mir2rs/src/ops.rs:146-155`](/mir2rs/src/ops.rs#L146-L155)), or `#[cold]`/`#[inline(never)]` plumbing (already wired from [`rattle/mirtext/src/print.rt:105-131`](/rattle/mirtext/src/print.rt#L105-L131) through `rattle-ir` to `mir2rs` and `mir2llvm`); emitting `core::hint::cold_path()` (stabilized in Rust 1.95, deferred to preserve `mir2rs`'s Rust 1.91 MSRV at [`mir2rs-rt/clippy.toml:2`](/mir2rs-rt/clippy.toml#L2), [`mir2rs/tests/lints.rs:6`](/mir2rs/tests/lints.rs#L6), and [`docs/mir2rs.md`](/docs/mir2rs.md#what-the-translator-covers) until [`kixel-ai/rattle#161`](https://github.com/kixel-ai/rattle/issues/161) measures whether plain `#[cold]` has any spill or DCE hazard); moving `moq-dev/kodecs` off `mir2rs` onto `mir2llvm` (which would break offline plain-Cargo `crates.io` and `wasm32` builds); touching retiring `comb`/`opus_range` fixtures (PR `#740`); or extending Rattle's 64-bit MIR proof beyond the MIR boundary.

## Plan

Triage (2026-12-29, `/quest-import` for [`#727`](https://github.com/kixel-ai/snek/issues/727) and [`#729`](https://github.com/kixel-ai/snek/issues/729)):
- Group `#727` (float SIMD comparisons, `abs`, `Min`/`Max`, float↔int casts) and `#729` Part 1 (`EachLane(Unary::ToWhole)` rounding) into one `[M]` `mir2rs` + `mir2rs-rt/src/simd.rs` quest so these five float-vector gaps blocking `kodecs-opus` land cleanly without duplicate churn across the same lowering tables (alternatives: lowering comparisons alone leaves `abs`/`Min`/`Max`/casts/`ToWhole` scalar in the same inner loops; moving `kodecs` to `mir2llvm` breaks offline plain-Cargo `crates.io` and `wasm32` builds).
- Close `#729` via Part 1 (`EachLane(Unary::ToWhole)` in `mir2rs`) while deferring optional `core::hint::cold_path()` special lowering to preserve `mir2rs`'s Rust 1.91 MSRV until [`kixel-ai/rattle#161`](https://github.com/kixel-ai/rattle/issues/161) measures whether plain `#[cold]` has any spill/DCE hazard (alternatives: emitting `core::hint::cold_path()` now breaks Rust 1.91 MSRV; waiting on [`kixel-ai/rattle#155`](https://github.com/kixel-ai/rattle/issues/155) unnecessarily blocks lowering existing `Simd::{floor,ceil,trunc,round}` MIR).

Verified baseline on `main`:
- **Float comparisons:** [`mir2rs/src/body.rs:1082`](/mir2rs/src/body.rs#L1082) (`comparison()`) matches only `Scalar::Number(it)`. [`mir2rs-rt/src/simd.rs:1313-1324`](/mir2rs-rt/src/simd.rs#L1313-L1324) sets `has_order = !matches!(T::KIND, F32 | F64)` and returns `None` for all float comparisons; `Register::zip` on x86-64 ([`simd.rs:249-302`](/mir2rs-rt/src/simd.rs#L249-L302)), AArch64 ([`simd.rs:631-701`](/mir2rs-rt/src/simd.rs#L631-L701)), and `wasm32` ([`simd.rs:921-978`](/mir2rs-rt/src/simd.rs#L921-L978)) have no float compare arms.
- **Float `abs`:** [`mir2rs/src/body.rs:998-1002`](/mir2rs/src/body.rs#L998-L1002) matches only `Unary::Abs(Mode::Wrapping)` on `Scalar::Number(_)`, whereas float abs in MIR is `Unary::Abs(Mode::Strict)` ([`mir2rs/src/ops.rs:141`](/mir2rs/src/ops.rs#L141)); [`mir2rs-rt/src/simd.rs:1398-1405`](/mir2rs-rt/src/simd.rs#L1398-L1405) computes `Max(a, Sub(0, a))`, which is wrong for `-0.0` and `-NaN` sign bits.
- **Float `Min`/`Max`:** [`mir2rs/src/body.rs:1035-1037`](/mir2rs/src/body.rs#L1035-L1037) explicitly rejects `Scalar::Float(_)` for `Binary::Min | Binary::Max`. Rattle's semantics ([`mir2rs-rt/src/rt.rs:520-528`](/mir2rs-rt/src/rt.rs#L520-L528), [`mir2llvm/src/code.rs:909-918`](/mir2llvm/src/code.rs#L909-L918)) return the non-NaN operand and break `±0.0` ties by returning the **first** operand (`min(+0.0, -0.0) == +0.0`, `min(-0.0, +0.0) == -0.0`).
- **Float ↔ int casts:** [`mir2rs/src/body.rs:1043-1052`](/mir2rs/src/body.rs#L1043-L1052) matches only `Cast::Exact | Cast::Truncating` on `(Scalar::Number, Scalar::Number)`; [`mir2rs-rt/src/simd.rs:1415`](/mir2rs-rt/src/simd.rs#L1415) returns scalar `from_fn` whenever `is_float(T::KIND) || is_float(U::KIND)`. Scalar float→int `Exact | Truncating` runs range checks in [`mir2rs-rt/src/rt.rs:238-252`](/mir2rs-rt/src/rt.rs#L238-L252) (`rt::float_to_int!`) whenever `cfg!(any(debug_assertions, not(target_pointer_width = "64")))`.
- **Float rounding:** [`mir2rs/src/body.rs:986-1056`](/mir2rs/src/body.rs#L986-L1056) (`in_registers()`) has no `Unary::ToWhole` arm; `mir2rs` scalar `Unary::ToWhole` is at [`mir2rs/src/ops.rs:146-155`](/mir2rs/src/ops.rs#L146-L155) and `mir2llvm` scalar+vector `Unary::ToWhole` is at [`mir2llvm/src/code.rs:689-725`](/mir2llvm/src/code.rs#L689-L725) and [`mir2llvm/src/vector.rs:302-310`](/mir2llvm/src/vector.rs#L302-L310).

Implementation steps:

1. **Lower float SIMD comparisons (`AllOnesIf` + `simd::zip`) without NaN inversion bugs:**
   - Extend `comparison()` in [`mir2rs/src/body.rs:1059-1086`](/mir2rs/src/body.rs#L1059-L1086) to match `Scalar::Float(_) if left == right` alongside `Scalar::Number`.
   - In [`mir2rs-rt/src/simd.rs:1306-1329`](/mir2rs-rt/src/simd.rs#L1306-L1329), keep the integer `!Gt` derivation strictly for integers. **Critical NaN trap:** deriving float `Le = !Gt(a, b)` or `Ge = !Gt(b, a)` is **wrong** for NaN (`!(NaN > x) == true`, violating `NaN <= x == false`). Dispatch float `Eq`, `Ne`, `Lt`, `Le`, `Gt`, and `Ge` directly to hardware instructions (update `Register::zip`'s doc comment at [`simd.rs:127`](/mir2rs-rt/src/simd.rs#L127)):
     - **x86-64 SSE2 (`narrow`):** `_mm_cmpeq_ps`/`pd`, `_mm_cmpneq_ps`/`pd` (unordered), `_mm_cmplt_ps`/`pd`, `_mm_cmple_ps`/`pd`, `_mm_cmpgt_ps`/`pd`, `_mm_cmpge_ps`/`pd`.
     - **x86-64 AVX2 (`wide`):** `_mm256_cmp_ps`/`pd` with `_CMP_EQ_OQ`, `_CMP_NEQ_UQ`, `_CMP_LT_OQ`, `_CMP_LE_OQ`, `_CMP_GT_OQ`, `_CMP_GE_OQ`.
     - **AArch64 NEON:** `vceqq_f32`/`f64`, `vmvnq_u8(on!(vceqq_f32/f64))` for unordered `Ne`, `vcltq_f32`/`f64`, `vcleq_f32`/`f64`, `vcgtq_f32`/`f64`, `vcgeq_f32`/`f64`.
     - **`wasm32 +simd128`:** `f32x4_eq`/`ne`/`lt`/`le`/`gt`/`ge` and `f64x2_eq`/`ne`/`lt`/`le`/`gt`/`ge`.

2. **Lower float `Unary::Abs(Mode::Strict)` via sign-bit clearing:**
   - Add a `(Rvalue::Unary(op @ Unary::Abs(Mode::Strict), _, operand), Scalar::Float(_))` arm in [`mir2rs/src/body.rs:998-1003`](/mir2rs/src/body.rs#L998-L1003) emitting `simd::abs(SET, {a}, |a| {step})`.
   - In [`mir2rs-rt/src/simd.rs:1398-1405`](/mir2rs-rt/src/simd.rs#L1398-L1405), do not route `F32`/`F64` through `Max(a, Sub(0, a))`. Lower float `abs` by clearing the sign bit (`& 0x7fff_ffff` / `& 0x7fff_ffff_ffff_ffff` on x86-64 SSE2/AVX2, `vabsq_f32`/`vabsq_f64` on NEON, and `f32x4_abs`/`f64x2_abs` on `wasm32 +simd128`), preserving exact `+0.0` for `-0.0` and clearing the sign bit of `-NaN`.

3. **Lower Rattle-exact float `Binary::Min` / `Binary::Max` via branchless compare and bitwise blend:**
   - Remove the float rejection guard at [`mir2rs/src/body.rs:1035-1037`](/mir2rs/src/body.rs#L1035-L1037) so `Binary::Min` and `Binary::Max` emit `simd::zip(SET, simd::Op::Min/Max, ...)`.
   - **Critical semantic trap:** raw NEON `vminnmq_f32`/`vmaxnmq_f32` (returns `-0.0`/`+0.0` on `±0.0` ties), x86 `_mm_min_ps`/`_mm_max_ps` (returns the second operand on NaN or tie, breaking `min(NaN, x)` or tie-to-first), and `wasm32` `f32x4_min`/`f32x4_pmin` (propagates NaN or returns NaN on `pmin(NaN, x)`) all violate Rattle's `Binary::Min`/`Max` specification ([`mir2rs-rt/src/rt.rs:520-528`](/mir2rs-rt/src/rt.rs#L520-L528)).
   - Lower float `Op::Min` and `Op::Max` in [`mir2rs-rt/src/simd.rs`](/mir2rs-rt/src/simd.rs) using branchless comparison + bitwise blend (matching [`mir2llvm/src/code.rs:909-918`](/mir2llvm/src/code.rs#L909-L918)) across all three ISAs, including baseline SSE2:
     - `Min`: `takes_second = Or(Ne(a, a), Gt(a, b))`, blend `a` and `b` via bitwise select (`(a ^ b) & takes_second ^ a`, or `vbslq_u8` / `v128_bitselect` where available).
     - `Max`: `takes_second = Or(Ne(a, a), Lt(a, b))`, with the same bitwise select.

4. **Lower float ↔ int `cast` and zero-cost `Cast::Bits` while preserving debug/32-bit range checks:**
   - Extend [`mir2rs/src/body.rs:1043-1052`](/mir2rs/src/body.rs#L1043-L1052) and [`mir2rs-rt/src/simd.rs:1409-1440`](/mir2rs-rt/src/simd.rs#L1409-L1440) (removing the blanket `is_float` scalar early-return, and ensuring the `None` arm at [`simd.rs:1436-1440`](/mir2rs-rt/src/simd.rs#L1436-L1440) — which currently calls `std::process::abort()` under the integer-only assumption — falls back to `core::array::from_fn(|i| in_lane(a[i]))` whenever `is_float(T::KIND) || is_float(U::KIND)` has no hardware instruction on the target) to lower:
     - **Int → float (`Cast::Exact | Cast::Rounding`):** `i8`/`u8`/`i16`/`u16`/`i32` → `f32` (reusing integer `widen` to 32-bit lanes + signed `_mm_cvtepi32_ps` / `_mm256_cvtepi32_ps` / `vcvtq_f32_s32` / `f32x4_convert_i32x4`), `u32` → `f32` (native `vcvtq_f32_u32` on NEON, `f32x4_convert_u32x4` on `wasm32`, exact low/high 16-bit split `((a >> 16) as f32) * 65536.0 + (a & 0xffff) as f32` on x86-64 SSE2/AVX2 so values `> 2^23` round once identically to IEEE `as f32`), and `i32`/`u32` → `f64` where supported.
     - **Saturating float → int (`Cast::Saturating`):** `f32` → `i32`/`u32` (and `f64` → `i64`/`u64`/`i32`/`u32` where hardware supports it): NEON (`vcvtq_s32_f32`, `vcvtq_u32_f32`, etc.) and `wasm32` (`i32x4_trunc_sat_f32x4`, `u32x4_trunc_sat_f32x4`) saturate and map `NaN → 0` natively (valid on all builds including debug and 32-bit `wasm32 +simd128`). On x86-64 SSE2/AVX2, `_mm_cvttps_epi32`/`_mm256_cvttps_epi32` produces `0x8000_0000` (`i32::MIN`) for NaN and `>= 2^31`; explicitly mask NaN → `0`, clamp `>= 2^31` → `i32::MAX` for signed `i32`, and handle `[2^31, 2^32)` bias + `< 0`/NaN/`>= 2^32` clamping for unsigned `u32`.
     - **Checked/unchecked `Cast::Exact | Cast::Truncating` float → int (critical safety trap):** [`mir2rs-rt/src/rt.rs:238-252`](/mir2rs-rt/src/rt.rs#L238-L252) (`rt::float_to_int!`) enforces range checks under `cfg!(any(debug_assertions, not(target_pointer_width = "64")))`. Preserve those checks strictly (fall back to the checked `in_lane` closure or enforce the range check when `cfg!(any(debug_assertions, not(target_pointer_width = "64")))`, taking the unchecked hardware SIMD fast path only under `cfg!(all(target_pointer_width = "64", not(debug_assertions)))`). On x86-64 (below AVX-512, which only has signed `_mm_cvttps_epi32`/`_mm256_cvttps_epi32`), unchecked `f32 → u32` MUST apply the `[2^31, 2^32)` bias (not a bare `cvttps`, which maps `3.0e9f32` to `0x8000_0000`) or stay in `in_lane`, and unsupported float→int target widths (e.g., `f64 → i64`/`u64` on SSE2/AVX2) must fall back to `in_lane`.
     - **`Cast::Bits` (`f32 ↔ u32`, `f64 ↔ u64`):** emit zero-cost in-register reinterpretation (`simd::cast_bits` or register pass-through) instead of lane-by-lane loops.

5. **Lower `EachLane(Unary::ToWhole(..))` rounding (`#729` Part 1):**
   - Add a `(Rvalue::Unary(Unary::ToWhole(way), _, operand), Scalar::Float(_))` arm in [`mir2rs/src/body.rs:986-1056`](/mir2rs/src/body.rs#L986-L1056) calling a new `simd::round(SET, simd::Rounding::..., {a}, |a| {step})` helper in [`mir2rs-rt/src/simd.rs`](/mir2rs-rt/src/simd.rs).
   - Target coverage:
     - **AArch64 NEON:** native single instructions for all 5 modes (`vrndq_f32`/`f64`, `vrndmq_f32`/`f64`, `vrndpq_f32`/`f64`, `vrndaq_f32`/`f64`, `vrndnq_f32`/`f64`).
     - **x86-64 SSE4.1 / AVX2:** `_mm_round_ps`/`pd` and `_mm256_round_ps`/`pd` gated on `$has_avx2 || cfg!(target_feature = "sse4.1")` for 4 of 5 modes (`TowardZero`, `TowardNegative`, `TowardPositive`, `TiesEven`, always passing `_MM_FROUND_NO_EXC`); baseline SSE2 returns `None` and falls back cleanly to `in_lane`.
     - **`wasm32 +simd128`:** native `f32x4_trunc`/`floor`/`ceil`/`nearest` and `f64x2_*` for 4 of 5 modes.
     - **`TiesAway` on x86-64 SSE4.1/AVX2 and `wasm32 +simd128`:** either fall back cleanly to `in_lane` (`f32::round`/`f64::round`) or emit the exact branchless `trunc` + `fabs` + `copysign` sequence from [`mir2llvm/src/code.rs:711-724`](/mir2llvm/src/code.rs#L711-L724) (preserving `±0.0`, `±∞`, and NaN), with matching non-fallback test expectations.

6. **Verification (proven vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged.
   - **Tested only:**
     - Extend [`mir2rs-rt/src/test/simd.rs:151-199`](/mir2rs-rt/src/test/simd.rs#L151-L199) with exhaustive lane-by-lane differential tests for float comparisons, `abs`, `Min`/`Max`, float↔int casts (`Exact`, `Truncating`, `Saturating`, `Rounding`, `Bits`), and all 5 `ToWhole` modes covering `±0.0`, `±∞`, subnormals, quiet and signaling NaN payloads, half-way ties (`±0.5`, `±1.5`, `±2.5`), large integers `> 2^23` and `> 2^52`, and out-of-range float→int casts (verifying debug/32-bit range aborts vs 64-bit release fast paths and saturating bounds).
     - Extend `registers_are_used_where_the_target_has_them` and `optional_x86_instructions_use_the_promised_registers` ([`mir2rs-rt/src/test/simd.rs:563-637`](/mir2rs-rt/src/test/simd.rs#L563-L637)) to prove zero silent scalar fallbacks for every operation each target/feature lowers (x86-64 SSE2, SSE4.1, AVX2; AArch64 NEON; `wasm32 +simd128`) and assert expected fallbacks where an ISA lacks an instruction (such as baseline SSE2 `ToWhole`, `TiesAway` if left on `in_lane`, or unsupported float→int widths), mirroring `!sse41` in `optional_x86_instructions_use_the_promised_registers`, plus `--cfg mir2rs_scalar` fallback parity.
     - Add end-to-end MIR codegen and execution tests in [`mir2rs/tests/runs.rs`](/mir2rs/tests/runs.rs), [`mir2rs/tests/sets.rs`](/mir2rs/tests/sets.rs), and [`rattle/boundary/src/lanes.rt`](/rattle/boundary/src/lanes.rt) checked against Rattle's interpreter (`calls` / `interpreted`); do **not** add tests to retiring `comb`/`opus_range` (PR `#740`).
     - Run Miri, [`mir2rs/tests/lints.rs`](/mir2rs/tests/lints.rs) (verifying Rust 1.91 MSRV, `wasm32 +simd128`, and `#[deny(clippy::undocumented_unsafe_blocks)]`), and `just ci`.
     - Update [`docs/mir2rs.md`](/docs/mir2rs.md) if any SIMD coverage bullet changes.

## Closes

- [mir2rs: float SIMD comparisons (Eq/Ne/Lt/Le/Gt/Ge on F32/F64) fall back to scalar loops](https://github.com/kixel-ai/snek/issues/727) - lowers float SIMD comparisons, `abs`, `Min`/`Max`, float↔int casts, and `Cast::Bits`
- [mir2rs & mir2llvm: lower IEEE float rounding ops (round_ties_even, floor, trunc) and core::hint::cold_path](https://github.com/kixel-ai/snek/issues/729) - closes Part 1 (`EachLane(Unary::ToWhole)` in `mir2rs`); scalar/`mir2llvm` rounding and `#[cold]` plumbing already exist on `main`, and `core::hint::cold_path()` is deferred for Rust 1.91 MSRV

## Related

- [`kixel-ai/rattle#155`](https://github.com/kixel-ai/rattle/issues/155) - upstream Rattle `Simd` rounding surface tracking
- [`kixel-ai/rattle#161`](https://github.com/kixel-ai/rattle/issues/161) - measures whether plain `#[cold]` has any spill/DCE hazard before considering `core::hint::cold_path()`
- [`docs/mir2rs.md`](/docs/mir2rs.md) - documents `mir2rs` SIMD coverage and Rust 1.91 MSRV

## Hosts

- linux - runs `mir2rs`, `mir2rs-rt`, Miri, `wasm32 +simd128` Clippy/tests, and `just ci`
- x86_64 - verifies SSE2, SSE4.1, and AVX2 float SIMD lowering and non-fallback checks natively
- aarch64 - verifies NEON float SIMD lowering and non-fallback checks natively
