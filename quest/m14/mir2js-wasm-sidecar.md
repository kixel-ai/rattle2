# [M] Dual JS and mir2llvm WASM sidecar packaging for DSP and codec crates

## Goal

Give compute, DSP, and codec Rattle crates (`comb`, `flate`, `h264_transform`, `opus_range`, and large-frame `rbsp`) dual packaging under `snek js`: a synchronous pure-TypeScript default entry point plus an explicit async `/wasm` subpath backed by a compact (~1–3 kB gz) `mir2llvm --target wasm32` `+simd128` kernel (zero `rustc`, zero Rust `std` panic/formatting bloat) sharing the exact same `Api` TypeScript types.

Non-goals: using WebAssembly for MoQ's protocol/control/auth/routing/cache cores (which stay pure sync TypeScript), re-introducing `rustc` or `rust2-wasm`, or proving Rattle's `core`/`alloc` for 32-bit `usize`.

## Plan

Decided 2026-12-25:
- ✅ Pair pure-TS protocol cores with optional `mir2llvm --target wasm32` (`Width::Bits32`, `+simd128`, bare `unreachable` trap on unchecked 32-bit `.strict` ops, zero `rustc`/Rust `std`) sidecars for DSP/codec crates behind the `snek js` API (rejected: deferring WASM sidecars out of `m14`; using `mir2rs` + `rustc` `wasm32` with ~14 kB Rust `std` panic overhead).
- ✅ Ship dual packaging for compute crates: sync pure-JS default + explicit async `/wasm` subpath sharing the identical TypeScript `Api` (rejected: WASM-only for DSP crates; async WASM-first default with runtime fallback).

- **Backend seam (`mir2llvm --target wasm32`):**
  - Consume `mir2llvm --target wasm32` (planned in [PR #288](https://github.com/kixel-ai/rattle2/pull/288)'s `quest/m13/llvm-wasm32.md` with `Width::Bits32`, `+simd128` default, bare `llvm.trap()` on `.strict` 32-bit `usize`/`isize` ops not proven safe, zero-allocator pure-slice runtime for `comb`/`h264_transform`/`rbsp`, and tiny freestanding allocator for `flate`). If that backend has not landed yet when this quest is claimed, land the minimal `Width::Bits32` + `wasm32` + `+simd128` target in `mir2llvm` first rather than duplicating a second Wasm compiler.
- **Dual TypeScript package emission in `snek js` (`mir2js` + `snek`):**
  - Add an opt-in `[js]` manifest setting (`wasm_sidecar = true`) for flat-buffer compute/codec crates (`comb`, `flate`, `h264_transform`, `opus_range`).
  - Emit:
    - `index.ts`: synchronous pure-JS default implementation (identical to every other `snek js` package; works with zero async startup, SSR, and strict CSP).
    - `kernel.wasm`: stripped `mir2llvm --target wasm32` `+simd128` binary.
    - `wasm.ts`: `export async function load(source?: WebAssembly.Module | Response | BufferSource | URL): Promise<Api>` (defaulting to `new URL("./kernel.wasm", import.meta.url)` for bundlers) exposing the exact same `Api` TypeScript interface over linear-memory `Uint8Array`/`Float32Array`/`Int16Array` slice marshaling, with copy costs documented on each method.
    - `package.json`: `"exports": { ".": "./index.ts", "./wasm": "./wasm.ts" }` with `"sideEffects": false`.
- **Proven vs tested & checks:**
  - **Proven** by Rattle: the crates' 64-bit MIR contracts. **Tested only:** 32-bit `wasm32` lowering, bare overflow traps, linear-memory JS marshaling, and pure-JS vs `/wasm` equivalence.
  - Verify `tsc --strict` confirms identical exported `Api` types between default `index.ts` and `wasm.ts` (`Awaited<ReturnType<typeof load>>`).
  - Run differential parity across Rattle's interpreter, sync pure-JS default, and `/wasm` sidecar on all recorded calls/inputs for `comb` and `flate` (plus `h264_transform` and `opus_range`) in Node, Bun, and headless Chromium.
  - Plant bugs (wrong slice byte-length marshal into linear memory, unchecked 32-bit `usize` wrap in `.wasm`, signature mismatch between JS and `/wasm`) and verify tests catch each one.
  - Measure and report in [`README.md`](/README.md): `mir2llvm` `.wasm` + JS loader gzipped size beside `mir2rs` WASM (14.6 kB gz for `comb`), and V8/Bun/Chromium latency beside sync pure JS (4.7 µs vs ~0.86 µs on `comb`).

## Required

- [Unified Api TypeScript surface, Symbol.dispose, and layout-erased Vec](/quest/m14/mir2js-unified-api-and-js-std.md) - defines the shared `Api` TypeScript interface implemented by both default JS and `/wasm`

## Related

- [Compile MoQ's proven cores to TypeScript](/quest/m14/mir2js-collections-and-moq.md) - pure-TS protocol cores that stay synchronous with no WebAssembly
- [Scalarized stdlib byte scans and fast 64-bit arithmetic in mir2js](/quest/m14/mir2js-simd-and-wide-ops.md) - pure-JS fallback path for byte scans

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
