# Deferred compiler experiments and upkeep

## Goal

Keep `mir2wasm` soundness on record without running it ahead of core `moq`/`kuic` ports, `snek ffi`, `snek js`, Rattle feature investigations, or moonshots.

It ships nothing. Upkeep that only saves CPU time waits here too. `snek js` stays the backend for the web until the maintainer decides otherwise.

## Plan

- **Deferred (`mir2wasm` soundness):** `m14` chose plain TypeScript (`snek js`) for the web, so a verified `MIR -> WASM` compiler has no immediate consumer.
- **Done (`mir2llvm`):** decided 2026-12-24, ✅ [`mir2llvm`](/README.md#straight-to-llvm) becomes the backend of every native binding of `snek ffi`, for its build time and its correctness (rejected: `mir2rs` and `rustc` between Rattle and C). `mir2rs` stays for callers in Rust.
- Decided 2026-12-23: ✅ defer `mir2wasm-soundness-spike` and `mir2llvm-spike` to `m17` behind active ports, feature investigations, and moonshots (rejected: keeping them in `m12`/`m15`).
