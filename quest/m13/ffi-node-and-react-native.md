# [M] Node and React Native by snek ffi

## Goal

`snek ffi --lang node,react-native` writes a Node-API addon, which Node, Bun and Deno load, and a C++ JSI TurboModule for React Native. Both have the TypeScript API that [`snek js`](/quest/m14/README.md) gives, so a program can switch between native code and plain TypeScript by its import.

## Plan

- **Node:** port `ffi/node`, which has no C ABI in between, as an addon in Rattle that imports Node-API.
- **React Native:** rust2 [dropped it](https://github.com/kixel-ai/rust2/pull/1597). Take `ffi/src/jsi.rs`, `ffi/runtime/rt.jsi.hpp`, `ffi/runtime/rt.rn.ts` and the host in `ffi/tests/rn_host.cpp` from [`54aca9e5`](https://github.com/kixel-ai/rust2/tree/54aca9e513c75d4eb2a312d1981ba06377789cd5/ffi), and bring them up to the core's `Api`.
- **One API:** share one `.d.ts` generator from the `Api` in `snek-ffi` across Node, React Native, and [`mir2js`](/quest/m14/mir2js/unified-api-and-js-std.md): whichever of this quest or [`unified-api-and-js-std.md`](/quest/m14/mir2js/unified-api-and-js-std.md) lands first builds the shared module in `snek-ffi` and the other consumes it directly. Values proven `<= 2^53 - 1` (via `rattle-ir` range facts or `Repr::valid`, such as bounded lengths and offsets) are branded `U53` (`number`); general `usize`/`isize` (64-bit in Rattle) and `u64`/`i64`/`u128`/`i128` are branded `number | Limbs` (as in rust2's `int.ts`), never `bigint`.
- **No silent conversion:** by [the rule in m13](/quest/m13/README.md), a `String` or a `Vec` is a type of the shared runtime (`js_std`), with zero-copy `Uint8Array` input for `&[u8]` and explicit `.view()` / `.intoUint8Array()` / `.copy()` / `fromString()` conversions.
- **Unified disposal:** owned handles implement `[Symbol.dispose]()` across all three targets (closing native handles in Node/React Native, and a zero-cost no-op in release / use-after-dispose guard in debug on `snek js`) so `using` code switches between native and plain TypeScript by changing only its import.

**Checks**

- Compare each exported function of `moq_wire` and `slab` with the interpreter's answers, in Node, Bun and Deno, and in Hermes through the JSI host.
- Build a React Native app for Android and one for iOS, and run the same cases in each once.
- Check with `tsc --strict` that one program compiles against both.
- Test wrong-thread handle access, values above 2^53 (exact object representation with no rounding), and double-close / use-after-close directly in the Node/Hermes test suites.
- Measure calls and copies against rust2's Node binding, and the size of each addon.

**Decisions**

- Decided 2026-12-23: ✅ bring React Native back, which rust2 dropped on 2026-12-11 (rejected: only Node).
- Decided 2026-12-25: ✅ align the shared `.d.ts` with zero-cost `[Symbol.dispose]()` on `snek js` owned handles, branded `U53` (proven `<= 2^53 - 1`) vs `U64`/`I64`/`U128`/`I128`, and layout-erased `Vec<T>` in `js_std` so `using` code is 100% portable across Web, Node, and React Native (rejected: keeping `[Symbol.dispose]` native-only).

## Required

- [Python's extension in Rattle](/quest/m13/ffi-glue-direct.md) - is the pattern for a module that a runtime loads

## Related

- [MoQ's cores in TypeScript](/quest/m14/mir2js-collections-and-moq.md) - shares the TypeScript API
- [Unified Api TypeScript surface, Symbol.dispose, and layout-erased Vec](/quest/m14/mir2js/unified-api-and-js-std.md) - shares the `snek-ffi` `.d.ts` generator module (whichever lands first builds it and the other consumes it)

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, also for the iOS app
