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

- Decided 2026-12-25: ✅ hold the pick until [the benchmark on real web APIs](/README.md#through-streams-and-webcodecs) reports, as JavaScript might be faster where payloads cross them (rejected: picking from the first spike alone).
- Decided 2026-12-25: ✅ pause web-wrapper/parity completion behind [the `mir2wasmgc` spike](/README.md#straight-to-webassembly-gc) and the maintainer web-backend pick, drop the pre-planned contingent `mir2js/` fallback epic (re-planning only measured optimizations if `mir2js` is picked), keep [#173](https://github.com/kixel-ai/rattle2/issues/173) open until measured on the chosen backend, and rescope this quest from `[L]` to `[M]` covering the picked backend's caller-facing `Api`/`.d.ts` wrapper plus remaining parity/reporting (rejected: keeping 5 contingent `mir2js/` quests open before the spike reports; closing `#173` before measuring; blocking web graduation on the native addon chain).

## Waiting

- Maintainer: pick the web backend. **[The benchmark on real web APIs](/README.md#through-streams-and-webcodecs) says go for `mir2wasmgc`.** It times MoQ's receive and publish loops through `ReadableStream`, `WritableStream` and WebCodecs in Chromium, with each payload in the module's memory, beside the quickest loop that `mir2js` has. **Receiving is a tie:** 0.98 of the time for 200 B of audio, 1.03 for 8 kB of video, 1.01 for 64 kB and 1.02 for 256 kB, which is 4 µs of 201. Leaving payloads in JavaScript and lending only headers is as fast on video. **Publishing is faster:** 0.78, 0.81, 0.91 and 0.97. Datagrams take 0.8, control messages 0.19 to 0.54, and a scan for Annex B units 0.24. Node and Bun, which have no WebCodecs, receive large frames within 4%, and all but received frames faster. Bun is slower to receive audio, 0.29 µs a frame in place of 0.17, or 6 µs of each second at 50 frames a second, and 8 kB, 1.46 in place of 1.33. `moq_wire` takes 251 kB gzipped in place of 540, and `moq_auth` 52 in place of 107. Their recorded cases take 17 to 33 times less time, and a `BTreeMap` 10 to 30 times less. Only a call as small as reading one varint out of a `Uint8Array` is slower, 75 to 112 ns in place of 41 to 51. `mir2rs`'s WebAssembly is smaller yet at 157 kB and up to four times as fast, but brings an allocator and a `free` for each object. Not measured: a real WebTransport connection (the streams are local), Safari itself, and enums as subtypes. All of it is only tested and measured, as Rattle proves the MIR and nothing of either translator, the glue, the engine or the web's APIs
  - Switch web packaging to `mir2wasmgc` (Recommended) - half of the bytes, a 17th of the time or less on the cores, and within 3% to receive where payloads cross the web's APIs in Chromium, if none is copied only to lend it. The prototype then needs a `snek` command, bindings for objects, `CompareExchange` on one thread, arithmetic on `i128` for four exports of `moq_mux_core`, and `wasm-opt` in the build
  - Keep `mir2js` for the web - no WebAssembly to load and no copy to lend a header or a small call's bytes, at twice the size, 17 times the time or more on the cores, and 2 to 5 times on control messages. Then finish parity here and scope only the measured `mir2js` optimizations needed

## Related

- [Node and React Native](/quest/m13/ffi-node-and-react-native.md) - shares the `snek-ffi` `.d.ts` generator contract
- [moq_wire: one read and write for all messages can't be tree-shaken](https://github.com/kixel-ai/rattle2/issues/173) - measure on the chosen web backend before splitting `moq_wire::read`

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
