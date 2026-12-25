# Optimize and wrap mir2js for MoQ's cores

## Goal

If the maintainer keeps `mir2js` as the web backend after [the WasmGC spike](/quest/m14/mir2wasmgc-spike.md), bring `snek js` for MoQ's proven cores into order-of-magnitude parity with handwritten `moq/js` and WebAssembly on bundle size and speed, expose the unified `Api` TypeScript surface shared with [Node and React Native](/quest/m13/ffi-node-and-react-native.md), and split shipping exports from test harnesses (closing [#173](https://github.com/kixel-ai/rattle2/issues/173)).

Non-goals: running `mir2js`-only optimizations before the WasmGC spike reports, duplicating verified MIR→MIR passes owned by [`rattle/miropt`](/quest/m14/miropt/README.md) or shared range/peer analyses owned by [`rattle-ir`](/quest/m13/rattle-ir-ranges-and-peers.md), or swapping downstream `moq/js` packages in `moq-dev/moq`.

## Plan

This epic holds the five `mir2js`-specific optimization, collection, byte-scan, export-split, and unified-`Api` quests behind a single web-backend gate so no `mir2js`-only work runs if WebAssembly GC wins, while shared infrastructure ([`rattle/miropt`](/quest/m14/miropt/README.md), [`rattle-ir` range/scalar-peer analysis](/quest/m13/rattle-ir-ranges-and-peers.md), [`mir2llvm --target wasm32`](/quest/m13/llvm-wasm32.md), and the shared `.d.ts` generator in [Node and React Native](/quest/m13/ffi-node-and-react-native.md)) proceeds unblocked.

- **Compiler & JS representation:** active-variant 1-slot data enums, GC-aware pure-free `Drop` elimination and dead drop-flag sweeping, and JS-specific read-only small `&T` / fixed-array scalarization layered on top of verified `rattle/miropt` output.
- **Single-copy collections:** a monomorphic JS B-tree in `js_std` at Rattle's internal `RawMap` boundary, cutting the 415 kB `BTreeMap` monomorphization tax and 3–18× map slowdown.
- **Hot loops & wide integers:** hash-pinned scalar / `TypedArray` stdlib byte scans, `rattle-ir`'s `mir/peers.txt` scalar-peer lowering for `rbsp::start_code`, boundary-safe field-range summaries, inline `number` fast-paths, and unboxed `(lo, hi)` `Int32` lowering for true-64-bit wrapping loops.
- **Shipping exports & tree-shaking:** separating shipping `[js]` exports from parity test harnesses in `snek.toml`, adding additive per-message `moq_wire` exports, and adding zero-copy header/span decoders for hot media payloads such as `Datagram`.
- **Unified TypeScript API:** emitting the shared `snek-ffi` `Api` surface directly from `mir2js` with zero-cost `[Symbol.dispose]()`, sound `U53` (proven `<= 2^53 - 1`) vs branded `U64`/`I64`/`U128`/`I128` integers, explicit zero-copy `Uint8Array` views, and one layout-erased `Vec<T>` class in `js_std`.

**Decisions**

- Decided 2026-12-25: ✅ gate all `mir2js`-only optimization, wrapper, and `#173` export-split quests behind [the `mir2wasmgc` spike](/quest/m14/mir2wasmgc-spike.md) and the maintainer web-backend pick (preserving PR #285's pause so up to three `[L]` `mir2js`-only quests are not wasted if WasmGC wins, while unlocking them immediately in parallel if `mir2js` stays; rejected: running `mir2js` optimizations immediately in parallel with the spike; unblocking `moq_wire` splits ahead of the pick).

## Waiting

- Maintainer: after [the WasmGC spike](/quest/m14/mir2wasmgc-spike.md) reports gzipped size, V8/JSC speed, and `Uint8Array` copy cost for `varint`, `comb`, `moq_auth` and `moq_wire` beside `mir2js`, pick the web backend before running `mir2js`-only optimizations, finishing `moq` JS wrappers, or splitting `moq_wire::read` for [#173](https://github.com/kixel-ai/rattle2/issues/173)
  - Switch web packaging to `mir2wasmgc` (Recommended) - if the spike materially cuts `moq_wire`/`moq_auth` bundle size and matches or beats `mir2js` across Node, Bun and Chromium without prohibitive `Uint8Array` copy overhead (drop this epic and finish web graduation on WasmGC)
  - Keep `mir2js` for the web - if WasmGC regresses on JSC/Safari speed or `Uint8Array` copy overhead, then clear this wait to run the `mir2js` optimization, `RawMap`, `#173` split, and unified-`Api` quests in parallel (aided by [verified MIR optimization](/quest/m14/miropt/README.md))

## Required

- [Spike mir2wasmgc](/quest/m14/mir2wasmgc-spike.md) - supplies the measured WasmGC size, speed, and copy-cost comparison for the web-backend pick
