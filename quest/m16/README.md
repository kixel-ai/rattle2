# Moonshots

## Goal

High-upside bets that leverage Rattle's unique guarantees (linearity, `specs/Allows.antt` confinement, verified Linux syscalls, and proven compression) to eliminate whole bug classes and ship a Rattle-native x86-64 QUIC relay.

## Plan

- **Linear QUIC packet sealing keys:** make nonce/packet-number reuse with one key unrepresentable using a linear key carrying a monotonic ghost counter.
- **Streaming verified DEFLATE:** extend Rattle's verified `examples/zlib` with sync flush and a kept window, and compare against `zlib-rs` for `moq-net` frame compression.
- **Native x86-64 QUIC relay:** assemble `kuic`, `moq_track`, `moq_route`, `moq_auth`, `native_ffi` (`rind`/`rustls`/UDP), Landlock sandboxing, and `specs/Allows.antt` OOM-abort freedom into one x86-64 Linux relay binary that a stock `moq` client can play through.

**Decisions**

- Decided 2026-12-23: ✅ plan these three moonshots now, and defer pure-Rattle `moq_auth` JWT verify, `moq.pro` verified cores, and the `rind` `KeyedOnce` hybrid spike for now (keeping `rind` on Aeneas + Lean).
