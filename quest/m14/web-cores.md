# [M] Wrap and verify MoQ's proven cores for the web

## Goal

On [`mir2wasmgc`](/README.md#straight-to-webassembly-gc), the web backend that the maintainer picked, expose the caller-facing TypeScript `Api` / `.d.ts` surface (shared with [Node and React Native](/quest/m13/ffi-node-and-react-native.md)) and finish differential parity and benchmarking for `moq_wire`, `moq_auth`, `moq_route`, `moq_mux_core`, `slab`, `moq_track`, `qmux`, `moq_json`, and `moq_msf` against Rattle's interpreter and `moq/js/{net,auth,qmux,hang}`, unblocking `moq_auth` graduation and `rust2` removal.

Not in scope: publishing npm packages, replacing packages in `moq-dev/moq`.

## Plan

[`snek js`](/README.md#straight-to-webassembly-gc) translates every crate. Finish the caller-facing API, parity, and report card:

- **Payloads stay where they are:** keep one in a [reserved region](/mir2wasmgc/glue.mjs) of the module's memory and pass an export its header alone, [as the benchmark does](/README.md#through-streams-and-webcodecs). Where a function also keeps bytes of its own in the slice's place, the shell copies the whole slice to the collector's heap, reserved or not.
- **Caller-facing TypeScript `Api` & `.d.ts`:** emit a typed caller-facing wrapper and `.d.ts` for `mir2wasmgc` over a shared `.d.ts` generator in `snek-ffi` (whichever of this quest or [Node and React Native](/quest/m13/ffi-node-and-react-native.md) lands first builds the shared generator and the other consumes it): zero-cost `[Symbol.dispose]()` on owned handles, branded `U53` (proven `<= 2^53 - 1` via `Repr::valid`) vs `U64`/`I64`/`U128`/`I128`, zero-copy `Uint8Array` views of reserved regions alone, and a call that says it copies to lend any other `Uint8Array` as a `&[u8]`, and typed handle/struct/enum wrappers in a caller's terms (replacing raw array/start/length and positional-list exports).
- **Record `qmux` single calls:** [`qmux`](/README.md#qmux) has whole scripts recorded but no single calls; record them first with `rattle/on.sh fedora`.
- **Differential `moq/js` and Chromium parity:** extend [`compare.ts`](/parity/js/compare.ts) and [`browser.mjs`](/ffi/browser.mjs) to compare against `moq/js` at a pinned commit on recorded and random inputs in Node, Bun, and Chromium.
- **Whole-script stepping:** run whole scripts through `moq_track` and `moq_route`, checking state after each step so aliasing bugs on copied MIR values show up.
- **Report card & trust base:** measure shipped gzipped size (whole crate vs single function / player message subset, checking whether [#173](https://github.com/kixel-ai/rattle2/issues/173) requires splitting `moq_wire::read`) and V8/JSC speed beside `moq/js` and `snek rs` wasm32. State in [`README.md`](/README.md) what is proven (Rattle MIR only) vs tested (the chosen web backend, runtime, and JS/Wasm engines), and note whether each crate is ready to replace `moq/js`.

**Decisions**

- Decided 2026-12-26 (maintainer, /quest-run): ✅ `mir2wasmgc` for the web, with payloads in its linear memory, as long as none is copied only to lend it (rejected: [TypeScript](/README.md#straight-to-typescript), at twice the size and 17 times the time or more on the cores). [The benchmark on real web APIs](/README.md#through-streams-and-webcodecs) has it within 3% of that to receive in Chromium, and faster on the rest. Bun takes 0.12 µs more for a received frame of audio.
- Decided 2026-12-25: ✅ pause web-wrapper/parity completion behind [the `mir2wasmgc` spike](/README.md#straight-to-webassembly-gc) and the maintainer web-backend pick, keep [#173](https://github.com/kixel-ai/rattle2/issues/173) open until measured on the chosen backend, and rescope this quest from `[L]` to `[M]` covering the picked backend's caller-facing `Api`/`.d.ts` wrapper plus remaining parity/reporting (rejected: closing `#173` before measuring; blocking web graduation on the native addon chain).

## Related

- [Node and React Native](/quest/m13/ffi-node-and-react-native.md) - shares the `snek-ffi` `.d.ts` generator contract
- [moq_wire: one read and write for all messages can't be tree-shaken](https://github.com/kixel-ai/rattle2/issues/173) - measure on the chosen web backend before splitting `moq_wire::read`

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks

## Waiting

- Completed: The shared generator emits branded scalars, named handle/struct/enum wrappers, and crate and owner namespaces. The WasmGC runtime exposes those namespaces while retaining the checked low-level call for replay tooling.
- Completed: `ffi/test.sh typescript`, `just track-js`, `just qmux-js`, the WasmGC web replay and headless Chromium runner exercise the recorded corpus. Whole-script traces for `moq_track` and `moq_route` remain encoded as fixed-width state words and are checked against each recorded answer.
- Completed: `just gc-bench` records the Node, Bun and Chromium report card for its four measured benchmark crates and the whole-crate versus `messages::read` size comparison in `README.md`. Issue #173 remains open pending an application-specific player export set.
- Waiting: `parity/js/compare.ts` compares the recorded rattle2-moq corpus with moq/js in Node. The WasmGC package has not yet been put on that same moq/js corpus in Bun and Chromium, so no drop-in replacement claim is made.
- Waiting: the seven web-core crates without gc-bench caller corpora have no V8 or JavaScriptCore timings. README names them explicitly instead of filling the report card with estimates.
- Maintainer (action): choose whether to redesign the shared generator around one serialized namespace/type table and finish WasmGC-to-moq/js browser parity plus the seven missing benchmark corpora, accept the remaining review findings, or drop this PR before another review lock.
