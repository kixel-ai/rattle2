# snek js: proven cores as plain TypeScript

## Goal

`snek js` turns Rattle's MIR into TypeScript that a bundler can shake, with no WebAssembly. It replaces `rust2-ts`, about 50,000 lines on nightly `rustc`, and rust2's WebAssembly for the web. Then nothing here needs [rust2](https://github.com/kixel-ai/rust2).

Non-goals: readable output, translating Rust, and the browser's own APIs, which stay in handwritten TypeScript.

## Plan

- **Why MIR makes it small:** its control flow is already `block`, `loop`, `cond` and `exit`, which TypeScript has too. There are no lifetimes, no unwinding and no async, and Rattle proved that arithmetic doesn't overflow and that no index is out of bounds. What is hard is memory: MIR has untyped pointers, and JavaScript has none.
- **What is proven and what is tested:** Rattle proves the MIR. [`mir2js`](/README.md#straight-to-typescript), its runtime, any JavaScript that stands in for a map, and the engine are only tested. It translates Rattle's proven `Vec` and `String`, as `mir2rs` does.
- **One standard library:** what Rattle's `Vec` and `String` become is [one package](/README.md#rattles-values-in-javascript), `js_std`, which every generated package imports, so a value of one goes to another as it is. The maps follow. A caller gets these types and not JavaScript's own, by [the rule for `snek ffi`](/quest/m13/README.md) too. Decided 2026-12-24: ✅ translate Rattle's own and share them (rejected: JavaScript's arrays and strings in their place, and a copy in each package).
- **moq:** `moq` is replacing its `0.23` `rust2-wasm` plan with `snek js` plus thin handwritten TypeScript browser I/O adapters ([moq-dev/moq#13782](https://github.com/moq-dev/moq/issues/13782)), starting with `moq_auth` ([moq-dev/moq#13783](https://github.com/moq-dev/moq/issues/13783)).
- **WasmGC and shared MIR optimization:** after PR #272 measured 602–782 kB gz and 3–25× slowdowns on large MoQ cores in TypeScript, `m14` also spikes [`mir2wasmgc`](/quest/m14/mir2wasmgc-spike.md) (hybrid split-memory WasmGC sharing `mir2js`'s typed-MIR frontend) and builds a self-hosting verified MIR→MIR optimizer ([`rattle/miropt`](/quest/m14/miropt/README.md)) shared across `mir2wasmgc`, `mir2wasm`, `mir2js`, and `mir2llvm`.

Decided 2026-12-23: ✅ go from MIR straight to TypeScript for the web (rejected: WebAssembly by `mir2rs` and `rust2-ffi`, and porting `rust2-ts`'s compiler).
