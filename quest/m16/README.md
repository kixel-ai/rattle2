# Moonshots and Wave 2 spikes

## Goal

High-upside bets that leverage Rattle's unique guarantees (linearity, `specs/Allows.antt` confinement, verified Linux syscalls, proven compression, and zero-`unsafe` SIMD) to prototype an experimental Rattle-native x86-64 QUIC relay and de-risk pure-Rattle codec kernels (`kodecs-h264` SIMD/CABAC and `kodecs-aac` bitstream/`f32` FFT IMDCT+QMF) before committing full production crates in their owning repositories.

## Plan

- **Linear QUIC packet sealing keys (done):** make `(PathId, packet number)` nonce reuse with one key unrepresentable using a linear key carrying a per-path monotonic ghost counter map ([README](/README.md#the-key-that-seals)).
- **Streaming verified DEFLATE (done):** extend Rattle's verified `examples/zlib` with sync flush and a kept window, and compare against `zlib-rs` for `moq-net` frame compression ([README](/README.md#deflate)).
- **Fallible collections (done):** a proven deque and seeded hash map that give an error instead of an abort, on unpatched Rattle ([README](/README.md#collections-that-can-run-out-of-memory)).
- **Experimental native x86-64 QUIC relay:** after [/quest/m16/native-kuic-provider-bridge](/quest/m16/native-kuic-provider-bridge.md) and [/quest/m16/native-quic-stream-session-adapter](/quest/m16/native-quic-stream-session-adapter.md), assemble `kuic`, `moq_track`, `moq_route`, `moq_auth`, `moq-lite` sessions/announcements/control, `native_ffi` (`rind`/`rustls`/UDP), Landlock sandboxing, and `specs/Allows.antt` OOM-abort freedom on Rattle allocations into an experimental x86-64 Linux relay binary that a stock `moq` client can play through (`mir2rs` stays the shipping backend pending a separate decision).
- **Wave 2 H.264 feasibility spike (done):** prototype `kodecs-h264` pure-Rattle `Simd` motion compensation + CABAC against hand-written `unsafe` AVX2/NEON ([README](/README.md#an-h264-decoders-kernels)). Full production `kodecs-h264` decoder crates would go directly to `moq-dev/kodecs` via [`m9/graduate`](/quest/m9/graduate/README.md) only if this spike passes and the maintainer approves (per [the root plan](/quest/README.md)); `kodecs-mpegts` ([moq-dev/kodecs#544](https://github.com/moq-dev/kodecs/issues/544)) and `moq.pro` `billing_core`/`auth_core` ([moq-dev/moq.pro#7523](https://github.com/moq-dev/moq.pro/issues/7523)) are tracked directly in their owning repositories rather than hosted here.
- **Wave 2 AAC feasibility spike (done):** `kodecs-aac` hostile bitstream and Huffman parsing, 1024/128-point IMDCT/MDCT and SBR QMF in `f32`, on `mir2rs`, `mir2wasmgc` and [TypeScript](/README.md#straight-to-typescript) ([README](/README.md#an-aac-decoders-kernels)). It recommends a go on [moq-dev/kodecs#556](https://github.com/moq-dev/kodecs/issues/556) through `mir2rs`, which the maintainer decides.

**Decisions**

- Decided 2026-12-25: ✅ run a bounded clean-room `kodecs-aac` kernel spike before committing full `kodecs-aac` production crates in `moq-dev/kodecs` ([moq-dev/kodecs#556](https://github.com/moq-dev/kodecs/issues/556)) (rejected: building a permanent shadow AAC codec in `rattle2`; rejected: starting full production `kodecs` quests without `f32`/`wasm32` SIMD & QMF measurements).
- Decided 2026-12-25: ✅ go on the H.264 spike, for CABAC and motion compensation first ([moq-dev/kodecs#568](https://github.com/moq-dev/kodecs/issues/568)). Rejected: the full decoder immediately, and no go.
- Decided 2026-12-23: ✅ plan these moonshots now, and defer pure-Rattle `moq_auth` JWT verify, hosting `moq.pro` verified cores in `rattle2` (later tracked directly in [moq-dev/moq.pro#7523](https://github.com/moq-dev/moq.pro/issues/7523)), and the `rind` `KeyedOnce` hybrid spike for now (keeping `rind` on Aeneas + Lean).
