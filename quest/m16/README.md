# Moonshots and Wave 2 spikes

## Goal

High-upside bets that leverage Rattle's unique guarantees (linearity, `specs/Allows.antt` confinement, verified Linux syscalls, proven compression, and zero-`unsafe` SIMD) to eliminate whole bug classes, prototype an experimental Rattle-native x86-64 QUIC relay, and de-risk Wave 2's two highest-upside bets before committing full production crates in their owning repositories.

## Plan

- **Linear QUIC packet sealing keys:** make `(PathId, packet number)` nonce reuse with one key unrepresentable using a linear key carrying a per-path monotonic ghost counter map.
- **Streaming verified DEFLATE:** extend Rattle's verified `examples/zlib` with sync flush and a kept window, and compare against `zlib-rs` for `moq-net` frame compression.
- **Experimental native x86-64 QUIC relay:** assemble `kuic`, `moq_track`, `moq_route`, `moq_auth`, `moq-lite` sessions/announcements/control, `native_ffi` (`rind`/`rustls`/UDP), Landlock sandboxing, and `specs/Allows.antt` OOM-abort freedom on Rattle allocations into an experimental x86-64 Linux relay binary that a stock `moq` client can play through (`mir2rs` stays the shipping backend pending a separate decision).
- **Wave 2 feasibility spikes:** prototype Rattle-first `kixel-00` wire/auth-scope/0-RTT link handling across `mir2rs`, `snek js`, and `snek ffi`, and prototype `kodecs-h264` pure-Rattle `Simd` motion compensation + CABAC against hand-written `unsafe` AVX2/NEON. Full production crates (`kixel-00`/`moq-lite-08`, full `kodecs-h264` decoder retiring Verus, `kodecs-mpegts`, and `moq.pro` `billing_core`/`auth_core`) will live directly in their owning repositories via [`m9/graduate`](/quest/m9/graduate/README.md).

**Decisions**

- Decided 2026-12-23: ✅ plan these three moonshots now, and defer pure-Rattle `moq_auth` JWT verify, `moq.pro` verified cores, and the `rind` `KeyedOnce` hybrid spike for now (keeping `rind` on Aeneas + Lean).
