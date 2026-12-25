# Optimize and wrap mir2js for MoQ's cores

## Goal

If the maintainer keeps `mir2js` as the web backend after [the WasmGC spike](/README.md#straight-to-webassembly-gc), bring `snek js` for MoQ's proven cores into order-of-magnitude parity with handwritten `moq/js` and WebAssembly on bundle size and speed, expose the unified `Api` TypeScript surface shared with [Node and React Native](/quest/m13/ffi-node-and-react-native.md), and split shipping exports from test harnesses (closing [#173](https://github.com/kixel-ai/rattle2/issues/173)).

Non-goals: running `mir2js`-only optimizations before the web-backend pick, duplicating verified MIR→MIR passes owned by [`rattle/miropt`](/quest/m14/miropt/README.md) or shared range/peer analyses owned by [`rattle-ir`](/quest/m13/rattle-ir-ranges-and-peers.md), or swapping downstream `moq/js` packages in `moq-dev/moq`.

## Plan

This epic holds the five `mir2js`-specific optimization, collection, byte-scan, export-split, and unified-`Api` quests behind a single web-backend gate so no `mir2js`-only work runs if WebAssembly GC wins, while shared infrastructure ([`rattle/miropt`](/quest/m14/miropt/README.md), [`rattle-ir` range/scalar-peer analysis](/quest/m13/rattle-ir-ranges-and-peers.md), and [`mir2llvm --target wasm32`](/quest/m13/llvm-wasm32.md)) proceeds unblocked.

- **Compiler & JS representation:** active-variant 1-slot data enums, GC-aware pure-free `Drop` elimination and dead drop-flag sweeping, and JS-specific read-only small `&T` / fixed-array scalarization layered on top of verified `rattle/miropt` output.
- **Single-copy collections:** a monomorphic JS B-tree in `js_std` at Rattle's internal `RawMap` boundary, cutting the 415 kB `BTreeMap` monomorphization tax and 3–18× map slowdown.
- **Hot loops & wide integers:** hash-pinned scalar / `TypedArray` stdlib byte scans, `rattle-ir`'s `mir/peers.txt` scalar-peer lowering for `rbsp::start_code`, boundary-safe field-range summaries, inline `number` fast-paths, and unboxed `(lo, hi)` `Int32` lowering for true-64-bit wrapping loops.
- **Shipping exports & tree-shaking:** separating shipping `[js]` exports from parity test harnesses in `snek.toml`, adding additive per-message `moq_wire` exports, and adding zero-copy header/span decoders for hot media payloads such as `Datagram`.
- **Unified TypeScript API:** emitting the shared `snek-ffi` `Api` surface directly from `mir2js` with zero-cost `[Symbol.dispose]()`, sound `U53` (proven `<= 2^53 - 1`) vs branded `U64`/`I64`/`U128`/`I128` integers, explicit zero-copy `Uint8Array` views, and one layout-erased `Vec<T>` class in `js_std`.

**Decisions**

- Decided 2026-12-25: ✅ gate all `mir2js`-only optimization, wrapper, and `#173` export-split quests behind [the `mir2wasmgc` spike](/README.md#straight-to-webassembly-gc) and the maintainer web-backend pick (preserving PR #285's pause so up to three `[L]` `mir2js`-only quests are not wasted if WasmGC wins, while unlocking them immediately in parallel if `mir2js` stays; rejected: running `mir2js` optimizations immediately in parallel with the spike; unblocking `moq_wire` splits ahead of the pick).

## Waiting

- Maintainer: pick the web backend, now that [the prototype of WebAssembly GC](/README.md#straight-to-webassembly-gc) is measured beside `mir2js`. For `moq_wire` it takes 251 kB gzipped in place of 540, and for `moq_auth` 51 in place of 107. Their recorded cases take 10 to 18 times less time in Node, Bun and Chromium, and a `BTreeMap` 10 to 30 times less. A `Uint8Array` costs a copy of 45 to 94 ns up to 3.8 kB, and 0.7 µs for 64 kB, so only a call as small as reading one varint is slower, 75 to 112 ns in place of 41 to 51. `mir2rs`'s WebAssembly is smaller yet at 157 kB and up to four times as fast, but brings an allocator and a `free` for each object.
  - Switch web packaging to `mir2wasmgc` (Recommended) - half of the bytes and a tenth of the time, with no regression in JavaScriptCore (drop this epic, and plan the graduation of the prototype: a `snek` command, bindings for objects, `CompareExchange` on one thread, and `wasm-opt` in the build)
  - Keep `mir2js` for the web - no WebAssembly to load and no copies, at twice the size and ten times the time until this epic's quests have run (clear this wait to run them in parallel, aided by [verified MIR optimization](/quest/m14/miropt/README.md))

