# snek js: proven cores for the web

## Goal

`snek js` compiles Rattle's MIR into compact, tree-shakeable web packages of WebAssembly GC, by `mir2wasmgc`, replacing `rust2-ts` (about 50,000 lines on nightly `rustc`) and `rust2`'s WebAssembly so nothing here needs [rust2](https://github.com/kixel-ai/rust2).

Non-goals: readable output, translating Rust, and the browser's own APIs, which stay in handwritten TypeScript.

## Plan

- **Why MIR makes it small:** its control flow is already `block`, `loop`, `cond` and `exit`, which TypeScript and WasmGC have too. There are no lifetimes, no unwinding and no async, and Rattle proved that arithmetic doesn't overflow and that no index is out of bounds. What is hard is memory: MIR has untyped pointers, and managed web runtimes have none.
- **What is proven and what is tested:** Rattle proves the MIR. `mir2wasmgc`, its glue, and the engine are only tested.
- **One standard library and unified API:** what Rattle's `Vec`, `String`, and maps become is shared by every generated package, so a value of one goes to another as it is. [`snek js`](/README.md#straight-to-webassembly-gc) links the app’s crates in one WasmGC module. A caller gets these types and not JavaScript's own, by [the rule for `snek ffi`](/quest/m13/README.md) too. Decided 2026-12-24: ✅ translate Rattle's own and share them (rejected: JavaScript's arrays and strings in their place, and a copy in each package).
- **moq:** `moq` is replacing its `0.23` `rust2-wasm` plan with `snek js` plus thin handwritten TypeScript browser I/O adapters ([moq-dev/moq#13782](https://github.com/moq-dev/moq/issues/13782)), starting with `moq_auth` ([moq-dev/moq#13783](https://github.com/moq-dev/moq/issues/13783)).
- **WasmGC, and no TypeScript:** MoQ's large cores were 602–782 kB gzipped and slow in [TypeScript](/README.md#straight-to-typescript), and [`mir2wasmgc`](/README.md#straight-to-webassembly-gc) has half of the bytes and a tenth of the time. [On real web APIs](/README.md#through-streams-and-webcodecs) it was as fast to within 3% to receive frames in Chromium, and faster on the other loops. Decided 2026-12-26 (maintainer, /quest-run): ✅ `mir2wasmgc` is the web backend, and the TypeScript one is deleted (rejected: keeping both). The web report is complete in [`README.md`](/README.md#straight-to-webassembly-gc), followed by [zero-copy diagnostics & WebCodecs `RegionPool`](/quest/m14/wasmgc-zero-copy-diagnostics.md), [subtype-struct enums & `U53`/native `bigint`](/quest/m14/wasmgc-subtype-enums.md) (closing [#173](https://github.com/kixel-ai/rattle2/issues/173)), and [Wave 1 shadow-port retirements](/quest/m14/retire-wave1/README.md).

Decided 2026-12-23, and replaced by the pick above: ✅ go from MIR straight to TypeScript for the web (rejected: WebAssembly by `mir2rs` and `rust2-ffi`, and porting `rust2-ts`'s compiler).
