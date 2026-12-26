# [M] Wrap and verify MoQ's proven cores for the web

## Goal

On [`mir2wasmgc`](/README.md#straight-to-webassembly-gc), the web backend that the maintainer picked, finish differential parity and benchmarking for `moq_wire`, `moq_auth`, `moq_route`, `moq_mux_core`, `slab`, `moq_track`, `qmux`, `moq_json`, and `moq_msf` against Rattle's interpreter and `moq/js/{net,auth,qmux,hang}`, unblocking `moq_auth` graduation and `rust2` removal.

Not in scope: publishing npm packages, replacing packages in `moq-dev/moq`.

## Plan

[`snek js`](/README.md#straight-to-webassembly-gc) translates every crate. [PR #443](https://github.com/kixel-ai/rattle2/pull/443) adds the shared `snek-ffi` TypeScript declarations and dispatch table, typed wrappers, payload reservations and recorded QMux calls. It tests the WasmGC package against recordings in Node, Bun and Chromium. The separate `ffi/browser.mjs` harness exercises the rust2 binding. The [Node and React Native quest](/quest/m13/ffi-node-and-react-native.md) still needs to adapt `snek_ffi::ir::Api` to the shared generator. Only the WasmGC adapter exists today.

- **Differential `moq/js` and Chromium parity:** extend [`compare.ts`](/parity/js/compare.ts) and [`browser.mjs`](/ffi/browser.mjs) to compare against `moq/js` at a pinned commit on recorded and random inputs in Node, Bun, and Chromium.
- **Whole-script stepping:** run whole scripts through `moq_track` and `moq_route`, checking state after each step so aliasing bugs on copied MIR values show up.
- **Report card & trust base:** extend the whole-crate and single-function size measurements to a player message subset (checking whether [#173](https://github.com/kixel-ai/rattle2/issues/173) requires splitting `moq_wire::read`) and measure the missing V8/JSC timings for `moq_route`, `moq_mux_core`, `slab`, `moq_track`, `qmux`, `moq_json` and `moq_msf` beside `moq/js` and `snek rs` wasm32. State in [`README.md`](/README.md) what is proven (Rattle MIR only) vs tested (the chosen web backend, runtime, and JS/Wasm engines), and note whether each crate is ready to replace `moq/js`.

**Decisions**

- Decided 2026-12-26 (maintainer, /quest-run): ✅ `mir2wasmgc` for the web, with payloads in its linear memory, as long as none is copied only to lend it (rejected: [TypeScript](/README.md#straight-to-typescript), at twice the size and 17 times the time or more on the cores). [The benchmark on real web APIs](/README.md#through-streams-and-webcodecs) has it within 3% of that to receive in Chromium, and faster on the rest. Bun takes 0.12 µs more for a received frame of audio.
- Decided 2026-12-25: ✅ pause web-wrapper/parity completion behind [the `mir2wasmgc` spike](/README.md#straight-to-webassembly-gc) and the maintainer web-backend pick, keep [#173](https://github.com/kixel-ai/rattle2/issues/173) open until measured on the chosen backend, and rescope this quest from `[L]` to `[M]` covering the picked backend's caller-facing `Api`/`.d.ts` wrapper plus remaining parity/reporting (rejected: closing `#173` before measuring; blocking web graduation on the native addon chain).

## Related

- [Node and React Native](/quest/m13/ffi-node-and-react-native.md) - shares the `snek-ffi` `.d.ts` generator contract
- [moq_wire: one read and write for all messages can't be tree-shaken](https://github.com/kixel-ai/rattle2/issues/173) - measure on the chosen web backend before splitting `moq_wire::read`

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
