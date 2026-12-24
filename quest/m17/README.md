# Deferred compiler experiments and upkeep

## Goal

Keep `mir2wasm` soundness on record without running it ahead of core `moq`/`kuic` ports, `snek ffi`, `snek js`, Rattle feature investigations, or moonshots.

It ships nothing. Upkeep that only saves CPU time waits here too. `mir2rs` stays the backend for native code and `snek js` for the web until the maintainer decides otherwise.

## Plan

- **Deferred (`mir2wasm` soundness):** `m14` chose plain TypeScript (`snek js`) for the web, so a verified `MIR -> WASM` compiler has no immediate consumer.
- **Done (`mir2llvm`):** [the spike](/README.md#straight-to-llvm) says not to go on. The facts gain about 1%, and only an unoptimized build from nothing is about 10 times faster.
- Decided 2026-12-23: ✅ defer `mir2wasm-soundness-spike` and `mir2llvm-spike` to `m17` behind active ports, feature investigations, and moonshots (rejected: keeping them in `m12`/`m15`).
