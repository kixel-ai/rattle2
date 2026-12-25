# Deferred compiler experiments and upkeep

## Goal

Keep `mir2wasm` soundness on record without running it ahead of core `moq`/`kuic` ports, `snek ffi`, `snek js`, Rattle feature investigations, or moonshots.

It ships nothing. Upkeep that only saves CPU time waits here too. `snek js` stays the backend for the web until the maintainer decides otherwise.

## Plan

- **`mir2wasm` soundness (done):** Rattle [proves](/README.md#what-the-modules-compute) that the modules compute what the MIR says, for functions without floats. `m14` chose plain TypeScript (`snek js`) for the web, so nothing needs that compiler yet, and [what other programs need](https://github.com/kixel-ai/rattle2/issues/217) waits for something that does.
- **Done (`mir2llvm`):** decided 2026-12-24, ✅ [`mir2llvm`](/README.md#straight-to-llvm) becomes the backend of every native binding of `snek ffi`, for its build time and its correctness (rejected: `mir2rs` and `rustc` between Rattle and C). `mir2rs` stays for callers in Rust.
- Decided 2026-12-23: ✅ defer the `mir2wasm` soundness spike and `mir2llvm-spike` to `m17` behind active ports, feature investigations, and moonshots (rejected: keeping them in `m12`/`m15`).
