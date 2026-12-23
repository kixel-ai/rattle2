# [L] Real SIMD lowering in mir2rs (AVX2/NEON/wasm32 simd128) on H.264 SATD and SIMD wire kernels

## Goal

Replace `mir2rs`'s scalarized `core::array::from_fn` SIMD lowering with real target vector intrinsics (`std::arch` x86-64 SSE2/AVX2, aarch64 NEON, `wasm32` `simd128`) plus missing `VectorOp`s (`swizzle`/shuffle, horizontal reductions, interleave), then prove and benchmark `kodecs-h264`'s `satd4x4`/`forward4x4` (57% of H.264 encode time) and a SIMD varint/header-masking kernel in native Rattle `Simd<T, N>` against hand-written Rust.

## Plan

- Extend `rattle/mirtext` and `mir2rs` (`parse.rs`, `body.rs`, `rt.rs`) to support additional `VectorOp`s needed by real DSP/wire kernels (shuffle/`swizzle`, reductions, lane widen/narrow) and lower `Simd<T, N>` operations to target SIMD intrinsics on x86-64 (SSE2/AVX2), aarch64 (NEON), and `wasm32` (`simd128`) with a clean scalar fallback on targets lacking the ISA.
- Port and prove `kodecs-h264/src/encode/transform.rs` (`satd4x4`, `forward4x4`, `quant4x4`) and a SIMD MoQ/QUIC varint/UTF-8-path/header-masking kernel using Rattle's `Simd<T, N>` and `core::slice::chunk_at_mut`, proving `#![never_panics]`, `#[total]`, and equivalence against scalar reference functions.
- Benchmark `swole sim` instructions and wall-clock speed against `kodecs-h264` and scalar `mir2rs` (`array::from_fn`) across x86-64, aarch64 (or cross-check), and `wasm32-wasip1` (`simd128`), verifying bit-for-bit parity with Rattle's interpreter, ASan, Miri (scalar path), and planted lane-order bugs.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
