# [L] Compile MoQ's proven cores to TypeScript

## Goal

`moq_wire`, `moq_auth`, `moq_route`, `moq_mux_core`, `slab`, `moq_track` and `qmux` become tree-shakeable TypeScript with no WebAssembly. They answer as Rattle's interpreter does, and as `moq/js/{net,auth,qmux,hang}` do where those have the same function.

Not in scope: publishing, and replacing a package of `moq`.

## Plan

**Before the collections**

- **`usize` first.** [The spike](/README.md#straight-to-typescript) lost most of its time to sums of indexes, each a call that looks whether both numbers are plain. Find which ones always are, such as lengths and indexes, and use JavaScript's own operators for those. `just js-bench` measures it.
- **An API for callers:** the exports are flat. Wrap them in what the `.d.ts` of [Node and React Native](/quest/m13/ffi-node-and-react-native.md) says, once that is there, and count the wrappers in the sizes.

**The standard library**

- A crate `rattle/js_std` exports Rattle's `Vec` for bytes, for each type of number and for objects, `String`, and later the maps. `snek js` makes the shared package of it, as of any crate.
- A crate whose program has one of these instances imports it. A `Vec` of a crate's own type belongs to that crate's package, which exports it, and other packages import it from there. `snek js` refuses to export an instance that neither has, as another package couldn't take it.
- Each type has explicit calls to and from JavaScript's own: a `Uint8Array` as a view and as a copy, and a `string`, which fails for text that UTF-8 can't hold. No export converts by itself.
- Test a `Vec` and a `String` that go from one package to another in one bundle. Measure what the split adds to a page that uses one crate.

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

## Closes

- [moq_wire: one read and write for all messages can't be tree-shaken](https://github.com/kixel-ai/rattle2/issues/173)

## Related

- [Node and React Native](/quest/m13/ffi-node-and-react-native.md) - writes the shared `.d.ts`

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
