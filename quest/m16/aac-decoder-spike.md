# [M] Spike proven kodecs-aac bitstream parser, f32 FFT IMDCT/MDCT, and SBR QMF kernels

## Goal

Run a bounded feasibility spike in `rattle2` (following the completed [H.264 kernel spike](/README.md#an-h264-decoders-kernels) — no permanent shadow codec inside `rattle2`) on the riskiest kernels of a full `kodecs-aac` codec (hostile `AudioSpecificConfig`/ADTS/Huffman bitstream decoding, `f32`/`Simd<f32, N>` FFT-based 1024/128-point IMDCT/MDCT with KBD/sine windowing and overlap-add, and 32/64-band SBR FFT QMF filterbanks using no 64-bit-only `*_faithful` intrinsics) to produce measured accuracy, speed, bundle-size, and proof-cost numbers for go/no-go on building `kodecs-aac` directly in `moq-dev/kodecs` via [`m9/graduate`](/quest/m9/graduate/README.md) ([moq-dev/kodecs#556](https://github.com/moq-dev/kodecs/issues/556)).

Non-goals: building a full AAC decoder/encoder or permanent shadow crate inside `rattle2`, or authoring `moq-dev/kodecs` production quests before this spike reports observed numbers and web-backend (`mir2rs` `wasm32`, `snek js`, `mir2wasmgc`) results.

## Plan

**Clean-room rule (mandatory):** work strictly from ISO/IEC 14496-3, published papers, and permissively licensed references (MIT `oxideav-aac`, Apache-2.0 AOSP `libxaac`). Never read FFmpeg, FAAD2, Symphonia, or other copyleft/MPL codec source while writing code; differential testing and benchmarking against FFmpeg 9.0, ISO/IEC 14496-26 vectors, and `oxideav-aac` is fine.

Decided 2026-12-25:
- ✅ Run a bounded clean-room kernel spike (`AudioSpecificConfig`/ADTS/Huffman + `f32`/`Simd<f32, N>` 1024/128 IMDCT/MDCT + 32/64-band SBR QMF without 64-bit-only `*_faithful` intrinsics) and evaluate `mir2rs` (`SSE2`, `AVX2+FMA`, `NEON`, `wasm32` `simd128`) alongside `snek js` (`mir2js`) and `mir2wasmgc` before committing full `kodecs-aac` production crates in `moq-dev/kodecs` (rejected: building a full shadow AAC codec in `rattle2`; rejected: starting production `moq-dev/kodecs` crates without measuring `f32` SIMD/QMF accuracy, `wasm32` portability, and proof turnaround).

Implementation (zero `unsafe` in `.rt`, `#![total]`, `#![never_panics]`):

- **Hostile-bitstream parser + canonical Huffman spectral decode:**
  - Implement `AudioSpecificConfig` (explicit and implicit SBR/PS signaling, including GPAC's 1-bit-short explicit SBR/PS extension), ADTS frame headers, and canonical AAC Huffman spectral decoding (codebooks 1–11 + escape codes).
  - Resolve fixed output sample rate and channel layout at `AudioSpecificConfig` parse time (mono through 7.1 + PCE) without a synthetic silent AU warmup frame, and reject mid-stream shape shifts.
  - Prove `#![total]`, `#![never_panics]`, no out-of-bounds reads or integer overflows on arbitrary hostile bytes, and bounded loop iterations per AU.
- **Float DSP kernels (`f32` / `MaybeNan<f32>` + `Simd<f32, N>`, `avx2 = true`, `targets = ["host", "asan", "wasm32", "armv7", "simd"]`):**
  - Implement FFT-based 1024- and 128-point IMDCT (decode) and forward 1024/128 MDCT (AAC-LC encode) with KBD/sine windowing and overlap-add.
  - Implement SBR 32-band analysis and 64-band synthesis FFT-based QMF filterbanks using precomputed `f32` twiddle/window/QMF tables or pure radix/polynomial arithmetic with zero 64-bit-only `*_faithful` lane transcendentals so `wasm32` (`+simd128`) and `armv7` compile cleanly.
  - Prove `#![total]`, `#![never_panics]`, strict slice bounds, and termination across every transform stage (following [`rattle/comb`](/rattle/comb)'s precedent where bounds and termination are proven and numerical accuracy is verified differentially).
- **Verification, benchmarks, and go/no-go report (proven vs tested):**
  - **Proven:** 64-bit Rattle MIR of the spike `.rt` crates (`#![total]`, `#![never_panics]`, memory/index safety, overflow freedom, and bounded iterations). **Tested only:** `mir2rs` / `mir2js` / `mir2wasmgc` codegen, numerical accuracy against `f64`/FFmpeg 9.0, and cross-architecture benchmarks.
  - **Interpreter parity:** bit-exact parity against Rattle's interpreter across `debug`, `release`, `asan`, `wasm32`, `armv7`, and SIMD modes (`SSE2`, `AVX2+FMA`, `NEON` via `just on azure-arm`, `wasm32` `simd128`, `--cfg mir2rs_scalar`).
  - **Numerical accuracy:** differential checks against `f64` reference math / FFmpeg 9.0 confirming whether `f32` IMDCT + QMF meets ISO/IEC 14496-26 accuracy (comparing against `oxideav-aac 0.2.0`'s `1.315e-3` RMS and FFmpeg's `4.933e-8`).
  - **Speed and bundle-size comparison:** benchmark `mir2rs` on x86-64 (`SSE2`, `AVX2+FMA`), ARM64 (`NEON` via `just on azure-arm`), and `wasm32` (`simd128` in wasmtime) against `oxideav-aac 0.2.0` and FFmpeg 9.0 / `@moq/libav`, plus compile the spike kernels through `snek js` (`mir2js`) and `mir2wasmgc` to compare web bundle size and runtime speed.
  - **Audit report:** document (1) any `f32` / `Simd<f32, N>` MIR ops or static float tables refused or pessimal in `mir2rs`, `mir2js`, or `mir2wasmgc`, (2) ergonomics and zero-alloc behavior of caller-owned planar + interleaved `f32` scratch buffers across `mir2rs` and web backends, (3) proof and build turnaround times for float-heavy `.rt` modules, and (4) a concrete go/no-go recommendation for [moq-dev/kodecs#556](https://github.com/moq-dev/kodecs/issues/556).
  - Run `just mir --upload` on the spike crates and `just ci` on x86-64 Linux.

## Closes

- [Spike proven kodecs-aac bitstream parser, f32 FFT IMDCT/MDCT, and SBR QMF kernels](https://github.com/kixel-ai/rattle2/issues/352)

## Related

- [kodecs-aac full codec tracking issue](https://github.com/moq-dev/kodecs/issues/556) - downstream consumer waiting on this spike's go/no-go report
- [kodecs-h265 and rbsp graduation](https://github.com/moq-dev/kodecs/issues/539) - Vertical Slice #1 for `m9/graduate` in `kodecs`
- [Graduate proven crates into their owning repositories](/quest/m9/graduate/README.md) - standalone `snek` and crates.io `.rs` materialization
- [Benchmark mir2wasmgc against mir2js on real web APIs](/README.md#through-streams-and-webcodecs) - web backend benchmark (done) informing `@moq/browser`

## Hosts

- linux - proving the new Rattle spike crates and uploading MIR requires Rattle on x86-64 Linux (with `just on azure-arm` for NEON benchmarks)
- x86_64
