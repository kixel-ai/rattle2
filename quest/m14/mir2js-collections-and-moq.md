# [M] Wrap and verify MoQ's proven cores for the web

## Goal

On the web backend picked after [the WasmGC spike](/README.md#straight-to-webassembly-gc), expose the caller-facing TypeScript `Api` / `.d.ts` surface (shared with [Node and React Native](/quest/m13/ffi-node-and-react-native.md)) and finish differential parity and benchmarking for `moq_wire`, `moq_auth`, `moq_route`, `moq_mux_core`, `slab`, `moq_track`, and `qmux` against Rattle's interpreter and `moq/js/{net,auth,qmux,hang}`, unblocking `moq_auth` graduation and `rust2` removal.

Not in scope: publishing npm packages, replacing packages in `moq-dev/moq`, or running speculative `mir2js`-only rewrites before the web-backend pick settles.

## Plan

[The README](/README.md#moqs-cores-and-their-maps) covers what already landed in PRs #257 and #272 (`snek js` compiles every export of all seven crates with Rattle's `Vec`, `String`, `Arc`, and `BTreeMap`). Once the maintainer picks the web backend below, finish the caller-facing API, parity, and report card:

- **Caller-facing TypeScript `Api` & `.d.ts`:** emit a typed caller-facing wrapper and `.d.ts` for the picked web backend (`mir2wasmgc` or `mir2js`) over a shared `.d.ts` generator in `snek-ffi` (whichever of this quest or [Node and React Native](/quest/m13/ffi-node-and-react-native.md) lands first builds the shared generator and the other consumes it): zero-cost `[Symbol.dispose]()` on owned handles, branded `U53` (proven `<= 2^53 - 1` via `Repr::valid`) vs `U64`/`I64`/`U128`/`I128`, explicit zero-copy `Uint8Array` views for `&[u8]`, and typed handle/struct/enum wrappers in a caller's terms (replacing raw array/start/length and positional-list exports).
- **Record `qmux` single calls:** [`qmux`](/README.md#qmux) has whole scripts recorded but no single calls; record them first with `rattle/on.sh fedora`.
- **Differential `moq/js` and Chromium parity:** extend [`compare.ts`](/parity/js/compare.ts) and [`browser.mjs`](/ffi/browser.mjs) to compare against `moq/js` at a pinned commit on recorded and random inputs in Node, Bun, and Chromium.
- **Whole-script stepping:** run whole scripts through `moq_track` and `moq_route`, checking state after each step so aliasing bugs on copied MIR values show up.
- **Report card & trust base:** measure shipped gzipped size (whole crate vs single function / player message subset, checking whether [#173](https://github.com/kixel-ai/rattle2/issues/173) requires splitting `moq_wire::read`) and V8/JSC speed beside `moq/js` and `snek rs` wasm32. State in [`README.md`](/README.md) what is proven (Rattle MIR only) vs tested (the chosen web backend, runtime, and JS/Wasm engines), and note whether each crate is ready to replace `moq/js`.

**Decisions**

- Decided 2026-12-25: ✅ hold the pick until [the benchmark on real web APIs](/quest/m14/mir2wasmgc-web-api-bench.md) reports, as JavaScript might be faster where payloads cross them (rejected: picking from the first spike alone).
- Decided 2026-12-25: ✅ pause web-wrapper/parity completion behind [the `mir2wasmgc` spike](/README.md#straight-to-webassembly-gc) and the maintainer web-backend pick, drop the pre-planned contingent `mir2js/` fallback epic (re-planning only measured optimizations if `mir2js` is picked), keep [#173](https://github.com/kixel-ai/rattle2/issues/173) open until measured on the chosen backend, and rescope this quest from `[L]` to `[M]` covering the picked backend's caller-facing `Api`/`.d.ts` wrapper plus remaining parity/reporting (rejected: keeping 5 contingent `mir2js/` quests open before the spike reports; closing `#173` before measuring; blocking web graduation on the native addon chain).
- Decided 2026-12-25: ✅ defer [#390](https://github.com/kixel-ai/rattle2/issues/390) (`mir2js` emitting `14.02 MiB` / `10,402` functions for `moq_route`, filed in PR #371) behind the web-backend pick here rather than starting a `mir2js` optimization quest before the pick settles (rejected: planning a `mir2js` `RawMap` consolidation or emitter-only dedup quest now; closing `#390` prematurely). Measured on `moq_route/index.ts` (`14.02 MiB`, `10,402` emitted functions after `12,871` folded): `9,809` (`94.3%`) are distinct monomorphized `MonoFuncId`s (`vars.key` adds only `593` extra copies across `17` functions, mostly allocator wrappers); normalizing `rs.Wide`/`number` and block kinds removes only `317` additional functions (`3.0%`); normalizing all callee names caps at `4,797` functions / `7.97 MiB` (`2.2×` functions, `1.75×` bytes); `moq_route` calls `Arc::strong_count` and even eliding all `1,047` non-export `impl-Drop` functions plus DCE and `fold` caps at `8,647` functions / `12.12 MiB` (`1.2×`). The dominant driver is `std::collections::btree_map` + `btree_set` (`6,339` functions, `60.9%`, `9.02 MiB`, `64.6%` across ~80–112 `<K, V>` instantiations whose flattened parameter arities and slot strides prevent folding). Re-plan a `RawMap` B-tree consolidation (and optional drop/callee dedup) only if `mir2js` stays after the pick.

## Waiting

- Maintainer: pick the web backend once [the benchmark on real web APIs](/quest/m14/mir2wasmgc-web-api-bench.md) reports, which rewrites this item. So far [the prototype of WebAssembly GC](/README.md#straight-to-webassembly-gc) is measured beside `mir2js`. For `moq_wire` it takes 251 kB gzipped in place of 540, and for `moq_auth` 51 in place of 107. Their recorded cases take 10 to 18 times less time in Node, Bun and Chromium, and a `BTreeMap` 10 to 30 times less. A `Uint8Array` costs a copy of 45 to 94 ns up to 3.8 kB, and 0.7 µs for 64 kB, so only a call as small as reading one varint is slower, 75 to 112 ns in place of 41 to 51. `mir2rs`'s WebAssembly is smaller yet at 157 kB and up to four times as fast, but brings an allocator and a `free` for each object. The numbers are of enums as a tag and shared slots. A subtype for each variant and a null for `None` were planned but [not built](/README.md#straight-to-webassembly-gc), and might change them. So might payloads that stay in JavaScript, which that benchmark tries
  - Switch web packaging to `mir2wasmgc` (Recommended) - unless the benchmark says otherwise: half of the bytes and a tenth of the time, with no regression in JavaScriptCore. The prototype then needs a `snek` command, bindings for objects, `CompareExchange` on one thread, and `wasm-opt` in the build
  - Keep `mir2js` for the web - no WebAssembly to load and no copies, at twice the size and ten times the time. Then finish parity here and scope only the measured `mir2js` optimizations needed

## Required

- [Benchmark mir2wasmgc and mir2js across real web APIs](/quest/m14/mir2wasmgc-web-api-bench.md) - gives the go or no-go that the pick waits for

## Related

- [Node and React Native](/quest/m13/ffi-node-and-react-native.md) - shares the `snek-ffi` `.d.ts` generator contract
- [moq_wire: one read and write for all messages can't be tree-shaken](https://github.com/kixel-ai/rattle2/issues/173) - measure on the chosen web backend before splitting `moq_wire::read`
- [mir2js: moq_route becomes 14.7 MB of TypeScript, with 1,053 copies of a drop](https://github.com/kixel-ai/rattle2/issues/390) - measured `6,339` functions (`60.9%`) / `9.02 MiB` (`64.6%`) in `btree_map`/`btree_set`; re-plan a `RawMap` consolidation only if `mir2js` stays after the web-backend pick

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
