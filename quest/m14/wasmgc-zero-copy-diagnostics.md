# [M] Eliminate silent WasmGC host-to-GC slice copies, strip test exports, and add WebCodecs RegionPool

## Goal

`snek js` excludes `[rs].interpreted` test harnesses by default, reports or refuses silent host→GC slice copies (`mir2wasmgc/src/host.rs`), removes the hot-path ingress copies on `qmux::edge::Endpoint::handle_record` and `moq_wire::messages::read`, and ships a growth-safe `RegionPool` helper for `WebTransport` ↔ `WebCodecs` framing.

Non-goals: changing Rattle's MIR or compiler, or moving pure-Wasm DSP codecs (`kodecs-aac`) off `mir2rs` linear `wasm32 + simd128`.

## Plan

Decided 2026-12-26 (from throwaway WasmGC spike):
- ✅ Exclude `[rs].interpreted` test harnesses from `snek js` production exports by default (spike measured `moq_wire` dropping from 280.6 kB to 71.5 kB gzipped at `-O3` just by excluding `cases::*` / `*_cases` harnesses, while keeping an explicit `--include-tests` flag for interpreter replay tests).
- ✅ Make silent 20x host→GC slice copies (`Lead::Elements` in hybrid `host.rs::shell`) loud via `snek js --copy-report` and opt-in `--fail-on-copy` (or per-crate allowlist for small intentional text/control inputs), so hot media/network paths can never regress silently into byte-by-byte GC array copies (rejected: silent runtime fallback copies).

Implementation:
- **Test-harness export filtering (`mir2wasmgc/src/config.rs`, `snek/src/js.rs`):** exclude `[rs].interpreted` (and test-only `cases::*` entries where `[js]` is omitted) from production `snek js` packages unless `--include-tests` is passed, while keeping `mir2wasmgc` replay tests exercising all recorded cases.
- **Copy diagnostics & hot-path fixes (`mir2wasmgc/src/host.rs`, `rattle/qmux`, `rattle/moq_wire`):**
  - Emit structured `--copy-report` entries for every export parameter hitting `(Lead::Elements(_), true)` in `host.rs::shell`, with `--fail-on-copy` support.
  - Eliminate the pointer-unification causes forcing GC copies on hot-path network ingress exports found by the spike census: `qmux::edge::Endpoint::handle_record` and `moq_wire::messages::read` (keep small-input auth/json/rbsp copies explicitly allowlisted or separated where needed).
- **WebCodecs/WebTransport `RegionPool` (`mir2wasmgc/web.mjs` / typed wrapper):**
  - Provide a tiny growth-safe `RegionPool` / scratch allocator over reserved linear-memory regions so browser media loops (`EncodedVideoChunk.copyTo(region.bytes)` / `ReadableStream` → `new EncodedVideoChunk`) reuse linear memory without allocating per frame or holding stale `Uint8Array` views across `memory.grow()`.
- **Verification (proven vs tested):**
  - **Proven:** only 64-bit Rattle MIR of any touched Rattle crates. **Tested only:** `mir2wasmgc` copy diagnostics, zero-copy hot-path lowering, `RegionPool`, and Chromium/Node/Bun parity.
  - Add regression tests verifying `--fail-on-copy` rejects a mixed-memory `&[u8]` export, verifying `qmux::edge::Endpoint::handle_record` and `moq_wire::messages::read` emit zero host→GC copies, and running `just gc-bench web` + `just ci`.

## Required

- [Straight to WebAssembly GC](/README.md#straight-to-webassembly-gc) - the completed web report whose typed `snek js` wrapper `RegionPool` and default export filtering extend

## Related

- [Lower WasmGC enums to subtype structs and U53 crossings](/quest/m14/wasmgc-subtype-enums.md) - follow-up size and speed optimization on the filtered web bundle
- [Graduate qmux from rattle2 as native Rattle](https://github.com/moq-dev/moq/issues/14294) - depends on zero-copy `qmux::edge::Endpoint::handle_record`

## Hosts

- linux - `mir2wasmgc` runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`; any `.rt` edit for `qmux`/`moq_wire` proves on `x86_64` Linux
- macos - `mini`, for JS engine checks
