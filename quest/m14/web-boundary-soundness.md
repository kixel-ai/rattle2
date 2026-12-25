# [S] Close mir2js aliasing/RattleString mutation and mir2wasmgc/glue.mjs overflow bugs

## Goal

Enforce `&mut` borrow exclusivity across JavaScript calls and prevent mutable typed-array views into `RattleString` buffers in `mir2js`, and fix the signed 32-bit 2 GiB overflow and `memory.grow`-failure pointer corruption in `mir2wasmgc/glue.mjs` so both candidate web backends uphold Rattle's memory and UTF-8 invariants.

Non-goals: picking between `mir2wasmgc` and `mir2js` (owned by [`mir2js-collections-and-moq.md`](/quest/m14/mir2js-collections-and-moq.md)) or changing `mir2js`'s internal typed-memory IR.

## Plan

Culprit PRs: [PR #328](https://github.com/kixel-ai/rattle2/pull/328) (`mir2js`), [PR #314](https://github.com/kixel-ai/rattle2/pull/314) (`mir2wasmgc/glue.mjs`).

Decided 2026-12-25: ✅ fix both `mir2js` and `mir2wasmgc/glue.mjs` now so whichever web backend wins the `m14` maintainer pick starts sound (rejected: deferring behind the `m14` web-backend pick; fixing only `mir2wasmgc`).

- **Enforce `&mut` exclusivity in [`mir2js/src/shell.rs`](/mir2js/src/shell.rs):**
  - Track mutability on `Piece::Lent` parameters; whenever an exported wrapper accepts at least one `&mut` borrow and two or more borrowed `Place` parameters, emit runtime exclusivity checks rejecting aliased handles (same backing `header` / overlapping place) before entering MIR code.
  - Add JS tests calling exported `(&mut Vec<u8>, &mut Vec<u8>)` and `(&Vec<u8>, &mut Vec<u8>)` functions with the same handle and verifying they throw deterministically instead of corrupting bounds/memory.
- **Protect `RattleString` UTF-8 invariant in [`mir2js/runtime/rs/values.ts`](/mir2js/runtime/rs/values.ts):**
  - Restrict `viewTyped` at both the TypeScript type level (do not accept `RattleString`/`RattleStringRef`/`RattleStringRefMut`) and runtime (`if (vec instanceof RattleStringRef) fail(...)`, covering `RattleString`, `RattleStringRefMut`, and `RattleStringRef`) so callers must copy (`toTyped`) rather than mutating a string's backing buffer into invalid UTF-8; factor an internal read-only helper for `toTyped`/`toString` (which currently call `viewTyped`).
  - Align the doc comment on `withoutNan` (`values.ts:118`) with Rattle's `Floats.antt` (Rattle `float` values may contain NaN; strict float operations require non-NaN).
  - Add a test confirming `viewTyped(Uint8Array, rattleStr)` and `viewTyped(Uint8Array, rattleStrRef)` fail while `toTyped` / `toString` still work.
- **Fix [`mir2wasmgc/glue.mjs`](/mir2wasmgc/glue.mjs) `Lender::lend`:**
  - Compute `const next = ((at + bytes.byteLength + 15) & ~15) >>> 0;` with an explicit range check (`at + bytes.byteLength > 0xffff_fff0 || next < at`) throwing `RangeError` before mutating state.
  - Run `this.memory.grow(...)` and `new Uint8Array(this.memory.buffer).set(bytes, at)` *before* committing `this.next = next` so an OOM `RangeError` leaves `this.next` intact.
  - Add unit tests in `mir2wasmgc` verifying `Lender` preserves `this.next` after a failed `memory.grow` and handles addresses `>= 2 GiB` / rejects `> 4 GiB` cleanly.
- **Proven vs tested & verification:**
  - **Proven:** only input Rattle MIR. **Tested only:** `mir2js`, `mir2wasmgc`, their TS/JS runtimes, and V8/JSC engines.
  - Run `cargo test -p mir2js -p mir2wasmgc` and the JS/WasmGC checks in `just ci`.

## Related

- [Wrap and verify MoQ's proven cores for the web](/quest/m14/mir2js-collections-and-moq.md) - web-backend pick and final `moq/js` parity

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
