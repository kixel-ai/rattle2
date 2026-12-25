# [M] Opt-in mir2llvm WASM sidecar packaging for DSP and codec crates

## Goal

Give compute, DSP, and codec Rattle crates opt-in `mir2llvm --target wasm32` (`+simd128`) npm packaging under `snek js` — dual packaging (`index.ts` sync pure-TypeScript default + explicit async `./wasm` subpath) starting with `comb` (the one compute crate with an existing `[js]` build), plus WASM-only packaging for SIMD-heavy codecs (`h264_transform`, `rbsp`) that `mir2js` refuses and have no pure-JS consumer — using explicit reusable linear-memory buffers (`WasmBuffer`) on `/wasm` so no copy is ever hidden.

Non-goals: implementing `mir2llvm --target wasm32` itself (owned by [WebAssembly (wasm32) codec backend in mir2llvm](/quest/m13/llvm-wasm32.md)), compiling MoQ's protocol/control/auth/routing/cache cores to linear-memory WASM, porting unported SIMD crates like `h264_transform` to `mir2js` without a named pure-JS consumer, re-introducing `rustc` or `rust2-wasm`, or proving Rattle's `core`/`alloc` for 32-bit `usize`.

## Plan

Decided 2026-12-25:
- ✅ Pair pure-TS protocol cores with opt-in `mir2llvm --target wasm32` (`+simd128`, zero `rustc`/Rust `std`) packaging for DSP/codec crates, building directly on [`quest/m13/llvm-wasm32.md`](/quest/m13/llvm-wasm32.md) (rejected: deferring WASM packaging out of `m14`; using `mir2rs` + `rustc` `wasm32` with ~14 kB Rust `std` panic overhead).
- ✅ Start dual packaging (sync pure-JS default + explicit async `./wasm` subpath) with `comb`, allow WASM-only packaging for unported SIMD codecs with no JS consumer, and expose explicit linear-memory buffers (`WasmBuffer` with explicit `copyIn`/`copyOut` and buffer reuse) on `/wasm` per [`AGENTS.md`](/AGENTS.md) and [m13's explicit-copy rule](/quest/m13/README.md) (rejected: hiding linear-memory copies behind identical `Uint8Array` signatures; forcing pure-JS builds for SIMD codecs that `mir2js` refuses; async WASM-first default with runtime fallback).

- **Consume `mir2llvm --target wasm32` from [`m13`](/quest/m13/llvm-wasm32.md):**
  - Build strictly on [`quest/m13/llvm-wasm32.md`](/quest/m13/llvm-wasm32.md)'s `mir2llvm --target wasm32` (`Width::Bits32`, `+simd128` default, bare `llvm.trap()`, zero-allocator pure-slice runtime, and freestanding `flate` allocator). Add only the `snek js` npm package layout, TypeScript `Api` wrapper, and `WasmBuffer` binding layer that `llvm-wasm32.md` does not ship.
- **Explicit linear-memory buffers (`WasmBuffer<T>`) on `/wasm`:**
  - By [`AGENTS.md`](/AGENTS.md) and [m13's 2026-12-24 explicit-copy decision](/quest/m13/README.md), never hide linear-memory copies behind zero-copy `Uint8Array`/`Float32Array` parameters.
  - Reuse the crate's shared `snek-ffi` `Api` scalar, record, branded-integer (`U53`/`U64`), error, and `[Symbol.dispose]()` types on `wasm.ts`, and represent slice parameters/returns with explicit reusable linear-memory buffer handles (`WasmBytes`, `WasmF32Slice`, `WasmI16Slice`, implementing `[Symbol.dispose]()`) providing `alloc(len)`, `copyIn(src)`, `copyOut(dst)`, and `view()` (re-deriving the `TypedArray` view from `memory.buffer` or trapping on stale detached views after `memory.grow`). Callers allocate once per stream/frame and explicitly control every cross-memory copy.
- **Dual (`comb`) and WASM-only (`h264_transform`, `rbsp`) npm package emission in `snek js`:**
  - Add opt-in `[js]` manifest settings:
    - `wasm_sidecar = true` for dual-packaged crates that already have a `[js]` build (starting with `comb`; any other crate such as `flate` must first port a `[js]` target for a named consumer before enabling dual packaging). Emits `index.ts` (sync pure-JS default), `kernel.wasm` (stripped `mir2llvm --target wasm32` `+simd128` binary), `wasm.ts` (`export async function load(source?: WebAssembly.Module | Response | BufferSource | URL): Promise<WasmApi>` defaulting to `new URL("./kernel.wasm", import.meta.url)`), and `package.json` with `"exports": { ".": "./index.ts", "./wasm": "./wasm.ts" }` and `"sideEffects": false`.
    - `wasm_only = true` for SIMD-heavy codecs (`h264_transform`, and `rbsp` if still in-repo) that `mir2js` refuses and have no pure-JS consumer. Emits `kernel.wasm`, `wasm.ts`, and `"exports": { ".": "./wasm.ts" }` without requiring a pure-JS `mir2js` build.
- **Behavior under each web-backend pick ([`/quest/m14/mir2js/README.md`](/quest/m14/mir2js/README.md)):**
  - If the maintainer keeps `mir2js`: ship both dual `comb` packaging (reusing `unified-api-and-js-std.md`'s `snek js` layout and shared `Api` types) and `wasm_only = true` packaging for `h264_transform`/`rbsp`.
  - If the maintainer switches to `mir2wasmgc` and removes `quest/m14/mir2js/` (`quest rm` drops the `unified-api-and-js-std.md` prerequisite below): keep this quest for `wasm_only = true` packaging of compute/SIMD codecs (`comb`, `h264_transform`, `rbsp`) directly on top of [`quest/m13/llvm-wasm32.md`](/quest/m13/llvm-wasm32.md) and `snek-ffi`'s `Api` types, with no `mir2js` dual default.
- **Proven vs tested & checks:**
  - **Proven** by Rattle: the crates' 64-bit MIR contracts. **Tested only:** 32-bit `wasm32` lowering, `WasmBuffer` linear-memory marshaling, `[Symbol.dispose]()` freeing, and pure-JS vs `/wasm` equivalence.
  - Verify `tsc --strict` confirms `wasm.ts` shares the crate's scalar/record/branded-integer/disposal types with `index.ts` while statically requiring explicit `WasmBuffer` handles (never silently accepting raw `Uint8Array` for linear-memory copies).
  - Run differential parity across Rattle's interpreter, sync pure-JS default (`comb`), and `/wasm` (dual `comb` + WASM-only `h264_transform`, plus `flate` if ported to `[js]` or packaged WASM-only) in Node, Bun, and headless Chromium, including repeated calls reusing one `WasmBuffer` across frames and across a `memory.grow` event.
  - Add unit and `tsc --strict` tests covering slice byte-length marshaling, rejecting raw `Uint8Array` where explicit copies are required, detached views after `memory.grow`, `[Symbol.dispose]()` linear-memory freeing, and scalar/record type agreement between `index.ts` and `wasm.ts`.
  - Measure and report in [`README.md`](/README.md): `mir2llvm` `.wasm` + `wasm.ts` gzipped size beside `mir2rs` WASM (14.6 kB gz for `comb`), and V8/Bun/Chromium latency (both one-shot with `copyIn`/`copyOut` and steady-state reused `WasmBuffer`) beside sync pure JS (4.7 µs vs ~0.86 µs on `comb`).

## Required

- [WebAssembly (wasm32) codec backend in mir2llvm](/quest/m13/llvm-wasm32.md) - supplies `mir2llvm --target wasm32`, `+simd128` lowering, bare traps, and freestanding runtime
- [Unified Api TypeScript surface, Symbol.dispose, and layout-erased Vec](/quest/m14/mir2js/unified-api-and-js-std.md) - defines the shared `snek js` `Api` package layout and gates `mir2js` packaging behind the web-backend pick

## Related

- [Compile MoQ's proven cores to TypeScript](/quest/m14/mir2js-collections-and-moq.md) - pure-TS protocol cores that stay synchronous with no WebAssembly
- [Scalarized stdlib byte scans and fast 64-bit arithmetic in mir2js](/quest/m14/mir2js/simd-and-wide-ops.md) - pure-JS path for byte scans

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
