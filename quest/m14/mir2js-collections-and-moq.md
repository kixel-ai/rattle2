# [L] Compile MoQ's proven cores to TypeScript

## Goal

`moq_wire`, `moq_auth`, `moq_route`, `moq_mux_core`, `slab`, `moq_track` and `qmux` become tree-shakeable TypeScript with no WebAssembly. They answer as Rattle's interpreter does, and as `moq/js/{net,auth,qmux,hang}` do where those have the same function.

Not in scope: publishing, and replacing a package of `moq`.

## Plan

[The README](/README.md#moqs-cores-and-their-maps) says what is there: `snek js` takes every export of all seven crates, with Rattle's own `Vec`, `String`, `Arc` and `BTreeMap`. What is left is an API for callers, the comparison with `moq/js`, and the size and speed of each crate.

**An API for callers**

- The exports are flat but for a `Vec` and a `String`. Wrap them in what the `.d.ts` of [Node and React Native](/quest/m13/ffi-node-and-react-native.md) says, once that is there, and count the wrappers in the sizes. An `Option` is `T | undefined` there. The variant's number and the block, index and count of a slice are only for the flat exports.
- Of the seven, only `moq_auth`'s `Grant` has a map that a caller sees, a `BTreeMap<String, String>` in two of its fields. The wrapper needs a way to make one and to read it. Do as for a `Vec`, which the maintainer decided for maps and `Arc` too: each package has the functions for the keys and values that its exports need, translated from Rattle's own. [`element.rs`](/mir2js/src/element.rs) finds those of a `Vec`, and a map needs a class of its own in `values.ts` and `shell.rs`.
- Only functions of `alloc`, `std`, `heap` and `js_std` are shared, with the same generic arguments and the same memory. Those of `core` stay in each package, as they are small and get faster with what is known of one caller.

**What a crate would have to use first**

None of the seven uses these, so they stay refused by name. Counted on their MIR, those use `BTreeMap` and `BTreeSet`, `VecDeque`, `Arc`, and vectors of 16 and 32 bytes.

- **`HashMap`:** its table fills 64-bit words that it reads as bytes, which a block of slots can't hold. Rattle's functions for that table would need ones of ours, as a `BTreeMap`'s node has in [`instead.mir`](/mir2js/src/instead.mir). JavaScript's `Map` iterates in another order than Rattle's.
- **`dyn`:** the whole program is known, so a table becomes a switch over the types that reach it. Refuse one that isn't closed, and test dispatch across every concrete variant.

**Size and speed of the code**

- **One copy for all layouts of a key and a value.** `moq_route` has 74, which are 415 of its 783 gzipped kB. Functions that differ only in how many slots a value has could take that number as an argument, for any generic code.
- **Inline small functions.** Many give several values in an array, which V8 and Bun only leave out when they inline the call. Rattle marks them, so `mir2js` could do it, but only where the output doesn't grow. `mir2js/bench/maps.py` shows what it wins for a map, which is 3 to 18 times slower than rust2's.
- Rattle searches bytes with vectors, which is 10 to 20 times slower here than a loop. A function of ours in `instead.mir` for each such search would do, if one shows in a profile.

**Checks**

- Compare with `moq/js` at a pinned commit on the recorded inputs and on random ones. [`compare.ts`](/parity/js/compare.ts) does that for auth and media, and [`browser.mjs`](/ffi/browser.mjs) runs a suite in Chromium, on rust2's WebAssembly. Reuse both and extend them, and don't write them again.
- [`qmux`](/README.md#qmux) has whole scripts recorded but no single calls, so do that first with `rattle/on.sh fedora`.
- Nothing calls the functions that a package has for a `Vec` of a struct, such as `Vec_Range_push`, but for `boundary`'s. Have [`replay.mjs`](/mir2js/tests/replay.mjs) take each recorded `Vec` apart with them and put it together again.
- Run whole scripts through `moq_track` and `moq_route`, and check after each step, so a value that is shared where MIR copies it shows.
- The replays cost the gate most of what `mir2js`'s tests do. Faster code makes them cheaper, so measure them again after that.

**Measure**

- For each crate: the gzipped size when a bundler takes all of it and when it takes one function, beside `moq/js`.
- `moq_wire` has one `read` for all 29 messages of moq-lite, and a bundler can't drop an arm of a `match`. Measure `read` alone against the messages that a player needs. Only if that matters, export a function for each kind from Rattle too.
- Speed in V8 on Node and in Chromium, with the WebAssembly of `snek rs` in a table of its own.
- Say for each crate whether it could replace `moq`'s JavaScript, and if not, what stands in the way.
- The README says what is proven, which is Rattle's MIR alone, and what is tested: `mir2js`, its runtime and V8.

**Decisions**

- Decided 2026-12-25: ✅ pause remaining `mir2js` wrapper work and JS-only optimizations (such as splitting `moq_wire::read` for `#173`) behind [the `mir2wasmgc` spike](/quest/m14/mir2wasmgc-spike.md) and a maintainer web-backend pick — intentionally holding [`retire-moq-auth.md`](/quest/m14/retire-moq-auth.md) and [`delete-rust2.md`](/quest/m14/delete-rust2.md) briefly so `moq_auth` does not graduate on `mir2js` right before a potential web-backend switch (rejected: graduating `moq_auth` JS on `mir2js` first; running the spike without pausing `mir2js`; halting PR #272).

## Waiting

- Maintainer: after [the WasmGC spike](/quest/m14/mir2wasmgc-spike.md) reports gzipped size, V8/JSC speed, and `Uint8Array` copy cost for `varint`, `comb`, `moq_auth` and `moq_wire` beside `mir2js`, pick the web backend before finishing `moq` JS wrappers or splitting `moq_wire::read` for [#173](https://github.com/kixel-ai/rattle2/issues/173)
  - Switch web packaging to `mir2wasmgc` (Recommended) - if the spike materially cuts `moq_wire`/`moq_auth` bundle size and matches or beats `mir2js` across Node, Bun and Chromium without prohibitive `Uint8Array` copy overhead
  - Keep `mir2js` for the web - if WasmGC regresses on JSC/Safari speed or `Uint8Array` copy overhead, then finish wrappers, `moq/js` parity, and `#173` on TypeScript (aided by [verified MIR optimization](/quest/m14/miropt/README.md))

## Required

- [Spike mir2wasmgc](/quest/m14/mir2wasmgc-spike.md) - supplies the measured WasmGC size, speed, and copy-cost comparison for the web-backend pick

## Closes

- [moq_wire: one read and write for all messages can't be tree-shaken](https://github.com/kixel-ai/rattle2/issues/173)

## Related

- [Node and React Native](/quest/m13/ffi-node-and-react-native.md) - writes the shared `.d.ts`
- [Verified MIR optimizer](/quest/m14/miropt/README.md) - shared verified inlining/DCE/SROA replacing JS-only MIR optimizations

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
