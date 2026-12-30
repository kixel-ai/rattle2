# [S] Generalize snek js and Node numeric lists to JS TypedArrays

## Goal

Generalize [`snek-ts`](/snek-ts/src/lib.rs), [`mir2llvm/web.mjs`](/mir2llvm/web.mjs), and `snek-ffi`'s Node JS wrapper ([`snek-ffi/src/native/native.mjs`](/snek-ffi/src/native/native.mjs)) from `u8`-only `Uint8Array` to matching JS TypedArrays (`Int8Array`, `Uint8Array`, `Int16Array`, `Uint16Array`, `Int32Array`, `Uint32Array`, `BigInt64Array`, `BigUint64Array`, `Float32Array`, `Float64Array`) for `copyOut` and `copyIn` on all fixed-width numeric `Vec<T>` and slice lists (excluding `String`/`&str`, `bool`, `u128`/`i128`, and word-sized `usize`/`isize`), keeping plain Rattle `pub struct`s and explicit per-column conversions intact. Scoped zero-copy `withView()` already gives these arrays on the web since [PR `#676`](https://github.com/kixel-ai/snek/pull/676), only for lists that no write can break, and stays as it is.

Non-goals: widening `withView()` to shared `&[T]`, plain `f32`/`f64` or borrowed lists (they use `copyOut`), introducing a bespoke auto-unpacking columnar-record ABI (which violates the 2026-12-24 explicit-copy decision in [`quest/m13/README.md`](/quest/m13/README.md#plan)), converting `bool`, `u128`/`i128`, or word-sized `usize`/`isize` lists to TypedArrays, rewriting Node's `.rt` N-API glue to call `napi_create_typedarray` before [the direct trampoline spike](/docs/direct-mir2llvm-ffi-spike.md) settles, or extending Rattle's MIR proof beyond MIR.

## Plan

Decided 2026-12-28 (maintainer, `/quest-import` for [`#649`](https://github.com/kixel-ai/snek/issues/649); updated in PR `#659` to build on `withView()`):
- ✅ Reframe away from a bespoke auto-unpacking columnar-record ABI; instead generalize `mir2llvm/web.mjs`, `snek-ts`, and `snek-ffi/src/native/native.mjs` from `u8`-only `Uint8Array` to matching JS TypedArrays for `copyOut`, `copyIn`, AND scoped zero-copy `withView()` (superseding raw `view()` per [PR `#676`](https://github.com/kixel-ai/snek/pull/676)) across all fixed-width numeric `Vec<T>`/`&[T]` lists (refusing `String`/`&str`), keeping JS-side Node parity first and deferring native N-API `napi_create_typedarray` in `.rt` glue until `spike-direct-mir2llvm-ffi` settles (rejected: keeping `withView()` `Uint8Array`-only; shipping raw unscoped `view()` over `String`/`&str`; doing full N-API `.rt` glue churn before PR #643 settles; bespoke columnar-record auto-unpacking ABI; closing #649).

Decided 2026-12-29 (AFK orchestrator, PR [`#676`](https://github.com/kixel-ai/snek/pull/676)), narrowing the `withView()` part of the above:
- ✅ Refuse what a write could break, as JavaScript has no read-only TypedArray: `withView()` opens only a `Vec<T>` or `&mut [T]` of fixed-width integers or `MaybeNan` floats that no live handle borrows. Shared `&[T]` and plain `f32`/`f64` lists use the explicit `copyOut` (rejected: passing a hidden copy for those lists; keeping zero-copy for all and documenting it as read-only).

Verified baseline, with PR `#676`:
- Rust (`mir2rs`) already transfers `exact` numeric `Vec<T>` in O(1) via `rt::vec_from` ([`mir2rs/src/surface.rs`](/mir2rs/src/surface.rs#L127), [`mir2rs-rt/src/rt.rs`](/mir2rs-rt/src/rt.rs#L987)), and its [borrowed views](/docs/mir2rs.md#borrowed-views) (`TRef<'a>`) lend `&[T]` in Rust; C/C++/Go/Python/Kotlin/Swift already support bulk numeric slices.
- [`mir2llvm/web.mjs`](/mir2llvm/web.mjs) special-cases only `isBytes(element)` (`u8`) in `copyIn` and `copyOut`, while every other numeric list loops per element into a JS `Array`. Its `withView` already gives all ten TypedArrays, checks alignment, blocks re-entrant calls, rejects thenables, and refuses by name `String`/`&str`, shared `&[T]`, plain `f32`/`f64`, `usize`/`isize`, 128 bits, and lists with a live borrower. `Api.withView` in [`mir2llvm/src/web/typescript.rs`](/mir2llvm/src/web/typescript.rs) has the matching declaration, and [`mir2llvm/tests/web/binding.mjs`](/mir2llvm/tests/web/binding.mjs) (`views`) tests both sides.
- TypeScript names tell `MaybeNan<f32>` and `f32` apart, so a web package can have a list of each. A native package still can't: [`snek-ffi/src/collect.rs`](/snek-ffi/src/collect.rs) gives both elements the same key, and [`snek-ffi/src/abi.rs`](/snek-ffi/src/abi.rs) refuses the two `Vec_f32` objects by name. The same goes for `f64`.
- [`snek-ts/src/lib.rs`](/snek-ts/src/lib.rs#L27-L46) currently collapses `f32`/`f64`/`MaybeNan<f32>`/`MaybeNan<f64>` into `Type::Number` and `usize`/`isize` into `Type::Integer(64, signed)`, and hardcodes `Uint8Array` only for `Type::Integer(8, false)` at [`snek-ts/src/lib.rs`](/snek-ts/src/lib.rs#L437-L444).
- [`mir2llvm/src/web.rs`](/mir2llvm/src/web.rs#L571) already records `layouts[of].word` for `usize`/`isize` (`4` bytes on `wasm32` vs `8` bytes on 64-bit Node), while [`snek-ffi/src/native.rs`](/snek-ffi/src/native.rs#L472-L484) maps `Int::Usize`/`Int::Isize` to `Is::Integer(64, is_signed)` without a `word` flag.

Implementation steps:

1. **Type model and breaking TypeScript declarations ([`snek-ts/src/lib.rs`](/snek-ts/src/lib.rs), [`mir2llvm/src/web/typescript.rs`](/mir2llvm/src/web/typescript.rs), [`snek-ffi/src/native.rs`](/snek-ffi/src/native.rs)):**
   - Distinguish fixed-width numeric elements eligible for TypedArrays in `snek_ts::Type` (add float width distinction `f32` vs `f64` and a `word` distinction for `usize`/`isize` so `usize`/`isize` keep `U64[]`/`I64[]` and match identically across `wasm32` web and 64-bit Node `Api`):
     - `i8` → `Int8Array`, `u8` → `Uint8Array`, `i16` → `Int16Array`, `u16` → `Uint16Array`, `i32` → `Int32Array`, `u32` → `Uint32Array`, `i64` → `BigInt64Array`, `u64` → `BigUint64Array`, `f32` / `MaybeNan<f32>` → `Float32Array`, `f64` / `MaybeNan<f64>` → `Float64Array`.
     - Exclude `bool`, `u128`, `i128`, and word-sized `usize`/`isize` (staying JS arrays).
   - Update `snek-ts` (`PRELUDE`, `API`, `used` set, and `Type::List` emission):
     - Define a `NumericArray` union type of the 10 TypedArray constructors.
     - Update `Api.copyOut(value: Owned): Field[] | NumericArray` and per-list `split(value): <TypedArray>` (breaking `snek-ts` return type change, e.g., `Vec_u64.split` changes from `U64[]` to `BigUint64Array`; mark the implementation PR title `!`).
     - Keep `copyIn` / `make` accepting both the matching TypedArray and `Iterable<number | bigint>` (validating every element when non-TypedArray).
     - Keep `copyBytes` / `.bytes` for `u8`/`String`/`&str` byte lists.
   - Name `NumericArray` in the existing `Api.withView` declaration ([`mir2llvm/src/web/typescript.rs`](/mir2llvm/src/web/typescript.rs)) in place of its own union, and keep its documented refusals and `NativeApi.borrowBytes(bytes: Uint8Array): Region`.
   - Record `word: bool` (matching `mir2llvm/src/web.rs`) in [`snek-ffi/src/native.rs`](/snek-ffi/src/native.rs) `index.json` metadata and pass it to `snek-ts` so web (`snek js`) and Node (`snek ffi --lang node`) generate identical `Api` declarations.

2. **Web runtime (`mir2llvm/web.mjs`):**
   - Move the element-to-constructor mapping out of `withView` into a helper that `copyOut` and `copyIn` share, giving `{ Ctor, bytes, isFloat, allowsNan, checkType }` for each fixed-width numeric element (`!layouts[element].word`, `bits <= 64`, not `bool`).
   - **`withView(token, fn)`**: use that helper, and keep each refusal. Add only the host check: verify little-endian once (`new Uint16Array(new Uint8Array([1, 0]).buffer)[0] === 1`), and fail loudly on a big-endian host rather than pass byte-swapped values.
   - **`copyOut(token)`** ([`mir2llvm/web.mjs`](/mir2llvm/web.mjs)):
     - For fixed-width numeric lists: return `new Ctor(0)` when `length === 0`; on little-endian hosts take the fast path `new Ctor(own.memory.buffer, pointer, length).slice()` (one bulk memcpy out of WASM memory); on big-endian hosts fill `new Ctor(length)` via `DataView` with `littleEndian = true`.
     - Preserve handle consumption and element/block freeing (`freeElements`, `freeBlock`).
   - **`copyIn(of, source)`** ([`mir2llvm/web.mjs`](/mir2llvm/web.mjs)):
     - For fixed-width numeric lists:
       - When `source instanceof Ctor`: snapshot non-`ArrayBuffer`, `SharedArrayBuffer`, WASM-memory-aliasing (`source.buffer === own.memory.buffer`), or subclass inputs via a clean `new Ctor(source.buffer, source.byteOffset, source.length)` / `.slice()` before allocation (passing element count `source.length`, not `source.byteLength`, to prevent TOCTOU, neighboring-memory reads, and detachment on memory growth, matching `bytesOf` at [`mir2llvm/web.mjs`](/mir2llvm/web.mjs)).
       - For non-`MaybeNan` `f32`/`f64`, validate `!Number.isNaN(x)` for every element (matching [`snek-ts/src/shared.mjs`](/snek-ts/src/shared.mjs#L19-L29)); for `MaybeNan<f32>`/`MaybeNan<f64>`, accept NaN without rejecting.
       - For non-TypedArray iterables, validate each element via `check(elementType, it)` into a fresh `Ctor` before allocating WASM memory.
       - Copy raw bytes into WASM memory in bulk on little-endian hosts (`bytes.set(new Uint8Array(from.buffer, from.byteOffset, from.byteLength), pointer)`), with `DataView` fallback on big-endian hosts.
     - Keep `copyBytes` and `copyInto` checking `u8` byte lists specifically.

3. **Node JS wrapper parity ([`snek-ffi/src/native/native.mjs`](/snek-ffi/src/native/native.mjs)):**
   - Update `lists` classification ([`snek-ffi/src/native/native.mjs`](/snek-ffi/src/native/native.mjs#L14)) to identify the same 10 fixed-width numeric element types (excluding `bool`, `u128`/`i128`, and `word` `usize`/`isize`).
   - In `copyOut`: wrap the raw numeric array returned by the native addon into the matching TypedArray (`new Ctor(items)`), keeping `u8` fast path (`Uint8Array`) unchanged.
   - In `copyIn`: accept matching TypedArrays (validating NaN on non-`MaybeNan` `f32`/`f64` and snapshotting `SharedArrayBuffer`/subclasses) as well as iterables, converting to the native addon's expected array representation.
   - Keep `snek js` and Node `Api` types and behavior identical without touching `.rt` N-API glue.

4. **Docs, test harness updates & verification (proven vs tested):**
   - Update [`docs/mir2llvm.md`](/docs/mir2llvm.md#for-the-web) and [`docs/snek-ffi.md`](/docs/snek-ffi.md#node) (Node numeric list representation) to document the generalized TypedArray `copyOut`/`copyIn` surface, exclusions (`bool`, `u128`/`i128`, `usize`/`isize`), and the `Array.from` note when mapping TypedArrays to non-numeric outputs.
   - Update [`mir2llvm/tests/shared.mjs`](/mir2llvm/tests/shared.mjs#L105): restrict `hexOf` to unsigned `u8` (`bits === 8 && !signed`) and use `Array.from(items, (it, i) => this.show(item, [it], wanted?.[i]))` instead of `items.map(...)` so TypedArray returns do not coerce stringified `u64`/`i64` values during replay.
   - Update [`snek-ts/src/test.rs`](/snek-ts/src/test.rs#L79) (`qualified_names_survive_a_different_export_order` and new tests for all 10 TypedArray types plus `bool`, `u128`/`i128`, `usize`/`isize`, `f32`/`f64`/`MaybeNan`).
   - **Proven:** None — JS/TS runtime and FFI wrapper only; Rattle's proof covers 64-bit MIR and stops at MIR.
   - **Tested only:**
     - Add web (`mir2llvm-web`) and Node FFI tests covering all 10 TypedArray types (`i8`, `u8`, `i16`, `u16`, `i32`, `u32`, `i64`, `u64`, `f32`, `f64`, `MaybeNan<f32>`, `MaybeNan<f64>`) plus exclusions (`bool`, `u128`/`i128`, `usize`/`isize`):
       - `u64`/`i64` extremes (`2^53 + 1`, `u64::MAX`, `i64::MIN`), `-0.0`, NaN acceptance for `MaybeNan` vs rejection for `f32`/`f64`.
       - Empty lists (`length === 0`), alignment checks, detached/shared/subclass/WASM-aliased input buffers, and `live() === before` leak checks, keeping the `views` test of `withView()` refusals green.
     - Run `snek-ts`, `mir2llvm-web`, Node FFI tests, and full `just ci`.

## Closes

- [#649](https://github.com/kixel-ai/snek/issues/649)

## Related

- [Borrowed views in mir2rs](/docs/mir2rs.md#borrowed-views) - complementary zero-copy `&[T]` view ergonomics in Rust
- [Spike direct mir2llvm FFI trampolines over pre-proved ffi_runtime](/docs/direct-mir2llvm-ffi-spike.md) - settles FFI glue architecture before adding native N-API `napi_create_typedarray` in `.rt` glue
