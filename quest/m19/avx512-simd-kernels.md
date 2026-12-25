# [M] Widen h264_transform and rbsp::find to 512-bit Simd kernels

## Goal

Prove 512-bit `Simd` variants (`i16x32` 8-block H.264 SATD, forward transform, and quantization in [`rattle/h264_transform`](/rattle/h264_transform), plus 64-byte `u8x64` vector loops in [`rattle/wire_simd`](/rattle/wire_simd) and the owning `rbsp` crate) against their existing AnTT specs, opt them into 3-tier `x86-64-v4` runtime dispatch, and measure wall-clock and instruction speedups over AVX2 and hand-written `kodecs-h264` on Zen 5 (`9950X`) — with zero assembly proofs.

Non-goals: hand-written `asm fn` kernels (tracked separately in [asm-rbsp-unescape](/quest/m19/asm-rbsp-unescape.md)), duplicating `rbsp::start_code::find` into `moq_mux_core`, or degrading SSE2/AVX2/NEON/`simd128` performance.

## Plan

- **`rattle/h264_transform` (`i16x32`, 8 blocks per pass):**
  - Add 8-block strip helpers over `i16x32` (two `i16x16` rows / two 4-block strips combined so an entire 16×16 macroblock's `satd16x16` completes in 2 halves instead of 4 strips, and `forward`/`quant` process 8 blocks at a time) proved equal to [`rattle/h264_transform/specs/Lib.antt`](/rattle/h264_transform/specs/Lib.antt).
  - Verify whether `i16x32` stays neutral or faster on AVX2/NEON/`simd128` (where `mir2rs` splits 64-byte vectors across two 32-byte or four 16-byte registers); if 32-byte strips remain faster on 128/256-bit targets, expose the 8-block strip entry point alongside `strips.rt` so callers or tier-selected exports avoid register spilling on SSE2/NEON.
- **64-byte `u8x64` scans & masks:**
  - Add `u8x64` 64-byte XOR masking in [`rattle/wire_simd/src/vectors.rt`](/rattle/wire_simd/src/vectors.rt) (with 32-byte/scalar tail) proved equal to `specs.masked`.
  - Keep `start_code::find` in its owning `rbsp` crate with zero duplication: if [`rattle/rbsp`](/rattle/rbsp) still lives in `rattle2`, add a 64-byte `u8x64` path (keeping the 32-byte tail) proved against `specs.IsFirstCode` in [`rattle/rbsp/src/start_code.rt`](/rattle/rbsp/src/start_code.rt). If [retire-kodecs-h265](/quest/m9/graduate/retire-kodecs-h265.md) has already graduated `rbsp` to `moq-dev/kodecs`, file a follow-up issue in `moq-dev/kodecs` to widen `rbsp::start_code::find` there and bump the `[external.rbsp]` pin here once it lands (leaving `moq_mux_core` importing `rbsp::start_code::find` unchanged).
- **Opt in & measure:**
  - Enable `avx512 = true` in the affected crates' `snek.toml`, re-prove (`just mir`, `just upload`), and run `just rs-bench --wall`, `just llvm-bench run`, and `[tests.avx512]` on Zen 5 (`desktop` Ryzen 9 9950X) plus `just ci` on ARM64 and WASM.
  - Record exact ns and instruction counts (SSE2 vs AVX2 vs `x86-64-v4` vs `kodecs-h264` hand-written AVX2) in [`README.md`](/README.md), explicitly noting what is proven (MIR equivalence to matrices/specs) and what is tested (vector lowering, runtime dispatch, parity vs `kodecs-h264`).

## Required

- [Add opt-in AVX-512 3-tier SIMD runtime dispatch to mir2rs and mir2llvm](/quest/m19/avx512-simd-dispatch.md) - supplies 512-bit `zmm` lowering, runtime dispatch, and `cache = false` AVX-512 CI test

## Related

- [Retire kodecs_h265 and rbsp shadow ports after kodecs graduation](/quest/m9/graduate/retire-kodecs-h265.md) - determines whether `rbsp` lives here or in `moq-dev/kodecs`

## Hosts

- linux - requires x86-64 Linux for Rattle proofs and Zen 5 AVX-512 benchmarking
- x86_64
