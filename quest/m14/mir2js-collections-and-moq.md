# [L] Compile MoQ's proven cores to TypeScript

## Goal

`moq_wire`, `moq_auth`, `moq_route`, `moq_mux_core`, `slab`, `moq_track` and `qmux` become tree-shakeable TypeScript with no WebAssembly. They answer as Rattle's interpreter does, and as `moq/js/{net,auth,qmux,hang}` do where those have the same function.

Not in scope: publishing, and replacing a package of `moq`.

## Plan

[The README](/README.md#moqs-cores-and-their-maps) says what is there: `snek js` takes every export of all seven crates, with Rattle's own `Vec`, `String`, `Arc` and `BTreeMap`. What is left is an API for callers, the comparison with `moq/js`, and the size and speed of each crate.

**An API for callers**

- Wrap the flat exports in the unified `Api` surface from [Unified Api TypeScript surface, Symbol.dispose, and layout-erased Vec](/quest/m14/mir2js-unified-api-and-js-std.md) (shared with [Node and React Native](/quest/m13/ffi-node-and-react-native.md), with zero-cost `[Symbol.dispose]()`, branded `U64`/`U53`, zero-copy `Uint8Array` `&[u8]` inputs, and layout-erased `Vec<T>` in `js_std`), and count that surface in the final sizes.
- `BTreeMap` (including `moq_auth`'s `Grant` fields) moves to a single-copy JS B-tree at the `RawMap` boundary ([Single-copy JS B-tree at the RawMap boundary](/quest/m14/mir2js-rawmap-btree.md)) instead of 74 monomorphized Rattle copies.

**What a crate would have to use first**

None of the seven uses these, so they stay refused by name. Counted on their MIR, those use `BTreeMap` and `BTreeSet`, `VecDeque`, `Arc`, and vectors of 16 and 32 bytes.

- **`HashMap`:** its table fills 64-bit words that it reads as bytes, which a block of slots can't hold. Rattle's functions for that table would need ones of ours, as [`instead.mir`](/mir2js/src/instead.mir) does. JavaScript's `Map` iterates in another order than Rattle's.
- **`dyn`:** the whole program is known, so a table becomes a switch over the types that reach it. Refuse one that isn't closed. Plant a wrong case.

**Size and speed of the code**

The compiler, collection, byte-scan, export-split, and DSP sidecar optimizations are split into parallel quests so this quest finishes `moq/js` parity checks, `qmux` single-call recording, whole-script checks, and the final crate-by-crate report card:

- [Active-variant enums, GC drop elimination, and MIR-opt in mir2js](/quest/m14/mir2js-enums-and-gc-drops.md) - cuts non-map bundle bloat (383–406 slot enums, 440/444 GC-dead custom drops, un-inlined helpers).
- [Single-copy JS B-tree at the RawMap boundary](/quest/m14/mir2js-rawmap-btree.md) - eliminates the 415 kB `BTreeMap` tax and 3–18× map slowdown.
- [Scalarized stdlib byte scans and fast 64-bit arithmetic in mir2js](/quest/m14/mir2js-simd-and-wide-ops.md) - fixes 10–20× stdlib SIMD scans and wide-int slowdowns.
- [Split shipping exports and add per-message moq_wire exports](/quest/m14/mir2js-wire-splits-and-exports.md) - removes test-harness bloat from shipped packages and owns [#173](https://github.com/kixel-ai/rattle2/issues/173).

**Checks**

- Compare with `moq/js` at a pinned commit on the recorded inputs and on random ones. [`compare.ts`](/parity/js/compare.ts) does that for auth and media, and [`browser.mjs`](/ffi/browser.mjs) runs a suite in Chromium, on rust2's WebAssembly. Reuse both and extend them, and don't write them again.
- [`qmux`](/README.md#qmux) has whole scripts recorded but no single calls, so do that first with `rattle/on.sh fedora`.
- Nothing calls the functions that a package has for a `Vec` of a struct, such as `Vec_Range_push`, but for `boundary`'s. Have [`replay.mjs`](/mir2js/tests/replay.mjs) take each recorded `Vec` apart with them and put it together again.
- Run whole scripts through `moq_track` and `moq_route`, and check after each step, so a value that is shared where MIR copies it shows.
- The replays cost the gate most of what `mir2js`'s tests do. Faster code makes them cheaper, so measure them again after that.

**Measure**

- For each crate: the shipped gzipped size (excluding test harnesses) when a bundler takes all of it and when it takes one function or a player message subset, beside `moq/js`.
- Speed in V8 on Node, Bun, and Chromium, with the WebAssembly of `snek rs` (and `mir2llvm` WASM sidecars for DSP crates) in a table of its own.
- Say for each crate whether it could replace `moq`'s JavaScript, and if not, what stands in the way.
- The README says what is proven, which is Rattle's MIR alone, and what is tested: `mir2js`, its runtime, the JS `RawMap` B-tree, and V8.

## Related

- [Node and React Native](/quest/m13/ffi-node-and-react-native.md) - shares the `.d.ts` contract
- [Active-variant enums, GC drop elimination, and MIR-opt in mir2js](/quest/m14/mir2js-enums-and-gc-drops.md) - cuts non-map bundle size and allocations
- [Single-copy JS B-tree at the RawMap boundary](/quest/m14/mir2js-rawmap-btree.md) - cuts the 415 kB `BTreeMap` tax and 3–18× map slowdown
- [Scalarized stdlib byte scans and fast 64-bit arithmetic in mir2js](/quest/m14/mir2js-simd-and-wide-ops.md) - fixes 10–20× stdlib SIMD scans and wide-int slowdowns
- [Split shipping exports and add per-message moq_wire exports](/quest/m14/mir2js-wire-splits-and-exports.md) - owns `#173`, test-harness export splitting, and zero-copy `Datagram` spans
- [Unified Api TypeScript surface, Symbol.dispose, and layout-erased Vec](/quest/m14/mir2js-unified-api-and-js-std.md) - emits the shared `Api` surface
- [Dual JS and mir2llvm WASM sidecar packaging for DSP and codec crates](/quest/m14/mir2js-wasm-sidecar.md) - optional `/wasm` sidecar seam for compute/DSP crates

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
