# [L] WebAssembly (wasm32) codec backend in mir2llvm

## Goal

`mir2llvm --target wasm32` compiles proven WebAssembly media codecs (`comb`, `flate`, `h264_transform`, and `rbsp` — the sample-loop and SIMD kernels where `mir2js` is 5x slower or refuses SIMD) directly to compact `.wasm` modules with zero Rust `std` panic/formatting bloat (`comb.wasm` under 5 KB raw vs 34.7 KB from `mir2rs`+`rustc`), native `+simd128` vector lowering by default, proven scalar-peer fallback for `--scalar` builds, and a thin JS loader exercised in `rattle2`'s browser/V8 harness for downstream `moq-dev/kodecs` (Opus/H.264 web codecs) and `moq-dev/moq` (browser frame DEFLATE) consumers.

Non-goals: compiling protocol/control crates such as `moq_wire` to Wasm (`snek js` owns web protocol code in [m14](/quest/m14/README.md)), touching `wasm2lean` (planned for deletion in [delete-wasm2lean.md](/quest/m12/delete-wasm2lean.md); [#255](https://github.com/kixel-ai/rattle2/issues/255)), wiring `mir2rs` scalar fallback ([#239](https://github.com/kixel-ai/rattle2/issues/239) stays open for `mir2rs`), or proving Rattle's `core`/`alloc` for 32-bit `usize` (tracked in [verdict32](/quest/m12/verdict32/README.md)).

## Plan

Decided 2026-12-25: ✅ implement native `Width::Bits32` in `mir2llvm` with bare `llvm.trap()` (`unreachable`, 1 byte, zero `std` panic formatting) on `.strict` operations not proven 32-bit-safe by `rattle-ir` range analysis, defaulting shipped Wasm codecs to `+simd128` and leaving `wasm2lean` out of scope (rejected: 64-bit `usize` on `wasm32` linear memory; migrating `wasm2lean`'s 4 Lean proofs here).

- **Target consumers & loader seam:**
  - `README.md` ("Straight to TypeScript") showed that `mir2js` handles protocol code cleanly while sample/SIMD codecs (`comb` is 5x slower in V8; `h264_transform`/`rbsp` use SIMD) must stay on WebAssembly. Expose `snek c --target wasm32` (or `snek wasm`) emitting standalone `.wasm` codec modules plus a minimal TypeScript/JS linear-memory wrapper (`WebAssembly.instantiate` + typed-array slice passing) exercised in headless Chromium (reusing [`ffi/browser.mjs`](/ffi/browser.mjs)) and Node/V8, giving `moq-dev/kodecs` (web Opus `comb`, H.264 `h264_transform` & `rbsp`) and `moq-dev/moq` (browser `flate` frame decompression) a Rust-free Wasm codec artifact.
- **32-bit width parameterization in `mir2llvm` ([`mir2llvm/src/target.rs`](/mir2llvm/src/target.rs), [`code.rs`](/mir2llvm/src/code.rs), [`form.rs`](/mir2llvm/src/form.rs), [`abi.rs`](/mir2llvm/src/abi.rs), [`crossing.rs`](/mir2llvm/src/crossing.rs)):**
  - Parameterize `Target`, `Scalar::of`, `Emitter::layout`, `Form`, and C/Wasm ABI lowering by `rattle-ir`'s existing `Width` (`Width::Bits32` alongside `Width::Bits64`), cleanly enabling future 32-bit native targets such as `armv7` too.
  - Add `Target::Wasm32` (`wasm32-unknown-unknown`, matching LLVM 23's wasm32 data layout) linked via `wasm-ld --no-entry --gc-sections --export=...` (honoring `[c.exports]` / export allowlists and hiding all internals).
- **Safe 32-bit `.strict` lowering without `std` bloat:**
  - Because Rattle proves `core`/`alloc` only for 64-bit `usize`, lower `.strict` arithmetic, shifts, and `Exact` casts involving `usize`/`isize` (and any `.strict` op whose `rattle-ir` range is not proven to fit 32 bits) on `Width::Bits32` to checked overflow intrinsics branching to `call void @llvm.trap(); unreachable` — emitting a single 1-byte Wasm `unreachable` instruction with zero panic strings, zero `core::fmt`, and zero Rust `std`.
  - Consume `rattle-ir`'s shared range facts from [rattle-ir-ranges-and-peers.md](/quest/m13/rattle-ir-ranges-and-peers.md) to elide provably-safe traps.
- **SIMD default, `simd128` swizzle, and scalar fallback:**
  - Default `mir2llvm --target wasm32` codecs to `-mattr=+simd128` and add `llvm.wasm.swizzle` lowering in [`mir2llvm/src/vector.rs`](/mir2llvm/src/vector.rs) alongside NEON `tbl1` and x86 `pshufb`.
  - Support `--scalar` / no-`simd128` builds by invoking `rattle-ir`'s `mir/peers.txt`-verified scalar-peer selection hook (falling back to proven byte loops such as `rbsp::rest` / `wire_simd` scalar peers rather than LLVM-scalarized `<32 x i8>` vectors).
- **Freestanding Wasm runtime & zero-allocator pure codecs ([`mir2llvm/src/runtime.c`](/mir2llvm/src/runtime.c)):**
  - Pure slice codecs (`comb`, `h264_transform`, `rbsp`) never reference `mir2llvm_allocate` and link **zero allocator** (`wasm-ld --gc-sections` drops all heap code).
  - For allocating codecs (`flate`), provide a tiny (~1.5 KB) freestanding `#ifdef __wasm32__` bump/freelist allocator over `memory.grow` in `runtime.c` (refusing futexes/threads loudly on single-threaded `wasm32`).
- **Proven vs tested & verification:**
  - **Proven** by Rattle: the crates' 64-bit MIR contracts (and scalar-peer equivalence theorems).
  - **Tested only:** 32-bit layout, `wasm32` lowering, bare overflow traps, freestanding allocator, JS loader, and Wasmtime/V8/Chromium execution.
  - Replay all recorded interpreter calls for `comb`, `flate`, `h264_transform`, `wire_simd` (and `rbsp` if still in-repo) in Wasmtime, V8 (Node), and headless Chromium, for both `+simd128` and `--scalar` builds.
  - Test 32-bit `usize` wrap traps, `simd128` swizzle lane order, `--scalar` peer dispatch, and freestanding Wasm allocator leak/bounds behavior directly in Wasmtime/V8 unit tests without adding mutant hooks to `mir2llvm`.
  - Report raw and gzipped `.wasm` sizes and Wasmtime/V8 cycles beside `mir2rs`+`rustc` (`opt-level = "z"` and `3`) and `mir2wasm` in `README.md`.

## Required

- [Shared range analysis and verified scalar-peer selection in rattle-ir](/quest/m13/rattle-ir-ranges-and-peers.md) - supplies shared range analysis for 32-bit trap elision and `mir/peers.txt`-verified scalar-peer fallback

## Related

- [Self-hosting verified MIR→MIR optimizer (`rattle/miropt`)](/quest/m14/miropt/README.md) - verified MIR→MIR passes can run before `mir2llvm --target wasm32`
- [Spike mir2wasmgc: Rattle MIR straight to WebAssembly GC](/quest/m14/mir2wasmgc-spike.md) - companion WasmGC web-backend spike (while `mir2llvm --target wasm32` delivers LLVM `-O3` SIMD linear-memory codecs)
- [Zero-patch 32-bit (wasm32/armv7) overflow proofs](/quest/m12/verdict32/README.md) - once a crate has a verified `verdict32` certificate, `mir2llvm --target wasm32` can also elide remaining 32-bit overflow traps for that crate
- [Call a proven loop in place of lanes where a target has no vector registers](https://github.com/kixel-ai/rattle2/issues/239) - solved for `mir2llvm --target wasm32` here; stays open for `mir2rs` while `mir2rs` remains untouched during `crates.io` graduation
- [Per-crate CGU splitting, stable symbols, and ThinLTO caching in mir2llvm](/quest/m13/llvm-cgu-thinlto.md) - shares CGU/symbol infrastructure in `mir2llvm`
- [Compile MoQ's proven cores to TypeScript](/quest/m14/mir2js-collections-and-moq.md) - `snek js` handles protocol/control code while `mir2llvm --target wasm32` handles SIMD/codec loops

## Hosts

- linux - builds and tests from fetched MIR in Wasmtime, Node/V8, and headless Chromium (`azure-arm`, `fedora`, or `desktop`)
- macos - `mini`, for the same checks
