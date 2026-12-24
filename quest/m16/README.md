# Moonshots

## Goal

High-upside bets that leverage Rattle's unique guarantees (linearity, `specs/Allows.antt` confinement, verified Linux syscalls, and proven compression) to eliminate whole bug classes and prototype an experimental Rattle-native x86-64 QUIC relay.

## Plan

- **Linear QUIC packet sealing keys:** make `(PathId, packet number)` nonce reuse with one key unrepresentable using a linear key carrying a per-path monotonic ghost counter map.
- **Streaming verified DEFLATE:** extend Rattle's verified `examples/zlib` with sync flush and a kept window, and compare against `zlib-rs` for `moq-net` frame compression.
- **Experimental native x86-64 QUIC relay:** assemble `kuic`, `moq_track`, `moq_route`, `moq_auth`, `moq-lite` sessions/announcements/control, `native_ffi` (`rind`/`rustls`/UDP), Landlock sandboxing, and `specs/Allows.antt` OOM-abort freedom on Rattle allocations into an experimental x86-64 Linux relay binary that a stock `moq` client can play through (`mir2rs` stays the shipping backend pending a separate decision).

**Decisions**

- Decided 2026-12-23: ✅ plan these three moonshots now, and defer pure-Rattle `moq_auth` JWT verify, `moq.pro` verified cores, and the `rind` `KeyedOnce` hybrid spike for now (keeping `rind` on Aeneas + Lean).
