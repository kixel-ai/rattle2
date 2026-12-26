# [M] Lower WasmGC enums to subtype structs and U53 crossings

## Goal

`mir2wasmgc` lowers multi-variant data enums to WasmGC `sub final` variant structs (replacing 34-value flat returns and shared-slot structs) and crosses `U53` values (`<= 2^53 - 1`) via `f64`/`i32` with zero `BigInt`, closing [#173](https://github.com/kixel-ai/rattle2/issues/173) by measuring the resulting `moq_wire` lite-07 bundle and splitting per-message player entrypoints only if it still exceeds 40 kB gzipped.

Non-goals: keeping `number | Limbs` (dropped in favor of `U53` + native `bigint`), or changing Rattle's MIR.

## Plan

Decided 2026-12-26 (from throwaway WasmGC spike):
- ✅ Lower multi-variant data enums to WasmGC `sub final` variant structs before adding per-message `moq_wire` splits, and add per-message player exports (`#173`) **only if** the post-filter, subtype-enum `moq_wire` lite-07 bundle still exceeds **40 kB gzipped** (spike baseline: test-harness exclusion dropped `moq_wire` from 280.6 kB to 71.5 kB gz, of which 18.1% of WAT lines were flat `Message` enum marshaling; 4-field `sub final` structs ran **3.2x faster on Chromium** [13.9 vs 44.8 ns], **6.6x faster on JSC/Bun** [43.2 vs 285.3 ns] at the boundary, and **17.5x faster on JSC internally** [0.20 vs 3.51 ns/iter]; hot-path framing alone is 2.2 kB gz). Rejected: splitting `moq_wire` before measuring subtype structs + harness filtering.
- ✅ Cross proven `U53` (`<= 2^53 - 1`) scalars via `f64`/`i32` (3.8–4.8 ns across V8 and JSC, 3–5x faster than `BigInt` on JSC) and general 64/128-bit integers via native `bigint`, matching [Node and React Native](/quest/m13/ffi-node-and-react-native.md).

Implementation:
- **WasmGC subtype-struct enums (`mir2wasmgc/src/{shape.rs,memory.rs,body.rs,emit.rs,describe.rs}`):**
  - Represent multi-variant data-carrying enums (and `Option<Box<T>>`-like nullable refs where applicable) as a base `(sub (struct (field $tag i32)))` with compact `(sub final $Base (struct ...))` variant structs, dispatching matches via `br_on_cast` / `ref.cast` instead of copying all shared slots across locals and multi-value returns.
  - Keep zero-field C-like enums as plain `i32` tags (no allocation).
- **`U53` zero-`BigInt` crossings (`mir2wasmgc/src/{host.rs,describe.rs}`, `mir2wasmgc/web.mjs`):**
  - For parameters/results whose `Repr::valid` proves `0 <= x <= 2^53 - 1`, emit `f64` (or `i32` for `<= 32` bits) at the WasmGC export shell with `i64.trunc_f64_u` / `f64.convert_i64_u`, avoiding `BigInt` allocations on hot JSC/V8 paths.
- **`#173` measurement & conditional split:**
  - Measure `moq_wire` lite-07 gzipped size (`wasm-opt -O3` and `-Oz`) and V8/JSC decode/encode speed after subtype-struct lowering.
  - If the lite-07 bundle is `<= 40 kB` gzipped, record the numbers in `README.md` and close `#173`; if `> 40 kB`, add additive per-message player entrypoints (`moq-lite-07` `setup`/`announce`/`subscribe`/`group`/`datagram`/`tracks`/`goaway`) without removing `messages::{read, write}`.
- **Verification (proven vs tested):**
  - **Proven:** only 64-bit Rattle MIR (and any added `moq_wire` wrapper functions if `#173` splits). **Tested only:** `mir2wasmgc` subtype-struct codegen, `U53` crossings, Binaryen `wasm-opt`, and Node/Bun/Chromium parity.
  - Run full `mir2wasmgc` interpreter-replay and random-program tests against `mir2rs` in Node, Bun, and headless Chromium, plus `just gc-bench` and `just ci`.

## Required

- [Eliminate silent WasmGC host-to-GC slice copies, strip test exports, and add WebCodecs RegionPool](/quest/m14/wasmgc-zero-copy-diagnostics.md) - strips test harnesses first so the 40 kB gzipped gate measures production exports

## Closes

- [moq_wire: one read and write for all messages can't be tree-shaken](https://github.com/kixel-ai/rattle2/issues/173)

## Related

- [Node and React Native by snek ffi](/quest/m13/ffi-node-and-react-native.md) - shares the `U53` + native `bigint` TypeScript surface

## Hosts

- linux - `mir2wasmgc` runs on `azure-arm`, `fedora`, or `desktop`; `x86_64` Linux only if `#173` adds new `.rt` wrappers in `moq_wire`
- macos - `mini`, for JS engine checks
