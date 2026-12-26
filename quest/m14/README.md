# snek js: proven cores for the web

## Goal

`snek js` compiles Rattle's MIR into compact, tree-shakeable web packages (evaluating plain TypeScript via `mir2js` beside hybrid split-memory WebAssembly GC via `mir2wasmgc`), replacing `rust2-ts` (about 50,000 lines on nightly `rustc`) and `rust2`'s WebAssembly so nothing here needs [rust2](https://github.com/kixel-ai/rust2).

Non-goals: readable output, translating Rust, and the browser's own APIs, which stay in handwritten TypeScript.

## Plan

- **Why MIR makes it small:** its control flow is already `block`, `loop`, `cond` and `exit`, which TypeScript and WasmGC have too. There are no lifetimes, no unwinding and no async, and Rattle proved that arithmetic doesn't overflow and that no index is out of bounds. What is hard is memory: MIR has untyped pointers, and managed web runtimes have none.
- **What is proven and what is tested:** Rattle proves the MIR. [`mir2js`](/README.md#straight-to-typescript), `mir2wasmgc`, their runtimes, and the JS/Wasm engine are only tested.
- **One standard library and unified API:** what Rattle's `Vec`, `String`, and maps become lives in [one package](/README.md#rattles-values-in-javascript), `js_std`, which every generated package imports, so a value of one goes to another as it is. A caller gets these types and not JavaScript's own, by [the rule for `snek ffi`](/quest/m13/README.md) too. Decided 2026-12-24: ✅ translate Rattle's own and share them (rejected: JavaScript's arrays and strings in their place, and a copy in each package).
- **moq:** `moq` is replacing its `0.23` `rust2-wasm` plan with `snek js` plus thin handwritten TypeScript browser I/O adapters ([moq-dev/moq#13782](https://github.com/moq-dev/moq/issues/13782)), starting with `moq_auth` ([moq-dev/moq#13783](https://github.com/moq-dev/moq/issues/13783)).
- **WasmGC spike & web-backend pick:** after PR #272 measured 602–782 kB gz and 3–25× slowdowns on large MoQ cores in TypeScript, `m14` first spiked [`mir2wasmgc`](/README.md#straight-to-webassembly-gc) (hybrid split-memory WasmGC sharing `mir2js`'s typed-MIR frontend, at half of the bytes and a tenth of the time), and `mir2js` got its UTF-8 leak fixed and took `moq_json` and `moq_msf`. [A benchmark on real web APIs](/README.md#through-streams-and-webcodecs) then found it as fast as `mir2js` to within 3% to receive frames in Chromium, and faster on the other loops. Remaining parity and graduation packaging wait on the single `Maintainer:` web-backend pick in [`mir2js-collections-and-moq.md`](/quest/m14/mir2js-collections-and-moq.md); any backend-specific optimizations (including [#173](https://github.com/kixel-ai/rattle2/issues/173)) are scoped only after the pick settles the backend.

Decided 2026-12-23: ✅ go from MIR straight to TypeScript for the web (rejected: WebAssembly by `mir2rs` and `rust2-ffi`, and porting `rust2-ts`'s compiler).
