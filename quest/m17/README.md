# Deferred compiler experiments and upkeep

## Goal

Keep `mir2llvm` on record without running it ahead of core `moq`/`kuic` ports, `snek ffi`, `snek js`, Rattle feature investigations, or moonshots.

It ships nothing. Upkeep that only saves CPU time waits here too. `mir2rs` stays the backend for native code and `snek js` for the web until the maintainer decides otherwise.

## Plan

- **`mir2wasm` soundness (done):** Rattle [proves](/README.md#what-the-modules-compute) that the modules compute what the MIR says, for functions without floats. `m14` chose plain TypeScript (`snek js`) for the web, so nothing needs that compiler yet, and [what other programs need](https://github.com/kixel-ai/rattle2/issues/217) waits for something that does.
- **Deferred (`mir2llvm`):** `mir2rs` already passes overflow freedom to `rustc`/LLVM, `noalias` gave at most 4% on tracks and hurt some codecs, and build-time wins matter only after `snek ffi` has real consumers.
- Decided 2026-12-23: ✅ defer the `mir2wasm` soundness spike and `mir2llvm-spike` to `m17` behind active ports, feature investigations, and moonshots (rejected: keeping them in `m12`/`m15`).
