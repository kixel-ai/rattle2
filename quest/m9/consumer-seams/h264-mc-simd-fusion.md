# [M] Fuse clamp-narrow and rounding-average SIMD ops in mir2rs and add dual-plane H.264 chroma

## Goal

Unblock [moq-dev/kodecs#568](https://github.com/moq-dev/kodecs/issues/568) by lowering Rattle MIR's `i16 -> u8` clamp-then-narrow and unsigned byte rounding average `(a + b + 1) >> 1` call chains to single fused SIMD instructions across NEON, SSE2/AVX2, and `wasm32` `simd128` in `mir2rs`, adding a proven dual-plane (Cb+Cr) chroma bilinear kernel to `rattle/h264_mc_spike`, and re-measuring H.264 motion compensation on x86-64, ARM64, and `wasm32` against `kodecs-h264`.

Non-goals: adding new intrinsics or language features to upstream Rattle, refactoring `mir2rs` onto `rattle-ir::mono` (owned by [`mir2rs-on-rattle-ir`](/quest/m13/mir2rs-on-rattle-ir.md)), or porting the full `kodecs-h264` decoder inside `rattle2` (which lives in `moq-dev/kodecs` via [moq-dev/kodecs#568](https://github.com/moq-dev/kodecs/issues/568)).

## Plan

Decided 2026-12-25:
- ✅ Recognize both patterns in [`mir2rs/src/body.rs`](/mir2rs/src/body.rs) over `Statement::Call` chains to pure single-op `core::simd` leaf callees (verified by inspecting each callee's MIR body rather than assuming raw `Vector` statements inside `clipped`/`means` or fragile impl-block numbers), paired with `simd::pack_u8` and `simd::avg_u8` helpers in [`mir2rs/src/simd.rs`](/mir2rs-rt/src/simd.rs) (or `mir2rs-rt/src/simd.rs` if [`snek-test-caching-and-rt`](/quest/m9/ci-speedup/snek-test-caching-and-rt.md) has landed), keeping zero changes to Rattle's `.rt` semantics or AnTT contracts (rejected: matching only raw `Vector` statements, which misses `clipped` and `means` because their MIR consists of `core::simd` calls; rejected: adding upstream Rattle intrinsics, since Rattle takes no contributions; rejected: `asm fn`, which neither translates nor runs on ARM64/`wasm32`).
- ✅ Add a proven dual-plane Cb+Cr chroma kernel directly to [`rattle/h264_mc_spike/src/chroma.rt`](/rattle/h264_mc_spike/src/chroma.rt) beside the single-plane kernel and benchmark both planes together against `kodecs-h264`'s dual-plane kernel (rejected: keeping single-plane chroma only, which PR #325 measured 1.42×–3.28× slower than `kodecs-h264` specifically because `kodecs-h264` filters Cb and Cr in one vector).

Implementation:

- **Fused runtime helpers in [`mir2rs/src/simd.rs`](/mir2rs-rt/src/simd.rs) (or `mir2rs-rt/src/simd.rs` once extracted):**
  - Add `Register::pack_u8(a: Self, b: Self) -> Option<Self>` and `simd::pack_u8<S, const N>(set: S, a: [i16; N]) -> [u8; N]` (with scalar fallback `|x| x.clamp(0, 255) as u8`):
    - **ARM64 NEON**: `vqmovun_s16` (for 8 lanes in one 64-bit half) and `vcombine_u8(vqmovun_s16(lo), vqmovun_s16(hi))` (for 16 lanes).
    - **x86-64 SSE2/AVX2**: `_mm_packus_epi16` (16-byte register) and `_mm256_packus_epi16` followed by cross-lane fixup (`_mm256_permute4x64_epi64::<0xd8>`) when packing two 256-bit `i16` registers into one 32-byte `u8` register so lane order stays identical to scalar.
    - **`wasm32` `simd128`**: `u8x16_narrow_i16x8`.
  - Add `Register::avg_u8(a: Self, b: Self) -> Option<Self>` and `simd::avg_u8<S, const N>(set: S, a: [u8; N], b: [u8; N]) -> [u8; N]` (with scalar fallback `|a, b| ((a as u16 + b as u16 + 1) >> 1) as u8`):
    - **ARM64 NEON**: `vrhaddq_u8` (for 16-byte chunks, and `vrhadd_u8` or zero-padded `vrhaddq_u8` for narrower widths).
    - **x86-64 SSE2/AVX2**: `_mm_avg_epu8` / `_mm256_avg_epu8`.
    - **`wasm32` `simd128`**: `u8x16_avgr`.
  - Also lower direct `Cast::Saturating` from `Simd<i16, N>` to `Simd<u8, N>` in `in_registers()` through `simd::pack_u8`.
- **Sound intra-block `core::simd` call-chain matcher in [`mir2rs/src/body.rs`](/mir2rs/src/body.rs):**
  - Classify pure, side-effect-free single-op `core::simd` callees by inspecting the target MIR function's body (recognizing `splat(const)`, `simd_max`, `simd_min`, wrapping `add`, wrapping `shr`, and `cast` between integer lane types, independent of Rattle's impl-block numbering, and also matching direct `Vector` ops when already inlined).
  - Maintain a per-basic-block def-use map across straight-line statements and pure classified `core::simd` calls (while strictly invalidating on control-flow merges `Cond`/`Switch`/`Block`/`Loop`, any unclassified call, any store/address-of escape, or any reassignment of a referenced local).
  - Match [`rattle/h264_mc_spike/src/rows.rt`](/rattle/h264_mc_spike/src/rows.rt)'s `clipped` chain (`splat(0)` + `simd_max` + `splat(255)` + `simd_min` + `cast::<u8>`, in either `min`/`max` order, on `Simd<i16, W>`) -> emit `simd::pack_u8(SET, x.0)`.
  - Match [`rattle/h264_mc_spike/src/rows.rt`](/rattle/h264_mc_spike/src/rows.rt)'s `means` chain (`cast::<u16>(a)` + `cast::<u16>(b)` + `add` + `splat(1)` + `add` + `shr(..., splat(1))` + `cast::<u8>`, allowing commutative `add` operand order) -> emit `simd::avg_u8(SET, a.0, b.0)`.
  - Keep intermediate locals valid whenever referenced elsewhere (only replacing the final narrowing `cast` emission with the fused helper call, letting LLVM drop dead single-use intermediate temps).
- **Dual-plane chroma kernel in [`rattle/h264_mc_spike`](/rattle/h264_mc_spike):**
  - Add a proven `chroma_pair` (filtering `cb` and `cr` together in one vector, matching `kodecs-h264`'s `W = 2, 4, 8` chroma blocks with `Put` and `Average` write modes) in [`rattle/h264_mc_spike/src/chroma.rt`](/rattle/h264_mc_spike/src/chroma.rt) and export it in [`rattle/h264_mc_spike/snek.toml`](/rattle/h264_mc_spike/snek.toml).
  - Prove in AnTT (`rattle/h264_mc_spike/proofs/`) that `chroma_pair` ends, never panics or overflows, stays in bounds of all four slices, and computes the exact ITU-T H.264 8-266 bilinear equation for both planes (matching the scalar reference).
  - Wire `chroma_pair` into [`parity/h264_decoder`](/parity/h264_decoder) differential parity tests and `kernels` benchmarks, then run `just mir --upload h264_mc_spike`.
- **Verification (proven vs tested):**
  - **Proven** by Rattle (64-bit MIR only): `rattle/h264_mc_spike` memory safety, termination, overflow freedom, and exact equality to ITU-T H.264 8.4.2.2 equations for luma, single-plane chroma, and dual-plane chroma.
  - **Tested only:** `mir2rs` call-chain matching, `simd::pack_u8`/`avg_u8` across SSE2, AVX2, NEON, `simd128`, and `--cfg mir2rs_scalar`, and generated Rust parity.
  - Add unit tests in `mir2rs` (and `mir2rs-rt` if extracted) covering boundary values (`i16::MIN`, `-1`, `0`, `255`, `256`, `i16::MAX`; `(0,0)`, `(0,1)`, `(254,255)`, `(255,255)`), non-matching negative cases (wrong clamp bounds, wrong shift/add constant, intervening non-pure call or reassigned source local), and disassembly checks confirming `vqmovun`/`vrhadd` (NEON) and `packuswb`/`pavgb` (x86-64) appear in compiled `h264_mc_spike`.
  - Run `just ci`, `just parity h264_mc_spike`, `just miri h264_mc_spike`, and report before/after `just rs-bench h264_mc_spike --wall` on x86-64 and ARM64 (`just on azure-arm`) plus `wasm32` `simd128`.

## Hosts

- linux - proving `rattle/h264_mc_spike` requires x86-64 Linux; also run `just on azure-arm` for ARM64 NEON benchmarks
- x86_64

## Related

- [kodecs-h264: port CABAC and motion compensation to native Rattle](https://github.com/moq-dev/kodecs/issues/568) - directly unblocked by these two fused SIMD ops and dual-plane chroma
- [Eliminate snek test translation, cross-compile, and cache-bust overhead](/quest/m9/ci-speedup/snek-test-caching-and-rt.md) - may move `mir2rs/src/simd.rs` into `mir2rs-rt/src/simd.rs`
- [Add leaf-outlined AVX2 dispatch, SSSE3/SSE4.1 register ops, and SIMD scalarization diagnostics](/quest/m13/per-function-simd-dispatch.md) - follow-on `m13` SIMD dispatch upgrade
