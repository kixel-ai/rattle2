# [L] Port H.264 6-tap luma and bilinear chroma MC to Rattle with proved AVX-512 vpmaddubsw asm fn

## Goal

Create a proved `rattle/h264_mc` crate covering H.264 §8.4.2.2 6-tap luma interpolation (`1, -5, 20, 20, -5, 1` for horizontal, vertical, diagonal, and quarter-pel averaging) and 2D bilinear chroma interpolation (`(8-fx, fx)` × `(8-fy, fy)`), with both portable `Simd` fallbacks and zero-frame AVX-512 `vpmaddubsw`/`vpermb` `asm fn` leaves extracted via [`asm2obj`](/quest/m19/asm2obj-leaf-bridge.md) into `mir2rs` and `mir2llvm`, matching `kodecs-h264/src/decode/mc` bit-for-bit and beating its x86-64 SSE2 luma and scalar chroma kernels on Zen 5 (`9950X`).

Non-goals: modifying `moq-dev/kodecs` directly in this PR, weighted prediction beyond bilinear/6-tap MC (unless trivial under the same spec), or CABAC/deblocking ports.

## Plan

Settled decisions:
- ✅ Include H.264 6-tap luma + bilinear chroma MC (`vpmaddubsw`/`vpermb`) in the AVX-512 `asm fn` lineup (rejected: `vpdpbusd` SATD/DCT, which loses lane density to `i16x32` `Simd`, and deferring MC — `kodecs-h264/src/decode/mc/simd.rs` currently only has 128-bit SSE2 on x86-64 and zero x86 chroma SIMD because SSE2 cannot multiply `u8` pixels straight into 16-bit sums).

Implementation:
- **Specs & portable Rattle reference (`rattle/h264_mc`):**
  - Specify H.264 §8.4.2.2.1 6-tap luma (`H`, `V`, `HV`, quarter-pel averaging, `4/8/16`-wide blocks) and §8.4.2.2.2 2D bilinear chroma (`2/4/8`-wide Cb/Cr pairs, `fx/fy ∈ 0..8`, put and average modes) in `specs/Lib.antt` directly from the ITU-T H.264 integer rounding equations.
  - Implement and prove `#![total]`, `#![never_panics]` portable `Simd` reference functions (matching `kodecs-h264`'s boundary geometry via Rattle ghost invariants so inner loops carry zero bounds checks on 64-bit).
- **Zero-frame AVX-512 `asm fn` leaves (`rattle/h264_mc_asm`):**
  - **Luma 6-tap H/HV (`vpmaddubsw` + `vpermb`):** multiply adjacent unsigned `u8` samples directly by signed tap weights `(1, -5, 20, 20, -5, 1)` into 16-bit sums across 16-wide rows in `zmm` without separate `u8→i16` widening or reload chains, proved bit-exact against `specs/Lib.antt`.
  - **Chroma 2D bilinear (`vpmaddubsw` + `vpermb`):** compute 4-tap `(8-fx)(8-fy), fx(8-fy), (8-fx)fy, fx·fy` weights directly from `u8` pixels into 16-bit rounded/shifted sums for 8-wide (and dual-plane Cb+Cr) rows in a single `zmm` pipeline, closing `kodecs-h264`'s x86-64 chroma SIMD gap.
  - Enforce zero negative-`rsp` stack accesses and zero relocations via `asm2obj`.
- **Parity, testing & benchmarks:**
  - Record interpreter calls (`mir/calls.txt`) and run differential parity against pinned `kodecs-h264/src/decode/mc` across every `(width, height, dx, dy, average)` combination and 100,000+ random reference planes in debug, release, ASan, QEMU `no-avx512`, ARM64 NEON, and WASM `simd128`.
  - Benchmark (`just rs-bench h264_mc --wall` + `just llvm-bench`) on Zen 5 (`desktop` Ryzen 9 9950X) beside `kodecs-h264`'s SSE2 luma and scalar x86-64 chroma kernels, recording instructions, ns/block, proof LoC, and proof time in [`README.md`](/README.md). If speedups beat `kodecs-h264` by ≥2×, file a follow-up issue in `moq-dev/kodecs` to wire `h264_mc` in.

## Required

- [Build asm2obj verified-leaf extractor and CPUID bridge for mir2rs and mir2llvm](/quest/m19/asm2obj-leaf-bridge.md) - supplies verified-leaf extraction and CPUID dispatch

## Hosts

- linux - requires x86-64 Linux with AVX-512 VBMI2+VNNI (e.g. `desktop` Ryzen 9 9950X) for Rattle proof and benchmarking
- x86_64
