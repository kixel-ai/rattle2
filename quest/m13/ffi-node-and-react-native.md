# [M] Node and React Native by snek ffi

## Goal

`snek ffi --lang node,react-native` writes a Node-API addon, which Node, Bun and Deno load, and a C++ JSI TurboModule for React Native. Both have the TypeScript API that [`snek js`](/quest/m14/README.md) gives, so a program can switch between native code and plain TypeScript by its import.

## Plan

- **Node:** port `ffi/node`, which has no C ABI in between, as an addon in Rattle that imports Node-API.
- **React Native:** rust2 [dropped it](https://github.com/kixel-ai/rust2/pull/1597). Take `ffi/src/jsi.rs`, `ffi/runtime/rt.jsi.hpp`, `ffi/runtime/rt.rn.ts` and the host in `ffi/tests/rn_host.cpp` from [`54aca9e5`](https://github.com/kixel-ai/rust2/tree/54aca9e513c75d4eb2a312d1981ba06377789cd5/ffi), and bring them up to the core's `Api`.
- **One API:** write the `.d.ts` once from the `Api`, for both of these and for `mir2js`. A `u64` is a number up to 2^53 and an object above, as in rust2's `int.ts`, and never a `bigint`. The [`mir2js` spike](/README.md#straight-to-typescript) left it out, as its exports are flat, so write it here in a module of `snek-ffi`, for [MoQ's cores in TypeScript](/quest/m14/mir2js-collections-and-moq.md) to use.
- **No silent conversion:** by [the rule in m13](/quest/m13/README.md), a `String` or a `Vec` is a type of the shared runtime, with explicit calls to a `string` or a `Uint8Array`. Its names are those of `snek js`'s standard library.
- Where the two can't be the same, the types say so. Native code has handles to close, and plain TypeScript has none.

**Checks**

- Compare each exported function of `moq_wire` and `slab` with the interpreter's answers, in Node, Bun and Deno, and in Hermes through the JSI host.
- Build a React Native app for Android and one for iOS, and run the same cases in each once.
- Check with `tsc --strict` that one program compiles against both.
- Test wrong-thread handle access, values above 2^53 (exact object representation with no rounding), and double-close / use-after-close directly in the Node/Hermes test suites.
- Measure calls and copies against rust2's Node binding, and the size of each addon.

**Decisions**

- Decided 2026-12-23: ✅ bring React Native back, which rust2 dropped on 2026-12-11 (rejected: only Node).

## Required

- [Python's extension in Rattle](/quest/m13/ffi-glue-direct.md) - is the pattern for a module that a runtime loads

## Related

- [MoQ's cores in TypeScript](/quest/m14/mir2js-collections-and-moq.md) - shares the TypeScript API

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, also for the iOS app
