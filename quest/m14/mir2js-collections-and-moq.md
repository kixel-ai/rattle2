# [L] Compile MoQ's proven cores to TypeScript

## Goal

`moq_wire`, `moq_auth`, `moq_route`, `moq_mux_core`, `slab`, `moq_track` and `qmux` become tree-shakeable TypeScript with no WebAssembly. They answer as Rattle's interpreter does, and as `moq/js/{net,auth,qmux,hang}` do where those have the same function.

Not in scope: publishing, and replacing a package of `moq`.

## Plan

[The README](/README.md#moqs-cores-and-their-maps) says what is there: `snek js` takes all seven crates, but for two exports, with Rattle's own `Vec`, `String`, `Arc` and `BTreeMap`. What is left is an API for callers, the comparison with `moq/js`, and the size and speed of each crate.

**An API for callers**

- The exports are flat but for a `Vec` and a `String`. Wrap them in what the `.d.ts` of [Node and React Native](/quest/m13/ffi-node-and-react-native.md) says, once that is there, and count the wrappers in the sizes. An `Option` is `T | undefined` there. The variant's number and the block, index and count of a slice are only for the flat exports.
- A `Vec` of a tuple or of another `Vec` is refused, as no package has the functions for it. No export of the seven crates has one. Add those of plain elements to `[js.vec]` in [`js_std`'s `snek.toml`](/rattle/js_std/snek.toml).
- Of the seven, only `moq_auth`'s `Grant` has a map that a caller sees, a `BTreeMap<String, String>` in two of its fields. The wrapper needs a way to make one and to read it. `js_std` can have those functions, as it does for a `Vec<String>`, and a class for it in `values.ts` and `shell.rs`.
- Only functions of `alloc`, `std`, `heap` and `js_std` are shared, with the same generic arguments and the same memory. Those of `core` stay in each package, as they are small and get faster with what is known of one caller.

**The standard library**

Two points wait for the maintainer. The first holds up `moq_track`'s `Engine::demand` and `moq_route`'s `Node::reports`, and with them the comparison of 110 recorded calls that come after one of them:

- May a package have the functions for a `Vec` of another crate's struct? `snek js` refuses such an export by name, as only the struct's own crate can have them. Recommended: yes. `moq_track` gives a `Vec<track_demand::Range>` and `moq_route` a `Vec<kixel_node::Report>`, and neither of those two crates has a package. It means dropping one condition in `Elements::check` of [`shell.rs`](/mir2js/src/shell.rs), and a page with two such packages gets some 800 gzipped bytes twice.
- Does `js_std::Object` stay, a value of JavaScript's own that Rattle can only move and copy? Recommended: drop it, as no crate in Rattle can take or give one, so only JavaScript would use a `Vec` of them, and it has arrays.

**What a crate would have to use first**

None of the seven uses these, so they stay refused by name. Counted on their MIR, those use `BTreeMap` and `BTreeSet`, `VecDeque`, `Arc`, and vectors of 16 and 32 bytes.

- **`HashMap`:** its table fills 64-bit words that it reads as bytes, which a block of slots can't hold. Rattle's functions for that table would need ones of ours, as a `BTreeMap`'s node has in [`instead.mir`](/mir2js/src/instead.mir). JavaScript's `Map` iterates in another order than Rattle's.
- **`dyn`:** the whole program is known, so a table becomes a switch over the types that reach it. Refuse one that isn't closed. Plant a wrong case.

**Size and speed of the code**

- **One copy for all layouts of a key and a value.** `moq_route` has 74, which are 415 of its 782 gzipped kB. Functions that differ only in how many slots a value has could take that number as an argument, for any generic code.
- **Inline small functions.** Many give several values in an array, which V8 and Bun only leave out when they inline the call. Rattle marks them, so `mir2js` could do it, but only where the output doesn't grow. `mir2js/bench/maps.py` shows what it wins for a map, which is 3 to 18 times slower than rust2's.
- Rattle searches bytes with vectors, which is 10 to 20 times slower here than a loop. A function of ours in `instead.mir` for each such search would do, if one shows in a profile.

**Checks**

- Compare with `moq/js` at a pinned commit on the recorded inputs and on random ones. [`compare.ts`](/parity/js/compare.ts) does that for auth and media, and [`browser.mjs`](/ffi/browser.mjs) runs a suite in Chromium, on rust2's WebAssembly. Reuse both and extend them, and don't write them again.
- [`qmux`](/README.md#qmux) has whole scripts recorded but no single calls, so do that first with `rattle/on.sh fedora`.
- Run whole scripts through `moq_track` and `moq_route`, and check after each step, so a value that is shared where MIR copies it shows.
- The replays cost the gate most of what `mir2js`'s tests do. Faster code makes them cheaper, so measure them again after that.

**Measure**

- For each crate: the gzipped size when a bundler takes all of it and when it takes one function, beside `moq/js`.
- `moq_wire` has one `read` for all 29 messages of moq-lite, and a bundler can't drop an arm of a `match`. Measure `read` alone against the messages that a player needs. Only if that matters, export a function for each kind from Rattle too.
- Speed in V8 on Node and in Chromium, with the WebAssembly of `snek rs` in a table of its own.
- Say for each crate whether it could replace `moq`'s JavaScript, and if not, what stands in the way.
- The README says what is proven, which is Rattle's MIR alone, and what is tested: `mir2js`, its runtime and V8.

## Closes

- [moq_wire: one read and write for all messages can't be tree-shaken](https://github.com/kixel-ai/rattle2/issues/173)

## Related

- [Node and React Native](/quest/m13/ffi-node-and-react-native.md) - writes the shared `.d.ts`

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
