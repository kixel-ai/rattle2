# snek js: proven cores as plain TypeScript

## Goal

`snek js` turns Rattle's MIR into compact, tree-shakeable TypeScript with no WebAssembly for protocol, control, auth, routing, and cache cores, plus an optional `mir2llvm --target wasm32` `/wasm` sidecar seam for tight DSP and codec kernels (`comb`, `flate`, `h264_transform`, `opus_range`). It replaces `rust2-ts` (about 50,000 lines on nightly `rustc`) and `rust2`'s WebAssembly for the web, so nothing here needs [rust2](https://github.com/kixel-ai/rust2).

Non-goals: readable output, translating Rust, and the browser's own APIs, which stay in handwritten TypeScript.

## Plan

- **Why MIR makes it small:** its control flow is already `block`, `loop`, `cond` and `exit`, which TypeScript has too. There are no lifetimes, no unwinding and no async, and Rattle proved that arithmetic doesn't overflow and that no index is out of bounds. What is hard is memory: MIR has untyped pointers, and JavaScript has none.
- **What is proven and what is tested:** Rattle proves the MIR. [`mir2js`](/README.md#straight-to-typescript), its runtime, the JS `RawMap` B-tree, optional `mir2llvm` `wasm32` sidecars, and the engine are only tested.
- **One standard library and unified API:** `js_std` holds the shared runtime, layout-erased `Vec<T>`, `RattleString`, and single-copy `RawMap` B-tree so values pass across packages without copies and share one `[Symbol.dispose]`-compatible `.d.ts` with [Node and React Native](/quest/m13/ffi-node-and-react-native.md). Callers make costly conversions explicit, by [the rule for `snek ffi`](/quest/m13/README.md).
- **Optimizing to `moq/js` parity:** active-variant 1-slot enums, GC-aware pure-free `Drop` elimination, MIR inlining/const-pruning/SROA, scalarized stdlib byte scans, fast wide-integer lowering, shipping-vs-harness export splits, and per-message `moq_wire` exports target order-of-magnitude size and speed gains on MoQ's seven cores.
- **moq:** `moq` is replacing its `0.23` `rust2-wasm` plan with `snek js` plus thin handwritten TypeScript browser I/O adapters ([moq-dev/moq#13782](https://github.com/moq-dev/moq/issues/13782)), starting with `moq_auth` ([moq-dev/moq#13783](https://github.com/moq-dev/moq/issues/13783)).
