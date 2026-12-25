# [S] Finish web parity and reporting for MoQ's proven cores

## Goal

On the web backend picked after [the WasmGC spike](/quest/m14/mir2wasmgc-spike.md), finish differential parity and benchmarking for `moq_wire`, `moq_auth`, `moq_route`, `moq_mux_core`, `slab`, `moq_track`, and `qmux` against Rattle's interpreter and `moq/js/{net,auth,qmux,hang}`, unblocking `moq_auth` graduation and `rust2` removal.

Not in scope: publishing npm packages, replacing packages in `moq-dev/moq`, or running speculative `mir2js`-only rewrites before the web-backend pick settles.

## Plan

[The README](/README.md#moqs-cores-and-their-maps) covers what already landed in PRs #257 and #272 (`snek js` compiles every export of all seven crates with Rattle's `Vec`, `String`, `Arc`, and `BTreeMap`). Once [the WasmGC spike](/quest/m14/mir2wasmgc-spike.md) reports and the maintainer picks the web backend below, finish the remaining parity and report-card tail:

- **Record `qmux` single calls:** [`qmux`](/README.md#qmux) has whole scripts recorded but no single calls; record them first with `rattle/on.sh fedora`.
- **Differential `moq/js` and Chromium parity:** extend [`compare.ts`](/parity/js/compare.ts) and [`browser.mjs`](/ffi/browser.mjs) to compare against `moq/js` at a pinned commit on recorded and random inputs in Node, Bun, and Chromium.
- **Whole-script stepping:** run whole scripts through `moq_track` and `moq_route`, checking state after each step so aliasing bugs on copied MIR values show up.
- **Report card & trust base:** measure shipped gzipped size (whole crate vs single function / player message subset, checking whether [#173](https://github.com/kixel-ai/rattle2/issues/173) requires splitting `moq_wire::read`) and V8/JSC speed beside `moq/js` and `snek rs` wasm32. State in [`README.md`](/README.md) what is proven (Rattle MIR only) vs tested (the chosen web backend, runtime, and JS/Wasm engines), and note whether each crate is ready to replace `moq/js`.

**Decisions**

- Decided 2026-12-25: ✅ pause web-parity completion behind [the `mir2wasmgc` spike](/quest/m14/mir2wasmgc-spike.md) and the maintainer web-backend pick, drop the pre-planned contingent `mir2js/` fallback epic (re-planning only measured optimizations if `mir2js` is picked), keep [#173](https://github.com/kixel-ai/rattle2/issues/173) open until measured on the chosen backend, and shrink this quest from `[L]` to the remaining `[S]` parity/reporting tail (rejected: keeping 5 contingent `mir2js/` quests open before the spike reports; closing `#173` before measuring).

## Waiting

- Maintainer: after [the WasmGC spike](/quest/m14/mir2wasmgc-spike.md) reports gzipped size, V8/JSC speed, and `Uint8Array` copy cost for `varint`, `comb`, `moq_auth`, and `moq_wire` beside `mir2js`, pick the web backend before finishing `moq/js` parity, `moq_auth` JS graduation, and evaluating [#173](https://github.com/kixel-ai/rattle2/issues/173)
  - Switch web packaging to `mir2wasmgc` (Recommended) - if the spike materially cuts `moq_wire`/`moq_auth` bundle size and matches or beats `mir2js` across Node, Bun, and Chromium without prohibitive `Uint8Array` copy overhead
  - Keep `mir2js` for the web - if WasmGC regresses on JSC/Safari speed or `Uint8Array` copy overhead, then finish parity here and scope only the measured `mir2js` optimizations needed

## Required

- [Spike mir2wasmgc](/quest/m14/mir2wasmgc-spike.md) - supplies the measured WasmGC size, speed, and copy-cost comparison for the web-backend pick

## Related

- [Node and React Native](/quest/m13/ffi-node-and-react-native.md) - shares the `snek-ffi` `.d.ts` generator contract
- [moq_wire: one read and write for all messages can't be tree-shaken](https://github.com/kixel-ai/rattle2/issues/173) - measure on the chosen web backend before splitting `moq_wire::read`

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
