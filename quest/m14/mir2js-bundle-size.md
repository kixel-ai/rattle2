# [M] Shrink mir2js TypeScript bundles for MoQ's Phase 1 browser cores

## Goal

`snek js` compiles `moq_wire`, `moq_route`, `moq_track`, `qmux`, `moq_auth`, `moq_mux_core`, and `slab` to compact, tree-shakeable TypeScript whose shipped gzipped size is competitive with or smaller than the `rust2-wasm` `.wasm` baseline (bringing `moq_wire` down from 602 KB and `moq_route` down from 782 KB gzipped measured in [PR #272](https://github.com/kixel-ai/rattle2/pull/272)), so `snek js` replaces `moq`'s `0.23/rust2-wasm` across all Phase 1 browser packages.

Non-goals: translating Rust browser I/O (`WebTransport`, `WebSocket`, `fetch`, WebCrypto), which stays in thin handwritten TypeScript in `moq`.

## Plan

Decided 2026-12-25: ✅ replace `kixel-ai/rust2` with `kixel-ai/rattle2` across `moq` `0.23` — drop `0.23/rust2-wasm` in favor of `snek js` + thin handwritten TS browser I/O glue (rejected: keeping `rust2-wasm` in `moq` `0.23`).

- **Small-function inlining & MIR compaction in [`mir2js`](/mir2js):**
  - Inline trivial single-use and tiny wrapper functions during `mir2js` lowering (eliminating thousands of small helper calls emitted across `moq_route`'s ~10k+ functions and `moq_wire`).
  - Share layout-polymorphic collection helpers (`BTreeMap` / `Vec` internals where JS arrays already erase element size) instead of emitting a separate monomorphized copy for every key/value layout.
- **Tree-shakeable per-message wire exports (`moq_wire`):**
  - Export per-message read/write entrypoints beside `moq_wire`'s unified `read`/`write` so a browser player bundler drops unused `moq-lite` and `moq-transport` message arms ([kixel-ai/rattle2#173](https://github.com/kixel-ai/rattle2/issues/173)).
- **Verification & measurement:**
  - Keep every interpreter replay (Node, Bun, headless Chromium, plus debug build in Node) and planted-bug test green; plant regressions catching a mis-inlined call and a mis-shared collection layout.
  - Record before/after minified+gzipped bytes (full package and single-message player slice) and V8/Bun timings for all seven MoQ cores beside `moq/js` and the `mir2rs` `.wasm` table in [`README.md`](/README.md#other-languages).

## Required

- [Compile MoQ's proven cores to TypeScript](/quest/m14/mir2js-collections-and-moq.md) - lands the seven MoQ cores and `BTreeMap` support in `mir2js` first

## Related

- [Replace 0.23 rust2-wasm and rust2-ffi plans with rattle2](https://github.com/moq-dev/moq/issues/13782) - `moq` `0.23` browser cutover consuming compact `snek js` output
- [moq_wire: one read and write for all messages can't be tree-shaken](https://github.com/kixel-ai/rattle2/issues/173) - per-message wire tree-shaking

## Hosts

- linux - runs from committed or fetched MIR (x86-64 Linux only if `moq_wire`'s `.rt` exports change)
- x86_64
