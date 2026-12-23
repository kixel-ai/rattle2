# [M] Deduplicate generic MIR functions in mir2rs to shrink WASM bundles

## Goal

Measure the hand-written Rust vs `mir2rs` `wasm32-wasip1` size baseline across `moq_wire` and `kixel-net-route` (currently 1.34 MB raw / 455 KB gzip, where 55% of code bytes are duplicated generic B-tree instantiations) and deduplicate generic MIR emission in `mir2rs` to slash WASM code size without losing interpreter, Miri, ASan, `armv7`, or 64-bit performance parity.

## Plan

- First record exact `.wasm` (release, `opt-level = "z"` and `"s"`, gzipped) baselines comparing `mir2rs` output against hand-written `moq` Rust for `moq_wire` and `kixel-net-route` (if merged) so the size win is grounded in real numbers.
- Analyze why `mir2rs` emits dozens of copies of identical generic MIR functions (such as `BTreeMap` helpers that Rattle compiled once with layout/vtable parameters) and lower shared generic bodies once in `mir2rs` (or fold structurally identical lowered functions / share type-erased helpers where MIR already erases them).
- Measure instruction counts (`swole sim`) on `kongest`, `moq_wire`, and `comb` to ensure hot paths do not regress when generic code is shared.
- Verify full parity against Rattle's interpreter across debug (`ub_checks`), release, ASan, Miri, `wasm32-wasip1`, `armv7`, and planted translator bugs.

## Related

- [Generate mir2rs Rust output at build time instead of committing mir.rs](/quest/m4/build-time-codegen.md)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
