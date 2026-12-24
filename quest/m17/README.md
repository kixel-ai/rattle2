# Deferred compiler experiments and upkeep

## Goal

Keep `mir2wasm` soundness on record without running it ahead of core `moq`/`kuic` ports, `snek ffi`, `snek js`, Rattle feature investigations, or moonshots.

It ships nothing. Upkeep that only saves CPU time waits here too. `mir2rs` stays the backend for native code and `snek js` for the web until the maintainer decides otherwise.

## Plan

- **Deferred (`mir2wasm` soundness):** `m14` chose plain TypeScript (`snek js`) for the web, so a verified `MIR -> WASM` compiler has no immediate consumer.
- **Done, and deleted (`mir2llvm`):** [the spike](/README.md#straight-to-llvm) said not now. The facts gained about 1%, and only an unoptimized build from nothing was about 10 times faster.
- Decided 2026-12-23: ✅ defer `mir2wasm-soundness-spike` and `mir2llvm-spike` to `m17` behind active ports, feature investigations, and moonshots (rejected: keeping them in `m12`/`m15`).
- Decided 2026-12-24: ✅ delete `mir2llvm`, and keep its results in the [README](/README.md#straight-to-llvm) and its code in [history](https://github.com/kixel-ai/rattle2/commit/75381208a7f084c26782f35d2a8d987882632389) (rejected: keeping a crate that nothing ships and the gate doesn't fully check).
- Decided 2026-12-24: ✅ `mir2rs` and `rustc` carry `snek ffi` (rejected: `mir2llvm` for languages other than Rust, as decided 2026-12-23).
- Decided 2026-12-24: ✅ the goal stays pure Rattle, in two steps. First the runtime and glue of `snek ffi` move to Rattle. Then comes a way to compile for ARM64, Apple, Windows and Android without `rustc`. The candidates are LLVM, from the commit above, and a backend written in Rattle, and we choose when the first step is done.
