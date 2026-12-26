# [M] Node and React Native by snek ffi

## Goal

`snek ffi --lang node,react-native` writes a Node-API addon, which Node, Bun and Deno load, and a C++ JSI TurboModule for React Native. Both have the TypeScript API that [`snek js`](/quest/m14/README.md) gives, so a program can switch between native code and WebAssembly by its import.

## Plan

- **Node:** port `ffi/node`, which has no C ABI in between, as an addon in Rattle that imports Node-API.
- **React Native:** rust2 [dropped it](https://github.com/kixel-ai/rust2/pull/1597). Take `ffi/src/jsi.rs`, `ffi/runtime/rt.jsi.hpp`, `ffi/runtime/rt.rn.ts` and the host in `ffi/tests/rn_host.cpp` from [`54aca9e5`](https://github.com/kixel-ai/rust2/tree/54aca9e513c75d4eb2a312d1981ba06377789cd5/ffi), and bring them up to the core's `Api`.
- **One API:** share one `.d.ts` generator from the `Api` in `snek-ffi` across Node, React Native, and the web backend (`snek js` / WasmGC): whichever of this quest or [Wrap and verify MoQ's proven cores for the web](/quest/m14/web-cores.md) lands first builds the shared module in `snek-ffi` and the other consumes it directly. Values proven `<= 2^53 - 1` (via `Repr::valid`, such as bounded lengths and offsets) are branded `U53` (`number`, crossed via `f64`/`i32` with zero `BigInt`); general `usize`/`isize` (64-bit in Rattle) and `u64`/`i64`/`u128`/`i128` use branded native `bigint`, never `Limbs`.
- **No silent conversion:** by [the rule in m13](/quest/m13/README.md), a `String` or a `Vec` is a type of the shared runtime (on the web, [one WasmGC module per app](/README.md#straight-to-webassembly-gc)), with zero-copy `Uint8Array` input for `&[u8]` and explicit `.view()` / `.intoUint8Array()` / `.copy()` / `fromString()` conversions.
- **Unified disposal:** owned handles implement `[Symbol.dispose]()` across all three targets (closing native handles in Node/React Native, and a zero-cost no-op in release / use-after-dispose guard in debug on `snek js`) so `using` code switches between native and the web by changing only its import.

**Checks**

- Compare each exported function of `moq_wire` and `slab` with the interpreter's answers, in Node, Bun and Deno, and in Hermes through the JSI host.
- Build a React Native app for Android and one for iOS, and run the same cases in each once.
- Check with `tsc --strict` that one program compiles against both.
- Test wrong-thread handle access, values above 2^53 (exact object representation with no rounding), and double-close / use-after-close directly in the Node/Hermes test suites.
- Measure calls and copies against rust2's Node binding, and the size of each addon.

**Decisions**

- Decided 2026-12-23: ✅ bring React Native back, which rust2 dropped on 2026-12-11 (rejected: only Node).
- Decided 2026-12-25: ✅ align the shared `.d.ts` with zero-cost `[Symbol.dispose]()` on `snek js` owned handles, branded `U53` (proven `<= 2^53 - 1`) vs `U64`/`I64`/`U128`/`I128`, and layout-erased `Vec<T>` in the shared runtime so `using` code is 100% portable across Web, Node, and React Native (rejected: keeping `[Symbol.dispose]` native-only).
- Decided 2026-12-26: ✅ drop `number | Limbs` and standardize on branded `U53` (`number`, crossed via `f64`/`i32`) plus native `bigint` for general 64/128-bit integers across Web, Node, and React Native, resolving PR #443's surface conflict. A throwaway WasmGC benchmark across Node 24 (V8), Chromium (V8), and Bun 1.4.5 (JSC) measured native `bigint -> i64` beating `number | Limbs` by 1.8x–7.3x (5.3/3.1/15.4 ns small, 5.7/4.8/15.0 ns large vs 9.4–41.4 / 8.9–27.6 / 22.6–75.9 ns for `Limbs` over `i64` or split `(i32, i32)`), while `U53 -> f64` hit 3.8–4.8 ns everywhere (rejected: keeping `number | Limbs`).

## Required

- [Python's extension in Rattle](/quest/m13/ffi-glue-direct.md) - is the pattern for a module that a runtime loads

## Related

- [MoQ's cores for the web](/quest/m14/web-cores.md) - shares the TypeScript API

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, also for the iOS app
