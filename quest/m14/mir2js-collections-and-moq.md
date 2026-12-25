# [L] Compile MoQ's proven cores to TypeScript

## Goal

`moq_wire`, `moq_auth`, `moq_route`, `moq_mux_core`, `slab`, `moq_track` and `qmux` become tree-shakeable TypeScript with no WebAssembly. They answer as Rattle's interpreter does, and as `moq/js/{net,auth,qmux,hang}` do where those have the same function.

Not in scope: publishing, and replacing a package of `moq`.

## Plan

[The README](/README.md#moqs-cores-and-their-maps) says what is there: `snek js` takes every export of all seven crates, with Rattle's own `Vec`, `String`, `Arc` and `BTreeMap`. What is left — once [the WasmGC spike](/quest/m14/mir2wasmgc-spike.md) reports and the maintainer keeps `mir2js` in [the `mir2js` optimization epic](/quest/m14/mir2js/README.md) — is running `moq/js` parity checks, recording `qmux` single calls, exercising whole scripts, and publishing the final crate-by-crate size and speed report card.

**An API for callers**

- Built by [Unified Api TypeScript surface, Symbol.dispose, and layout-erased Vec](/quest/m14/mir2js/unified-api-and-js-std.md) sharing one `.d.ts` generator in `snek-ffi` with [Node and React Native](/quest/m13/ffi-node-and-react-native.md) (with zero-cost `[Symbol.dispose]()`, branded `U53` for values proven `<= 2^53 - 1` vs `U64`/`I64`/`U128`/`I128`, zero-copy `Uint8Array` `&[u8]` inputs, and layout-erased `Vec<T>` in `js_std`), counted in the final sizes.
- `BTreeMap` (including `moq_auth`'s `Grant` fields) is served by the single-copy JS B-tree at the `RawMap` boundary ([Single-copy JS B-tree at the RawMap boundary](/quest/m14/mir2js/rawmap-btree.md)) instead of 74 monomorphized Rattle copies.

**What a crate would have to use first**

None of the seven uses these, so they stay refused by name. Counted on their MIR, those use `BTreeMap` and `BTreeSet`, `VecDeque`, `Arc`, and vectors of 16 and 32 bytes.

- **`HashMap`:** its table fills 64-bit words that it reads as bytes, which a block of slots can't hold. Rattle's functions for that table would need ones of ours, as [`instead.mir`](/mir2js/src/instead.mir) does. JavaScript's `Map` iterates in another order than Rattle's.
- **`dyn`:** the whole program is known, so a table becomes a switch over the types that reach it. Refuse one that isn't closed, and test dispatch across every concrete variant.

**Size and speed of the code**

The compiler, collection, byte-scan, export-split, and unified-`Api` work is factored into the gated [`/quest/m14/mir2js/`](/quest/m14/mir2js/README.md) epic (running only if the maintainer keeps `mir2js` after `mir2wasmgc-spike`, on top of [`rattle/miropt`](/quest/m14/miropt/README.md) and [`rattle-ir`](/quest/m13/rattle-ir-ranges-and-peers.md)):

- [Active-variant enums, GC drop elimination, and JS-specific lowering in mir2js](/quest/m14/mir2js/enums-and-gc-drops.md) - cuts non-map bundle bloat (383–406 slot enums, 440/444 GC-dead custom drops, JS-specific scalarization).
- [Single-copy JS B-tree at the RawMap boundary](/quest/m14/mir2js/rawmap-btree.md) - eliminates the 415 kB `BTreeMap` tax and 3–18× map slowdown.
- [Scalarized stdlib byte scans and fast 64-bit arithmetic in mir2js](/quest/m14/mir2js/simd-and-wide-ops.md) - fixes 10–20× stdlib SIMD scans and wide-int slowdowns.
- [Split shipping exports and add per-message moq_wire exports](/quest/m14/mir2js/wire-splits-and-exports.md) - removes test-harness bloat from shipped packages and owns [#173](https://github.com/kixel-ai/rattle2/issues/173).
- [Unified Api TypeScript surface, Symbol.dispose, and layout-erased Vec](/quest/m14/mir2js/unified-api-and-js-std.md) - emits the shared `Api` surface and layout-erased `Vec<T>`.

**Checks**

- Compare with `moq/js` at a pinned commit on the recorded inputs and on random ones. [`compare.ts`](/parity/js/compare.ts) does that for auth and media, and [`browser.mjs`](/ffi/browser.mjs) runs a suite in Chromium, on rust2's WebAssembly. Reuse both and extend them, and don't write them again.
- [`qmux`](/README.md#qmux) has whole scripts recorded but no single calls, so do that first with `rattle/on.sh fedora`.
- Have [`replay.mjs`](/mir2js/tests/replay.mjs) exercise the layout-erased `Vec<T>` class in `js_std` by taking apart and reassembling every recorded `Vec` of structs, nested collections, and `Vec<usize>` across all seven crates.
- Run whole scripts through `moq_track` and `moq_route`, and check after each step, so a value that is shared where MIR copies it shows.
- The replays cost the gate most of what `mir2js`'s tests do. Faster code makes them cheaper, so measure them again after that.

**Measure**

- For each crate: the shipped gzipped size (excluding test harnesses) when a bundler takes all of it and when it takes one function or a player message subset, beside `moq/js`.
- Speed in V8 on Node, Bun, and Chromium, with the WebAssembly of `snek rs` (and `mir2llvm` WASM sidecars for DSP crates if landed) in a table of its own.
- Say for each crate whether it could replace `moq`'s JavaScript, and if not, what stands in the way.
- The README says what is proven, which is Rattle's MIR alone, and what is tested: `mir2js`, its runtime, the JS `RawMap` B-tree, and V8.

**Decisions**

- Decided 2026-12-25: ✅ pause remaining `mir2js` wrapper work and JS-only optimizations (including the five quests in [`/quest/m14/mir2js/`](/quest/m14/mir2js/README.md) and splitting `moq_wire::read` for `#173`) behind [the `mir2wasmgc` spike](/quest/m14/mir2wasmgc-spike.md) and the maintainer web-backend pick — intentionally holding [`retire-moq-auth.md`](/quest/m14/retire-moq-auth.md) and [`delete-rust2.md`](/quest/m14/delete-rust2.md) briefly so `moq_auth` does not graduate on `mir2js` right before a potential web-backend switch (rejected: graduating `moq_auth` JS on `mir2js` first; running `mir2js` optimizations immediately in parallel with the spike; halting PR #272).

## Required

- [Spike mir2wasmgc](/quest/m14/mir2wasmgc-spike.md) - supplies the measured WasmGC size, speed, and copy-cost comparison for the web-backend pick
- [Optimize and wrap mir2js for MoQ's cores](/quest/m14/mir2js/README.md) - holds the web-backend pick and completes the five `mir2js` optimization, `RawMap` B-tree, `#173` export-split, and unified-`Api` quests before final `moq/js` parity and reporting

## Related

- [Node and React Native](/quest/m13/ffi-node-and-react-native.md) - shares the `snek-ffi` `.d.ts` generator contract
- [Verified MIR optimizer](/quest/m14/miropt/README.md) - shared verified inlining/DCE/SROA feeding all backends
- [Shared range analysis and verified scalar-peer selection in rattle-ir](/quest/m13/rattle-ir-ranges-and-peers.md) - shared range and scalar-peer analysis
- [Opt-in mir2llvm WASM sidecar packaging for DSP and codec crates](/quest/m14/mir2js-wasm-sidecar.md) - optional `/wasm` sidecar packaging for compute/DSP crates

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
