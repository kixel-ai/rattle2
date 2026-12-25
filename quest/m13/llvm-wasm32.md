# [L] WebAssembly (wasm32) codec backend in mir2llvm

## Goal

`mir2llvm --target wasm32` compiles proven WebAssembly codecs (`comb`, `flate`, `h264_transform`, `rbsp`, and `moq_wire`) directly to compact `.wasm` modules with zero Rust `std` panic/formatting bloat (`comb.wasm` under 5 KB raw vs 34.7 KB from `mir2rs`+`rustc`), native `+simd128` vector lowering by default, and proven scalar-peer fallback when targeting scalar-only `wasm32`.

Non-goals: migrating `wasm2lean`'s four Lean proofs ([#255](https://github.com/kixel-ai/rattle2/issues/255)), replacing `snek js` (`mir2js`) for web protocol/control code, or proving Rattle's `core`/`alloc` for 32-bit `usize`.

## Plan

Decided 2026-12-25: ✅ implement native `Width::Bits32` in `mir2llvm` with bare `llvm.trap()` (`unreachable`, 1 byte, zero `std` panic formatting) on `.strict` operations not proven 32-bit-safe by `rattle-ir` range analysis, defaulting shipped Wasm codecs to `+simd128` and leaving `wasm2lean` out of scope (rejected: 64-bit `usize` on `wasm32` linear memory; migrating `wasm2lean`'s 4 Lean proofs here).

- **32-bit width parameterization in `mir2llvm` ([`mir2llvm/src/target.rs`](/mir2llvm/src/target.rs), [`code.rs`](/mir2llvm/src/code.rs), [`form.rs`](/mir2llvm/src/form.rs), [`abi.rs`](/mir2llvm/src/abi.rs), [`crossing.rs`](/mir2llvm/src/crossing.rs)):**
  - Parameterize `Target`, `Scalar::of`, `Emitter::layout`, `Form`, and C/Wasm ABI lowering by `rattle-ir`'s existing `Width` (`Width::Bits32` alongside `Width::Bits64`), cleanly enabling future 32-bit native targets such as `armv7` too.
  - Add `Target::Wasm32` (`wasm32-unknown-unknown`, matching LLVM 23's wasm32 data layout) linked via `wasm-ld --no-entry --gc-sections --export=...` (honoring `[c.exports]` / export allowlists and hiding all internals).
- **Safe 32-bit `.strict` lowering without `std` bloat:**
  - Because Rattle proves `core`/`alloc` only for 64-bit `usize`, lower `.strict` arithmetic, shifts, and `Exact` casts involving `usize`/`isize` (and any `.strict` op whose `rattle-ir` range is not proven to fit 32 bits) on `Width::Bits32` to checked overflow intrinsics branching to `call void @llvm.trap(); unreachable` — emitting a single 1-byte Wasm `unreachable` instruction with zero panic strings, zero `core::fmt`, and zero Rust `std`.
  - Consume `rattle-ir`'s shared range facts from [the middle-end quest](/quest/m13/rattle-ir-middle-end.md) to elide provably-safe traps.
- **SIMD default, `simd128` swizzle, and scalar fallback ([#239](https://github.com/kixel-ai/rattle2/issues/239)):**
  - Default `mir2llvm --target wasm32` codecs to `-mattr=+simd128` and add `llvm.wasm.swizzle` lowering in [`mir2llvm/src/vector.rs`](/mir2llvm/src/vector.rs) alongside NEON `tbl1` and x86 `pshufb`.
  - Support `--scalar` / no-`simd128` builds by invoking `rattle-ir`'s proven scalar-peer selection hook (falling back to proven byte loops such as `rbsp::rest` / `wire_simd` scalar peers rather than LLVM-scalarized `<32 x i8>` vectors), closing [#239](https://github.com/kixel-ai/rattle2/issues/239).
- **Freestanding Wasm runtime & zero-allocator pure codecs ([`mir2llvm/src/runtime.c`](/mir2llvm/src/runtime.c)):**
  - Pure slice codecs (`comb`, `h264_transform`, `rbsp`) never reference `mir2llvm_allocate` and link **zero allocator** (`wasm-ld --gc-sections` drops all heap code).
  - For allocating crates (`flate`, `moq_wire`), provide a tiny (~1.5 KB) freestanding `#ifdef __wasm32__` bump/freelist allocator over `memory.grow` in `runtime.c` (refusing futexes/threads loudly on single-threaded `wasm32`).
- **Proven vs tested & verification:**
  - **Proven** by Rattle: the crates' 64-bit MIR contracts (and scalar-peer equivalence theorems).
  - **Tested only:** 32-bit layout, `wasm32` lowering, bare overflow traps, freestanding allocator, and Wasmtime/V8 execution.
  - Replay all recorded interpreter calls for `comb`, `flate`, `h264_transform`, `wire_simd`, `moq_wire` (and `rbsp` if still in-repo) in both Wasmtime and V8, for both `+simd128` and scalar builds.
  - Plant mistakes (unchecked 32-bit `usize` wrap, wrong `simd128` swizzle lane, scalar fallback calling wrong peer, leaked Wasm heap block) and confirm tests catch each one.
  - Report raw and gzipped `.wasm` sizes and Wasmtime/V8 cycles beside `mir2rs`+`rustc` (`opt-level = "z"` and `3`) and `mir2wasm` in `README.md`.

## Required

- [Shared MIR optimization middle-end and scalar-peer hook in rattle-ir](/quest/m13/rattle-ir-middle-end.md) - supplies shared range analysis for 32-bit trap elision and proven scalar-peer fallback

## Closes

- [Call a proven loop in place of lanes where a target has no vector registers](https://github.com/kixel-ai/rattle2/issues/239)

## Related

- [Per-crate CGU splitting, stable symbols, and ThinLTO caching in mir2llvm](/quest/m13/llvm-cgu-thinlto.md) - shares CGU/symbol infrastructure in `mir2llvm`
- [Compile MoQ's proven cores to TypeScript](/quest/m14/mir2js-collections-and-moq.md) - `snek js` handles protocol/control code while `mir2llvm --target wasm32` handles SIMD/codec loops

## Hosts

- linux - builds and tests from fetched MIR in Wasmtime and Node/V8 (`azure-arm`, `fedora`, or `desktop`)
- macos - `mini`, for the same checks
