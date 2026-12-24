# snek js: proven cores as plain TypeScript

## Goal

`snek js` turns Rattle's MIR into TypeScript that a bundler can shake, with no WebAssembly. It replaces `rust2-ts`, about 50,000 lines on nightly `rustc`, and rust2's WebAssembly for the web. Then nothing here needs [rust2](https://github.com/kixel-ai/rust2).

Non-goals: readable output, translating Rust, and the browser's own APIs, which stay in handwritten TypeScript.

## Plan

- **Why MIR makes it small:** its control flow is already `block`, `loop`, `cond` and `exit`, which TypeScript has too. There are no lifetimes, no unwinding and no async, and Rattle proved that arithmetic doesn't overflow and that no index is out of bounds. What is hard is memory: MIR has untyped pointers, and JavaScript has none.
- **What is proven and what is tested:** Rattle proves the MIR. [`mir2js`](/README.md#straight-to-typescript), its runtime, any JavaScript that stands in for a map, and the engine are only tested. It translates Rattle's proven `Vec` and `String`, as `mir2rs` does.
- **One standard library:** what Rattle's `Vec` and `String` become is [one package](/README.md#rattles-values-in-javascript), `js_std`, which every generated package imports, so a value of one goes to another as it is. The functions for a `Vec` of a struct are in each package that exports one, since the struct's own crate may have no package. The maps follow. A caller gets these types and not JavaScript's own, by [the rule for `snek ffi`](/quest/m13/README.md) too. Decided 2026-12-24: ✅ translate Rattle's own and share them (rejected: JavaScript's arrays and strings in their place, and a copy in each package).
- **moq:** its 0.23 [plans to ship WebAssembly by rust2](https://github.com/moq-dev/moq/blob/main/quest/0.23/rust2-wasm/README.md) in place of its handwritten JavaScript. Nothing here changes `moq` until the maintainer approves a crate's move.

Decided 2026-12-23: ✅ go from MIR straight to TypeScript for the web (rejected: WebAssembly by `mir2rs` and `rust2-ffi`, and porting `rust2-ts`'s compiler).
