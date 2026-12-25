# [L] Spike mir2wasmgc: Rattle MIR straight to WebAssembly GC

## Goal

A new Rust prototype crate `mir2wasmgc` translates `varint`, `comb`, `moq_auth`, and `moq_wire` directly from Rattle MIR to WebAssembly GC (hybrid split-memory model), matches Rattle's interpreter on every recorded input and call across Node, Bun, and headless Chromium, catches planted bugs, and reports gzipped size (including JS glue), speed, and `Uint8Array` copy cost beside `mir2js` and `mir2rs` wasm32.

Not in scope: proving `mir2wasmgc` in AnTT, publishing npm packages, or editing `moq-dev/moq` (which tracks web graduation in [moq-dev/moq#13782](https://github.com/moq-dev/moq/issues/13782)).

## Plan

**Reuse the typed-MIR frontend**

- Extract and share the target-independent typed-memory passes from `mir2js` — [`flow.rs`](/mir2js/src/flow.rs) (def-use local splitting and non-escaping storage promotion), [`vars.rs`](/mir2js/src/vars.rs) (pointer-target unification), [`facts.rs`](/mir2js/src/facts.rs) (symbolic `size_of::<T>()` offset sums), plus PR #272's hash-pinned `instead.mir` (split-block `BTreeMap` and typed `swap`) and `fold.rs` (bisimulation function deduplication) — into a shared library crate (or module under [`rattle-ir`](/rattle-ir)) so `mir2js` and `mir2wasmgc` share one frontend.

**Hybrid split-memory WasmGC representation**

- **Scalars:** `bool`/`u8`..`u32`/`i8`..`i32` as `i32` (packed `i8`/`i16` in structs/arrays); `u64`/`i64`/`usize`/`isize` as native `i64` (preserving Rattle's 64-bit overflow proofs with no wasm32 checked-arithmetic aborts and no `wide.ts` limb runtime); `f32`/`f64`/`MaybeNan` as native `f32`/`f64`; `u128`/`i128` as `(i64, i64)` pairs; `Simd<T, N>` as native Wasm `v128`.
- **32-bit index soundness:** every non-ZST `allocate`/`reallocate` and external slice boundary checks `len <= 0x7fff_ffff` (returning `AllocError` or trapping above), so Rattle's `idx < len` proof makes `i32.wrap_i64(idx)` lossless on every proven access.
- **Structs and enums:** small `Copy` structs/tuples stay unboxed in multi-value locals/returns (after `flow.rs` SROA); single-field newtypes (`Slot<T>`, `MaybeUninit<T>`, `String` wrapper) are erased; large structs become WasmGC `(struct ...)` refs. Multi-variant enums (`Message`, `DraftMessage`) use a WasmGC `sub` hierarchy with an immutable `$tag i32` base for O(1) `br_table` dispatch and `(sub final ...)` payload structs (unit variants as pre-allocated immutable globals), avoiding `mir2js`'s flat per-variant slot explosion. Single-niche pointer/box enums (`Option<NonNull>`, `Option<Box<T>>`) lower to `(ref null $T)`.
- **Collections and interior pointers:** `Vec<Primitive>`/`String` use packed `(array (mut i8..f64))` (`array.new_default`, `array.copy`, `array.fill`); `Vec<Struct>`/`Vec<Enum>` use `(array (mut (ref null $T)))` so `Slot<T>` uninit maps to `ref.null`. Specialize pointers into three kinds per `vars.rs`: `StructRef((ref $S))` (nested struct fields are refs, supporting returned reborrows like `&mut group.frames`; non-escaping address-taken scalar fields use call-site copy-in/writeback, escaping ones box only that field), `ArrayPtr((ref $Arr_T), i32)` for counted slices/buffers, and `LinearPtr(i32)` for borrowed host I/O slices. Shallow-clone or unbox on by-value `load` of any mutable struct so later field stores never alias a loaded copy.
- **Host I/O and JS interop:** structured state, `BTreeMap`, `Vec<T>`, and `String` stay on the WasmGC heap (zero bundled allocator, browser GC, canonical `rec` groups for cross-module type sharing). Borrowed host byte/sample slices (`&[u8]`, `&mut [f32]`) use a small linear `WebAssembly.Memory` scratch/BYOB window so WebTransport `ReadableStreamBYOBReader`, WebCodecs `copyTo`, `AudioWorklet`, `i64.load align=1`, and `v128.load` stay zero-copy, while untouched media payloads stay JS `Uint8Array` (`externref`). Also implement pure WasmGC `(array (mut i8))` mode for `varint`/`comb` to measure the exact copy delta.
- **Refusals:** refuse by name what has no sound WasmGC rule (`HashMap`'s mixed-type buffer, `transmute<non_null, usize>`, `expose_provenance`, arbitrary `addr` arithmetic, `bulk compare`/`fill` on non-bytes, `Wait`/`Wake`/`CompareExchange`, `thread_local`, `dyn`, function pointers). Lower single-threaded `Arc` and plain `AtomicLoad`/`Store`/`Fetch`/`Swap` as PR #272 does.

**Checks and measurements**

- **Differential parity:** compare every export of `varint`, `comb`, `moq_auth`, and `moq_wire` against Rattle's recorded interpreter answers (`cases.txt` and `calls.txt`) in Node (V8), Bun (JSC), and headless Chromium.
- **Planted bugs and refusals:** plant at least 5 bugs (e.g., `<=` for `<`, wrong struct field index, wrong enum tag, missing `len <= 0x7fff_ffff` guard, aliased mutable struct `load`) and confirm the parity/test suite catches every one; test every named refusal.
- **Benchmark variants:** measure gzipped size (including JS glue) and speed across Node, Bun, and Chromium against `mir2js` and `mir2rs` wasm32 (`-Oz` and `-O3`) for:
  - **V0:** raw `mir2wasmgc` (with `flow.rs` SROA + `fold.rs` dedup).
  - **V1:** V0 on MIR optimized by a quick MIR opt prototype or [`rattle/miropt`](/quest/m14/miropt/README.md) if available.
  - **V2:** V0/V1 post-processed with `wasm-opt --enable-gc -Oz` and `-O3` (from `nix shell nixpkgs#binaryen`) to bound the theoretical ceiling.
- Measure `Uint8Array` copy tax at 10 B, 200 B, 3.8 kB, and 64 kB (pure WasmGC vs hybrid linear window), and isolate Bun/JSC vs V8 ratios on `ref.cast`, `array.copy`, and `BTreeMap`.
- Document in [`README.md`](/README.md) what is proven (Rattle MIR only) vs tested (`mir2wasmgc`, `instead.mir`, `wasm-opt`, engines), refused constructs, and a clear go/no-go verdict for the web-backend pick in [MoQ's cores](/quest/m14/mir2js-collections-and-moq.md).

**Decisions**

- Decided 2026-12-25: ✅ hybrid split-memory model — WasmGC heap for structs/enums/`Vec`/`String`/`BTreeMap` plus a linear `WebAssembly.Memory` I/O window for borrowed `&[u8]`/`&mut [f32]` and `externref` media payloads, benchmarking pure WasmGC beside it (rejected: pure WasmGC only with mandatory copies on all host slices; linear memory for owned `Vec<u8>` which reintroduces a linear allocator and manual `.free()`).
- Decided 2026-12-25: ✅ run the `mir2wasmgc` spike in `m14` once PR #272 lands `instead.mir` and `fold.rs`, and hold `mir2js` wrappers (`mir2js-collections-and-moq.md`, briefly holding `retire-moq-auth.md` and `delete-rust2.md`) until the spike reports (rejected: deferring the spike to `m17`; graduating `moq_auth` JS on `mir2js` right before a potential web-backend switch; halting PR #272).
- Decided 2026-12-25: ✅ prototype `mir2wasmgc` in Rust first and keep AnTT verification out of scope until the empirical size/speed payoff is measured (rejected: proving `mir2wasmgc` in Rattle before benchmarking JSC/V8).

## Waiting

- kixel-ai/rattle2: [PR #272](https://github.com/kixel-ai/rattle2/pull/272) lands `mir2js/src/instead.mir` and `mir2js/src/fold.rs` on `main` so `mir2wasmgc` extracts and shares them rather than duplicating them. Check that PR #272 is merged on `kixel-ai/rattle2`.

## Related

- [MoQ's cores in TypeScript](/quest/m14/mir2js-collections-and-moq.md) - shares typed-MIR frontend (`flow.rs`, `vars.rs`, `facts.rs`, `instead.mir`, `fold.rs`) and waits on this spike's results for the web-backend pick
- [Retire moq_auth shadow port](/quest/m14/retire-moq-auth.md) - `moq_auth` web graduation depends on the web-backend pick
- [Verified MIR optimizer](/quest/m14/miropt/README.md) - feeds optimized MIR into `mir2wasmgc` as well as `mir2js`, `mir2wasm`, and `mir2llvm`

## Hosts

- linux - from committed or fetched MIR, with Node, Bun, and headless Chromium
- macos - `mini`, for the same checks
