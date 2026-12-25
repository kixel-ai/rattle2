# [M] Spike proven kodecs-h264 SIMD motion compensation and CABAC core

## Goal

Build and prove the two riskiest unverified pieces of `kodecs-h264`'s decoder—pure-Rattle `Simd` luma 6-tap FIR and chroma bilinear motion compensation (zero `unsafe`) plus the hostile-bitstream CABAC arithmetic decoding engine—verify bit-exact output against `kodecs-h264` and ITU-T H.264.1 conformance streams, and benchmark SSE2, AVX2, ARM64 NEON, and `wasm32` `simd128` against `kodecs-h264`'s hand-written `unsafe` SIMD to inform whether to port the full `kodecs-h264` decoder directly in `moq-dev/kodecs` (retiring all 65 `unsafe` blocks and Verus's `kodecs-h264/verify`).

Non-goals: porting slice/macroblock reconstruction, deblocking, or the full H.264 decoder in this spike, or adding a permanent `kodecs-h264` decoder shadow port inside `rattle2`.

## Plan

Decided 2026-12-24 (`/quest-plan`):
- ✅ Run this MC SIMD + CABAC spike in `rattle2` first and hold the full `kodecs-h264` decoder plan until observed benchmarks and `mir2rs` SIMD-lowering results land; if `go`, target the **full** `kodecs-h264` decoder directly in `moq-dev/kodecs` (via [`m9/graduate`](/quest/m9/graduate/README.md)) to eliminate all 65 `unsafe` blocks and retire Verus (`kodecs-h264/verify`, 407 items) completely, keeping `kodecs-srt` out of Wave 2 (rejected: planning the full decoder epic upfront; scoping to only the unverified surface while keeping Verus; adding `kodecs-srt` to Wave 2).

**Clean-room rule (matches `moq-dev/kodecs`'s `AGENTS.md`):**

- Work strictly from `kodecs-h264`, the ITU-T H.264 specification, papers, and permissively licensed references (OpenH264, edge264). Never read FFmpeg, x264, or other copyleft codec source while writing code; benchmarking and testing against them is fine.

**Prototype scope (~700–1,000 LOC `.rt`, zero `unsafe`, `#![total]`, `#![never_panics]`):**

1. **`rattle/h264_mc_spike`** (`avx2 = true`, `targets = ["host", "asan", "wasm32", "armv7", "simd"]`):
   - Luma 6-tap FIR half-pel/quarter-pel interpolation—1D horizontal/vertical `clip((tap6 + 16) >> 5)` and 2D diagonal center half-pel `clip((j1 + 512) >> 10)` over unrounded intermediates (using `Simd<i32, N>` for the second pass, since `j1` spans roughly `-2550..10710` per tap and reaches ~475,000, overflowing `i16`), plus quarter-pel averaging and chroma bilinear interpolation (plain and averaged) using pure Rattle `Simd<u8, N>` / `Simd<i16, N>` / `Simd<i32, N>` beside scalar reference functions (`clip` to `0..=255`).
   - **Prove (MIR only, 64-bit `core`/`alloc`):** every kernel ends, never panics, never overflows, stays strictly in bounds of its reference/destination slices, and produces the exact value of the ITU-T H.264 Section 8.4.2.2 scalar formula (SIMD ≡ scalar).
2. **`rattle/h264_cabac_spike`:**
   - Core CABAC arithmetic decoding engine from `kodecs-h264/src/decode/cabac.rs` (`decode_decision`, `decode_bypass`, `terminate`, renormalization loop, and context-model transitions) with no `#![targets(..)]`.
   - **Prove (MIR only, 64-bit `core`/`alloc`):** `#![total]` and `#![never_panics]` on arbitrary hostile bytes, maintaining `codIRange >= 256` after `decode_decision`, `decode_bypass`, and a `terminate` returning `false` (`0`), while a `terminate` returning `true` (`1`) ends the arithmetic engine without renormalizing (preventing further bin reads until re-initialized, as in `I_PCM`), with bounded renormalization iterations per bin.

**Verify and benchmark (tested only: `mir2rs` SIMD lowering, `rustc`, LLVM, and conformance runs):**

- Verify bit-exact parity against Rattle's interpreter across debug, release, ASan, `wasm32`, `armv7`, and SIMD modes (`SSE2`, `AVX2`, `NEON`, `simd128`, `--cfg mir2rs_scalar`).
- Verify bit-exact parity against `kodecs-h264`'s scalar MC kernels on random blocks and CABAC decoding across `kodecs-h264`'s 99 ITU-T H.264.1 conformance streams.
- Benchmark directly against `kodecs-h264`'s hand-written `unsafe` SIMD (`kernels` bench + `swole` instruction counts) on x86-64 (SSE2 and AVX2), ARM64 (NEON via `just on azure-arm`), and `wasm32` (`simd128` in wasmtime).
- Specifically audit and report:
  1. Any MIR SIMD operations refused by `mir2rs/src/simd.rs` (e.g., narrowing saturating packs, variable shuffles, gathers) and the exact minimal `mir2rs` additions needed if any.
  2. ARM64 NEON chroma bilinear summation-order sensitivity (`kodecs` PR #524 observed up to 60% regression on equivalent source).
  3. Report-only calibration against `kodecs-h264`'s hand-written baseline (not an artificial gate, e.g. noting how close MC lands to hand-written AVX2/NEON and CABAC to Rust) so the maintainer can make the go/no-go call.
- Document proven vs. tested boundaries in `README.md`. If `go`, file a follow-up issue in `moq-dev/kodecs` (citing the observed benchmarks and [`m9/graduate`](/quest/m9/graduate/README.md)) to port the full H.264 decoder directly in `kodecs` and retire Verus.

## Related

- [Graduate proven crates into owning repositories](/quest/m9/graduate/README.md) - provides the standalone toolchain for hosting the full decoder directly in `moq-dev/kodecs` if this spike passes
- [kodecs-h265 and rbsp graduation](https://github.com/moq-dev/kodecs/issues/539) - Vertical Slice #1 proving `snek` inside `moq-dev/kodecs`
- [Port kodecs-mpegts to native Rattle](https://github.com/moq-dev/kodecs/issues/544) - companion Wave 2 integer-only codec port in `moq-dev/kodecs`

## Hosts

- linux - Rattle proofs run on x86-64 Linux; also run `just on azure-arm` for ARM64 NEON benchmarks
- x86_64
