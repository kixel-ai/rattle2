# [M] Spike mir2js: Rattle's MIR as TypeScript

## Goal

`snek js CRATE --out FOLDER` translates `spike`, `varint`, `comb`, and what `boundary` and `kuic_base` have without maps, `dyn`, vectors, locks or stand-ins, to strict TypeScript. It gives what Rattle's interpreter gives, and we know how fast and how large that is beside WebAssembly and handwritten JavaScript.

## Plan

**What waits for [the next quest](/quest/m14/mir2js-collections-and-moq.md):** `kuic_base`'s range sets, which use a `BTreeMap`, and `boundary`'s `zoo`, `count_if` and `vectors`. `boundary`'s `Mutex` and stand-ins aren't planned at all. Refuse each by name until then, and test that.

**The translator, `mir2js`**

- A library crate on [`rattle-ir`](/rattle-ir), whose types have nothing generic left. Its control flow maps one to one to labelled blocks and loops.
- **Pointers get a type back.** MIR has `Storage`, `AddressOf`, `Load` and `Store` on places with fields and elements. Find for each pointer what it leads to:
  - a local whose address never leaves becomes plain variables
  - a pointer into a slice becomes the array and an offset
  - any other becomes an `rs.Place`, as in rust2's `runtime/rs.ts`
- Refuse by name a pointer that leads to two types, and `Transmute`, `Addr`, `WithAddr` and `ExposeProvenance` unless a rule covers that use.
- **Numbers:** `usize` keeps its 64 bits, as in [`mir2wasm`](/README.md#straight-to-webassembly), so the MIR means what Rattle proved, and `spike` isn't refused. A 64-bit number is a JavaScript number up to 2^53 and two 32-bit limbs above. So `strict` arithmetic needs no check of its own. A debug build asserts it all the same.
- **Shared `.d.ts` API:** whichever of this and [Node and React Native](/quest/m13/ffi-node-and-react-native.md) lands first emits the shared TypeScript `.d.ts` definitions once from the `Api` of [the core](/quest/m13/rattle-ir-and-ffi-core.md), and the other reuses it so browser/Worker and native Node/RN packages expose one API. If the core hasn't landed yet, that is Node and React Native, which waits for it, and this spike leaves them out.
- **The library:** replace calls to Rattle's `Vec`, `String` and `Slots` by JavaScript's `Uint8Array`, `Array` and `string`, where their functions are called and not inside them. Refuse a function that looks inside such a value and has no replacement. Each one has a test of its own against the interpreter, since Rattle's proof of it no longer counts.

**The runtime**

- Port `int.ts`, `bytes.ts`, `utf8.ts`, `float.ts` and `str.ts` from rust2's `nightly/ts/runtime/rs`. Each operation is a function of its own, so a bundler drops the unused ones.
- Leave out `tokio.ts`, `task.ts`, what served `wasm-bindgen`, and the formatting of panics. A Rattle panic becomes one `throw` with its place. The module can't be used after it, as Rattle doesn't unwind.

**Checks**

- Compare each translated function with the interpreter's answers in Node and Bun, and those of `boundary` and `kuic_base` on random inputs with `mir2rs`.
- `tsc --strict` accepts the output, with no `any` and no cast that isn't in the runtime.
- Plant bugs in `mir2js` as [`planted.py`](/mir2rs/tests/planted.py) does for `mir2rs`, such as `<=` for `<`, a lost carry between limbs, a slice that forgets its offset, a wrong enum tag, an `exit` one level short, and a struct shared where MIR copies it. Every one is seen by a test.
- **Measure**, each in a table of its own: `mir2js` in V8 and in Bun, the WebAssembly of `snek rs` in V8, and handwritten JavaScript from a pinned `moq/js` where it has the same function. `mir2rs` refuses `spike` for wasm32, so it has no row there. Give the gzipped size of each too.
- Record in the README what is proven and what is tested, which constructs are refused, and whether to go on. Losing to handwritten JavaScript is a result, and not a reason to weaken a check.

**Decisions**

- Decided 2026-12-23: ✅ keep rust2's numbers, plain up to 2^53 and limbs above (rejected: `bigint`).

## Related

- [The core](/quest/m13/rattle-ir-and-ffi-core.md) - fills the `Api` that the shared `.d.ts` comes from
- [Node and React Native](/quest/m13/ffi-node-and-react-native.md) - shares the TypeScript API

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
