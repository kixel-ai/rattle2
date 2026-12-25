# [L] Compile MoQ's proven cores to TypeScript

## Goal

`moq_wire`, `moq_auth`, `moq_route`, `moq_mux_core`, `slab`, `moq_track` and `qmux` become tree-shakeable TypeScript with no WebAssembly. They answer as Rattle's interpreter does, and as `moq/js/{net,auth,qmux,hang}` do where those have the same function.

Not in scope: publishing, and replacing a package of `moq`.

## Plan

[The README](/README.md#straight-to-typescript) says what is there: `usize`s that are always plain use JavaScript's own operators, and all packages share Rattle's `Vec` and `String` from `js_std`.

**An API for callers**

- The exports are flat but for a `Vec` and a `String`. Wrap them in what the `.d.ts` of [Node and React Native](/quest/m13/ffi-node-and-react-native.md) says, once that is there, and count the wrappers in the sizes. An `Option` is `T | undefined` there. The variant's number and the block, index and count of a slice are only for the flat exports.
- A `Vec` of a tuple or of another `Vec` is refused, as no package has the functions for it. `moq_wire` and the others say which ones a caller needs. Add those of plain elements to `[js.vec]` in [`js_std`'s `snek.toml`](/rattle/js_std/snek.toml).
- A map is a value of `js_std` too. Give it a class in the runtime's `values.ts` and a rule in `mir2js/src/shell.rs`, as a `Vec` has. `js_std` can only have the functions for keys and values that it knows, so a crate with others has its own, as with a `Vec` of its structs.
- Only functions of `alloc`, `std`, `heap` and `js_std` are shared, with the same generic arguments and the same memory. Those of `core` stay in each package, as they are small and get faster with what is known of one caller.

**The standard library**

Two points wait for the maintainer, and neither holds up a crate of today:

- May a package have the functions for a `Vec` of another crate's struct? `snek js` refuses such an export by name, as only the struct's own crate can have them. Recommended: yes. `moq_track` gives a `Vec<track_demand::Range>` and `moq_route` a `Vec<kixel_node::Report>`, and neither of those two crates has a package. It means dropping one condition in `Elements::check` of [`shell.rs`](/mir2js/src/shell.rs), and a page with two such packages gets some 800 gzipped bytes twice.
- Does `js_std::Object` stay, a value of JavaScript's own that Rattle can only move and copy? Recommended: drop it, as no crate in Rattle can take or give one, so only JavaScript would use a `Vec` of them, and it has arrays.

**What the core spike leaves out**

- **`BTreeMap`:** replace calls to Rattle's by the B-tree in rust2's `nightly/ts/runtime/rs/collections.ts`, with nodes of up to 11 keys.
- **`HashMap`:** lookups go to JavaScript's `Map`, under a key that is a number or a string. A `Map` iterates in the order of insertion and Rattle's doesn't, so for a program that iterates over one, translate Rattle's own `HashMap` instead.
- **`dyn`:** the whole program is known, so a table becomes a switch over the types that reach it. Refuse one that isn't closed.
- **`Simd`:** a loop over the lanes, on a typed array where that is faster.
- **`Arc` and atomics** become plain ones, since a module has one thread. Refuse a futex, as nothing could wake it.

**Checks**

- Compare every export with the interpreter's recorded answers, in Node, Bun and headless Chromium.
- Compare with `moq/js` at a pinned commit on the recorded inputs and on random ones. [`compare.ts`](/parity/js/compare.ts) does that for auth and media, and [`browser.mjs`](/ffi/browser.mjs) runs a suite in Chromium, on rust2's WebAssembly. Reuse both and extend them, and don't write them again.
- [`qmux`](/README.md#qmux) has whole scripts recorded but no single calls, so do that first with `rattle/on.sh fedora`.
- Run whole scripts through `moq_track` and `moq_route`, and check after each step, so a value that is shared where MIR copies it shows.
- Plant bugs in the collections and in `dyn`: a node that is split one key late, an iteration out of order, a wrong case, and a key that two values share. Every one is seen.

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
- [Spike mir2wasmgc](/quest/m14/mir2wasmgc-spike.md) - evaluates WasmGC beside `mir2js` on `varint`, `comb`, `moq_auth`, and `moq_wire`
- [Verified MIR optimizer](/quest/m14/miropt/README.md) - shared verified inlining/DCE/SROA replacing JS-only MIR optimizations

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
