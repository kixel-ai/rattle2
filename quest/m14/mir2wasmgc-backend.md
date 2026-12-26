# [M] Make mir2wasmgc the backend of snek js

## Goal

`snek js` compiles a crate to a web package of WebAssembly by [`mir2wasmgc`](/README.md#straight-to-webassembly-gc), for each crate that the web takes: `moq_wire`, `moq_auth`, `moq_route`, `moq_mux_core`, `slab`, `moq_track`, `qmux`, `moq_json` and `moq_msf`. Each gives what Rattle's interpreter gives on every call that it recorded, in Node, Bun and Chromium, and nothing that JavaScript passes breaks what Rattle's proof takes as given.

Not in scope: the caller-facing `Api` and `.d.ts`, parity with `moq/js`, and the report card, which [the web quest](/quest/m14/mir2js-collections-and-moq.md) owns.

## Plan

- **`snek js`:** write the module, its glue and its description, with `wasm-opt` in the build and its version pinned. [`bench/run.py`](/mir2wasmgc/bench/run.py) runs it by hand today.
- **First translate all nine crates and list what is refused.** [`tests/crates.rs`](/mir2wasmgc/tests/crates.rs) replays only `moq_wire`, `moq_auth` and `moq_mux_core` of them, and `mir2js` translated all nine. Known so far: there are no bindings for objects, no `CompareExchange` on one thread, and no arithmetic on `i128`, which four exports of `moq_mux_core` need. If the list is much longer, split this quest.
- **Borrows from JavaScript:** Rattle's proof takes for granted that a `&mut` overlaps nothing else that is borrowed or given away, and that a `&str` is UTF-8. The shell checks only a slice's length. Refuse an address range that overlaps a `&mut` slice's, an object passed twice where one is `&mut`, and bytes that aren't UTF-8 for a `&str`, before any of the crate's code runs. A call that takes an object by value empties its handle, so that a second or later use of it throws. An export that takes none of these gets no check. Test each refusal. Decided 2026-12-25 (maintainer): ✅ whichever web backend wins starts sound at its boundary.
- **Values of several packages:** `js_std` gave them one `Vec` and `String`, by [m14's rule](/quest/m14/README.md), and goes with `mir2js`. Find what keeps that rule for modules that each have their own linear memory, such as one module with all crates that an app takes, and measure its size. If only copies do, that goes back to the maintainer.
- **Say what is tested:** Rattle proves the MIR. The translator, its glue, `wasm-opt` and the engine are only tested.

## Required

- [Delete mir2js](/quest/m14/delete-mir2js.md) - leaves one web backend, frees the name `snek js`, and moves the test harness that this extends

## Hosts

- linux - from committed or fetched MIR, with headless Chromium
