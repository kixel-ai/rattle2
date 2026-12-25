# [L] Unified Api TypeScript surface, Symbol.dispose, and layout-erased Vec

## Goal

Emit the shared `snek-ffi` `Api` TypeScript surface directly from `mir2js` so one TypeScript program (including `using` blocks) compiles and runs unchanged across Web (`snek js`), Node (`snek ffi --lang node`), and React Native (`snek ffi --lang react-native`), with zero-cost `[Symbol.dispose]()` on owned handles, sound `U53` (proven `<= 2^53 - 1`) vs branded `U64`/`I64`/`U128`/`I128` integers, explicit zero-copy `Uint8Array` views, and a single layout-erased `Vec<T>` class in `js_std`.

Non-goals: building the Node-API addon or React Native JSI TurboModule themselves (covered by [Node and React Native by snek ffi](/quest/m13/ffi-node-and-react-native.md)), or adding silent copies/UTF-8 encodings at API boundaries.

## Plan

Decided 2026-12-25: ✅ emit the unified `Api` `.d.ts` shared across `snek js`, Node, and React Native with zero-cost `[Symbol.dispose]()` on `snek js` owned handles, branded `U53`/`U64`/`I64`/`U128`/`I128` integers (keeping `number | Limbs`, never `bigint`), explicit zero-copy `Uint8Array` views, and a single layout-erased `Vec<T>` class in `js_std` (updating the 2026-12-24 per-type translated `Vec` decision if `mir2js` stays after [the WasmGC spike](/quest/m14/mir2wasmgc-spike.md); rejected: keeping per-type Rattle-translated `Vec_<T>_*` glue in every crate; leaving `[Symbol.dispose]` native-only so Web and Node/RN diverge on `using`).

- **Shared `snek-ffi` `.d.ts` generator from [`snek-ffi/src/ir.rs`](/snek-ffi/src/ir.rs) (`Api`):**
  - Coordinate the shared TypeScript declaration module in `snek-ffi` with [Node and React Native](/quest/m13/ffi-node-and-react-native.md): because `.d.ts` generation depends only on `snek-ffi`'s existing `Api`, whichever quest lands first factors the shared `.d.ts` generator into `snek-ffi` (honoring the exact `U53`/`U64`/`I64`/`U128`/`I128`, `[Symbol.dispose]()`, explicit `Uint8Array` views, and layout-erased `Vec<T>` contract) and the other consumes it directly — avoiding blocking `mir2js` and `moq_auth` graduation on the native C/Python/React Native addon chain.
  - Emit the `Api` class/record/union surface directly from `mir2js` (replacing flat tuple exports and [`mir2js/src/shell.rs`](/mir2js/src/shell.rs)'s `Vec_<T>_*` flat wrappers): plain `Record`s cross as typed JS objects, `Option<T>` as `T | undefined`, fieldless enums as unions, and owned handles (`Vec`, `RattleString`, `BTreeMap`, crate objects with `Drop`) as classes.
- **Portable `[Symbol.dispose]()` across Web, Node, and React Native:**
  - Put `[Symbol.dispose](): void` on the shared `js_std` handle base class (`mir2js/runtime/rs/values.ts`, with `Symbol.dispose ?? Symbol.for("Symbol.dispose")` shim for engines lacking native `Symbol.dispose`).
  - In release builds it is a ~25-byte empty no-op; in debug builds it marks the handle consumed so use-after-dispose traps during JS tests, matching native handle safety.
- **Explicit conversions and zero-copy `Uint8Array` hot path:**
  - `&[u8]` parameters accept `Uint8Array` directly with zero copy (`arr, 0, arr.length` straight into MIR).
  - Owned `Vec<u8>` (`Bytes` / `Vec<u8>`) exposes explicit `.view(): Uint8Array` (zero-copy `subarray`, aliasing until mutated/disposed), `.intoUint8Array(): Uint8Array` (consuming zero-copy move), `Vec.adopt(arr)` (consuming zero-copy take), and `.copy(): Uint8Array` / `Vec.copyFrom(arr)` (explicit copies).
  - `&str` inputs take `RattleStringRef` (or explicit `RattleString.fromString(text)`) so UTF-16→UTF-8 encoding stays visible and reusable.
- **Sound `U53` and branded 64/128-bit integers (`U53`, `U64`, `I64`, `U128`, `I128`):**
  - Rattle's `usize` and `isize` are 64-bit, and [`rattle/js_std/src/calls.rt`](/rattle/js_std/src/calls.rt) already exercises `Vec<usize>` containing `usize::MAX` (`18446744073709551615`) as limbs.
  - Brand **only values proven `<= 2^53 - 1`** (via `rattle-ir`'s range analysis or `Repr::valid` bounds, such as bounded collection lengths, counts, and byte offsets) as `U53` (assignable to plain `number`).
  - Type general `usize` / `isize` with the same branded `number | Limbs64` types (`U64` / `I64`) as `u64` / `i64`, alongside distinct branded `U128` / `I128` (`number | Limbs128`, never `bigint`), with explicit `fromBigInt`/`toBigInt` conversions and a debug boundary guard rejecting plain JS `number` outside `[-2^53 + 1, 2^53 - 1]` (eliminating the silent `>= 2^53` comparison footgun noted in [`README.md`](/README.md#straight-to-typescript)).
- **Layout-erased `Vec<T>` in `js_std`:**
  - Supersede [`mir2js/src/element.rs`](/mir2js/src/element.rs)'s per-type generated `Vec_<T>_*` functions with one generic `Vec<T>` class in `js_std` parameterized by a tiny element codec/stride descriptor (0 bytes of generated code per element struct; naturally supports `Vec<OtherCrate::T>` like `Vec<track_demand::Range>` and `Vec<kixel_node::Report>` as well as `Vec<(A, B)>` without duplicating ~800 B per crate). Keep `js_std::Object` deleted.
- **Proven vs tested & checks:**
  - **Proven** by Rattle: the crate's MIR. **Tested only:** `mir2js` `Api` marshaling, `[Symbol.dispose]`, branded wide guards, and layout-erased `Vec<T>`.
  - Replay all recorded calls of all seven MoQ cores, `js_std` (including `Vec<usize>` with `usize::MAX`), and `boundary` through the generated `Api` surface in Node, Bun, headless Chromium, and Node debug builds.
  - Verify with `tsc --strict` that one shared TypeScript consumer (using `using`, `Uint8Array`, `Vec<T>`, `RattleString`, `U64`, and `U53`) compiles cleanly against the shared `.d.ts` emitted for both `snek js` and Node/React Native.
  - Plant bugs (use-after-dispose not caught in debug, plain `2**53` accepted silently as `U64`, `I64` accepted for `U64`, general `usize` typed as plain `number`/`U53` breaking `usize::MAX` in `js_std`, mutating through `VecRef`, unintended copy on `&[u8]` input) and confirm tests catch each one.
  - Measure wrapper size overhead across all seven MoQ crates and report in [`README.md`](/README.md).

## Required

- [Shared range analysis and verified scalar-peer selection in rattle-ir](/quest/m13/rattle-ir-ranges-and-peers.md) - supplies the `<= 2^53 - 1` range facts deciding `U53` vs `U64`

## Related

- [Node and React Native by snek ffi](/quest/m13/ffi-node-and-react-native.md) - shares the `snek-ffi` `.d.ts` generator module (whichever lands first builds it and the other consumes it)
- [Compile MoQ's proven cores to TypeScript](/quest/m14/mir2js-collections-and-moq.md) - measures final wrapped sizes and `moq/js` parity
- [Single-copy JS B-tree at the RawMap boundary](/quest/m14/mir2js/rawmap-btree.md) - supplies `BTreeMap` in `js_std`
- [Opt-in mir2llvm WASM sidecar packaging for DSP and codec crates](/quest/m14/mir2js-wasm-sidecar.md) - reuses the shared `Api` scalar/record/disposal types for `/wasm` subpaths

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
