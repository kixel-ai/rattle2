# [L] Compile MoQ's proven cores to TypeScript

## Goal

`moq_wire`, `moq_auth`, `moq_route`, `moq_mux_core`, `slab`, `moq_track` and `qmux` become tree-shakeable TypeScript with no WebAssembly. They answer as Rattle's interpreter does, and as `moq/js/{net,auth,qmux,hang}` do where those have the same function.

Not in scope: publishing, and replacing a package of `moq`.

## Plan

**What the core spike leaves out**

- **`BTreeMap`:** replace calls to Rattle's by the B-tree in rust2's `nightly/ts/runtime/rs/collections.ts`, with nodes of up to 11 keys.
- **`HashMap`:** lookups go to JavaScript's `Map`, under a key that is a number or a string. A `Map` iterates in the order of insertion and Rattle's doesn't, so for a program that iterates over one, translate Rattle's own `HashMap` instead.
- **`dyn`:** the whole program is known, so a table becomes a switch over the types that reach it. Refuse one that isn't closed.
- **`Simd`:** a loop over the lanes, on a typed array where that is faster.
- **`Arc` and atomics** become plain ones, since a module has one thread. Refuse a futex, as nothing could wake it.

**Checks**

- Compare every export with the interpreter's recorded answers, in Node, Bun and headless Chromium.
- Compare with `moq/js` at a pinned commit on the recorded inputs and on random ones. [An earlier quest](/quest/m9/mir2rs-ffi-browser-parity.md) builds that comparison and its Chromium run for auth and media, on rust2's WebAssembly. Reuse both and extend them, and don't write them again.
- `qmux` lands after [the exports](/quest/m13/exports-and-total.md) of the others. If its own quest recorded no API and no calls, do that first with `rattle/on.sh fedora`.
- Run whole scripts through `moq_track` and `moq_route`, and check after each step, so a value that is shared where MIR copies it shows.
- Plant bugs in the collections and in `dyn`: a node that is split one key late, an iteration out of order, a wrong case, and a key that two values share. Every one is seen.

**Measure**

- For each crate: the gzipped size when a bundler takes all of it and when it takes one function, beside `moq/js`.
- Speed in V8 on Node and in Chromium, with the WebAssembly of `snek rs` in a table of its own.
- Say for each crate whether it could replace `moq`'s JavaScript, and if not, what stands in the way.
- The README says what is proven, which is Rattle's MIR alone, and what is tested: `mir2js`, its runtime and V8.

## Required

- [The mir2js spike](/quest/m14/mir2js-core-spike.md) - has the translator and the runtime
- [qmux](/quest/m5/kuic-mux-qmux.md) - ports the core that this compiles

## Related

- [Auth and media cores in every language](/quest/m9/mir2rs-ffi-browser-parity.md) - builds the comparison with `moq/js` that this extends

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
