# Deferred compiler experiments and upkeep

## Goal

Keep `mir2wasm` soundness and `mir2llvm` on record without running them ahead of core `moq`/`kuic` ports, `snek ffi`, `snek js`, Rattle feature investigations, or moonshots.

Neither ships anything. Upkeep that only saves CPU time waits here too. `mir2rs` stays the backend for native code and `snek js` for the web until the maintainer decides otherwise.

## Plan

- **Deferred (`mir2wasm` soundness):** `m14` chose plain TypeScript (`snek js`) for the web, so a verified `MIR -> WASM` compiler has no immediate consumer.
- **Deferred (`mir2llvm`):** `mir2rs` already passes overflow freedom to `rustc`/LLVM, `noalias` gave at most 4% on tracks and hurt some codecs, and build-time wins matter only after `snek ffi` has real consumers.
- Decided 2026-12-23: ✅ defer `mir2wasm-soundness-spike` and `mir2llvm-spike` to `m17` behind active ports, feature investigations, and moonshots (rejected: keeping them in `m12`/`m15`).
