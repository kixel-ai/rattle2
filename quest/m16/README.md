# Moonshots and Wave 2 spikes

## Goal

High-upside bets that leverage Rattle's unique guarantees (linearity, `specs/Allows.antt` confinement, verified Linux syscalls, proven compression, and zero-`unsafe` SIMD) to eliminate whole bug classes, prototype an experimental Rattle-native x86-64 QUIC relay, and de-risk Wave 2's two highest-upside bets before committing full production crates in their owning repositories.

## Plan

- **Linear QUIC packet sealing keys:** make `(PathId, packet number)` nonce reuse with one key unrepresentable using a linear key carrying a per-path monotonic ghost counter map.
- **Streaming verified DEFLATE:** extend Rattle's verified `examples/zlib` with sync flush and a kept window, and compare against `zlib-rs` for `moq-net` frame compression.
- **Experimental native x86-64 QUIC relay:** assemble `kuic`, `moq_track`, `moq_route`, `moq_auth`, `moq-lite` sessions/announcements/control, `native_ffi` (`rind`/`rustls`/UDP), Landlock sandboxing, and `specs/Allows.antt` OOM-abort freedom on Rattle allocations into an experimental x86-64 Linux relay binary that a stock `moq` client can play through (`mir2rs` stays the shipping backend pending a separate decision).
- **Verified Linux eBPF `sk_reuseport` + XDP steering (`mir2llvm --target bpfel`):** add a fail-closed `bpfel` target to `mir2llvm` and compile proven zero-heap QUIC/SRT header and CID routing logic (`kuic_packet`, `kuic_tokens`) into kernel-verified `sk_reuseport` and XDP filters parity-tested against Rattle's interpreter, establishing a proven replacement path for hand-assembled BPF in `moq` and `moq.pro`.
- **Cloudflare Workers edge control-plane WASM (`mir2rs` → `wasm32`):** package proven `moq_auth`, `moq_msf`, `moq_json`, and `moq_wire` with `wasm-opt -Oz` and thin TypeScript/WebCrypto Ed25519 JWT glue verified inside local `workerd` (non-goal: QUIC/UDP media relays on Workers).
- **WASM linear-memory time-travel protocol viewer:** compile the full 3-layer deterministic simulator (`kuic_connection` → `moq_session` → `moq_jitter`) to `wasm32` with single-copy `WebAssembly.Memory` keyframe snapshots (`O(memory size)` plus bounded forward replay) and a minimal zero-install static HTML trace viewer.
- **Wave 2 feasibility spikes:** prototype Rattle-first `kixel-00` wire/auth-scope/0-RTT link handling across `mir2rs`, `snek js`, and `snek ffi`, and prototype `kodecs-h264` pure-Rattle `Simd` motion compensation + CABAC against hand-written `unsafe` AVX2/NEON. Full production `kixel-00`/`moq-lite-08` and `kodecs-h264` decoder crates would go directly to their owning repositories via [`m9/graduate`](/quest/m9/graduate/README.md) only if these spikes pass and the maintainer approves each (per [the root plan](/quest/README.md)); `kodecs-mpegts` ([moq-dev/kodecs#544](https://github.com/moq-dev/kodecs/issues/544)) and `moq.pro` `billing_core`/`auth_core` ([moq-dev/moq.pro#7523](https://github.com/moq-dev/moq.pro/issues/7523)) are tracked directly in their owning repositories rather than hosted here.

**Decisions**

- Decided 2026-12-23: ✅ plan these three moonshots now, and defer pure-Rattle `moq_auth` JWT verify, hosting `moq.pro` verified cores in `rattle2` (later tracked directly in [moq-dev/moq.pro#7523](https://github.com/moq-dev/moq.pro/issues/7523)), and the `rind` `KeyedOnce` hybrid spike for now (keeping `rind` on Aeneas + Lean).
