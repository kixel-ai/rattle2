# [S] Fail closed on LLVM 23 wasm32 +simd128 8/16-bit vector lshr miscompilation

## Goal

Guard [`mir2llvm`](/mir2llvm) fail-closed against LLVM 23's `wasm32 +simd128` miscompilation of variable-amount `lshr` on 8-bit and 16-bit SIMD lanes via a one-time cached `llc` probe, add targeted differential tests across both `mir2llvm` and `mir2rs` (`wasm32-wasip1 -Ctarget-feature=+simd128`), coordinate explicitly with `mir2llvm-fuzz` ([PR `#863`](https://github.com/kixel-ai/snek/pull/863)), and prepare the minimal upstream LLVM bug report text for the user to submit without taking on a 4-platform LLVM fork.

Non-goals: patching and rebuilding LLVM across all 4 release platforms while zero shipped packages enable `wasm32 +simd128` (revisit only if a shipping consumer pulls `wasm32 +simd128` before LLVM 23.1.x fixes it), relying on fragile MIR-level refusal or IR widening (which LLVM `opt` can fold back or synthesize from scalar code), or posting upstream to `llvm/llvm-project` autonomously.

## Plan

Decided 2026-12-31 (orchestrator, `/quest-import` for [`#873`](https://github.com/kixel-ai/snek/issues/873)):
- ✅ Refuse `Wasm32Feature::Simd128` fail-closed whenever the active `llc` fails a one-time cached probe of the 6-line IR reproducer (sound even against LLVM's auto-vectorizer synthesizing `<N x i8|i16>` variable `lshr` from scalar code, protects `PATH` LLVM and prebuilt Windows bundles alike, and avoids carrying a 4-platform LLVM patch while zero shipped packages enable `wasm32 +simd128`), test `mir2rs` on `wasm32-wasip1 -Ctarget-feature=+simd128`, and prepare the upstream LLVM bug report text for the user to file (rejected: carrying a 4-platform LLVM patch before any shipping consumer enables `wasm32 +simd128`; fragile MIR-level `lshr` refusal or IR widening that `opt` can undo).

Verified baseline on `main`:
- LLVM 23.1.6's `llc` (`-O0` and `-O3` with `-mattr=+simd128`) miscompiles variable-amount `lshr` on `<4 x i8>`, `<8 x i8>`, `<16 x i8>`, `<4 x i16>`, and `<8 x i16>` when the shifted operand lanes are known as scalars (constants, splat, or inserted elements), emitting sign-extended `i32.const -128` into `i32.shr_u` (`0x80 >> 1 == 0xc0` instead of `0x40`).
- [`mir2llvm/src/code.rs#L605-L624`](/mir2llvm/src/code.rs#L605-L624) emits standard LLVM `lshr`; `mir2llvm-tv` pre-`opt` validation passes because the IR is valid and the bug is in `llc` (tested-only tier).
- No shipped web package enables `simd128` ([`snek/src/js.rs#L88`](/snek/src/js.rs#L88) passes `Features::default()`), but [`mir2llvm/src/options.rs#L69-L79`](/mir2llvm/src/options.rs#L69-L79), [`#L225-L227`](/mir2llvm/src/options.rs#L225-L227), [`mir2llvm/src/processor.rs#L199-L203`](/mir2llvm/src/processor.rs#L199-L203), and [`mir2llvm/src/web/package.rs#L71-L95`](/mir2llvm/src/web/package.rs#L71-L95), [`#L127-L141`](/mir2llvm/src/web/package.rs#L127-L141), [`#L213-L236`](/mir2llvm/src/web/package.rs#L213-L236) expose `Wasm32Feature::Simd128`.
- [`snek/src/tools_bundle.rs#L51-L59`](/snek/src/tools_bundle.rs#L51-L59) uses `PATH` LLVM when present or fetches the bundle built by [`snek/tools-bundle/bundle.py#L21`](/snek/tools-bundle/bundle.py#L21), [`#L30-L33`](/snek/tools-bundle/bundle.py#L30-L33), [`#L190-L195`](/snek/tools-bundle/bundle.py#L190-L195) (LLVM 23.1.7, prebuilt binary on Windows).
- [`snek/src/testing/targets.rs#L356`](/snek/src/testing/targets.rs#L356) runs `mir2rs` tests on `wasm32-wasip1 -Ctarget-feature=+simd128` using `rustc`'s own bundled LLVM, whose exposure to this bug is currently untested.

Implementation steps:

1. **Add a one-time cached `llc` probe guarding `Wasm32Feature::Simd128` fail-closed (using only bundled `llc`):**
   - In [`mir2llvm/src/web/package.rs`](/mir2llvm/src/web/package.rs) (and any `mir2llvm` entry point that compiles `wasm32` with `Wasm32Feature::Simd128`, including `compile()` / `Package::new()`), run a one-time per-process (keyed by resolved `llc` path / version) probe whenever `features.has(Wasm32Feature::Simd128)` is requested:
     - Put **all five** affected vector types (`<4 x i8>`, `<8 x i8>`, `<16 x i8>`, `<4 x i16>`, `<8 x i16>`) in one minimal probe IR module (`splat (i8 -128)` / `splat (i16 -32768)` logically right-shifted by `and %by, splat (7|15)`) so the guard only lifts once LLVM fixes every affected width (never lifting early on a partial 8-bit-only fix).
     - Invoke **only** bundled `llc` (`llc -O3 -mattr=+simd128 -filetype=asm` and `-O0`, zero dependency on `wasmtime` or `llvm-objdump`, which [`snek/tools-bundle/bundle.py`](/snek/tools-bundle/bundle.py) does not ship) and inspect the emitted wasm assembly text directly in Rust, failing closed whenever any function feeds an unmasked negative constant (`i32.const -128` / `i32.const -32768`) into `i32.shr_u` or fails to compile cleanly.
     - Return an actionable error naming the LLVM `wasm32 +simd128` 8/16-bit `lshr` miscompilation and `#873`. Once an upstream LLVM 23.1.x release fixes `llc` for all five widths, the probe passes automatically without code churn.
   - Verify non-`simd128` `wasm32` builds never pay probe overhead or fail.

2. **Add differential tests for `mir2llvm` AND explicitly test `mir2rs` on `wasm32-wasip1 +simd128`:**
   - Add targeted unit/differential tests covering `<4 x i8>`, `<8 x i8>`, `<16 x i8>`, `<4 x i16>`, and `<8 x i16>` variable `lshr` (with constant, splat, and inserted-element shifted operands, plus `ashr` and `shl` controls):
     - Confirm `mir2llvm` refuses `Wasm32Feature::Simd128` fail-closed on the affected LLVM 23 `llc` (negative control), and that if run against a fixed `llc`, the differential test validates exact agreement against scalar `wasm32` and Rattle's interpreter.
   - Explicitly run the same `<4 x i8>`, `<8 x i8>`, `<16 x i8>`, `<4 x i16>`, `<8 x i16>` variable `lshr` cases through `mir2rs` on `wasm32-wasip1 -Ctarget-feature=+simd128` (`snek/src/testing/targets.rs#L356`) under `wasmtime` and compare against scalar `mir2rs` / interpreter:
     - Record exact `rustc` + LLVM version and result. If `mir2rs` is also miscompiled by `rustc`'s LLVM, add a fail-closed guard or file a follow-up issue/quest immediately rather than leaving `wasm32 +simd128` `mir2rs` silently broken.

3. **Coordinate explicitly with `mir2llvm-fuzz` ([PR `#863`](https://github.com/kixel-ai/snek/pull/863)), docs, and `m21` SIMD tests:**
   - Ensure `mir2llvm-fuzz` does not silently skip `wasm32 +simd128` or mask the LLVM bug when the guard rejects `Wasm32Feature::Simd128`; surface the guard refusal explicitly (or gate `simd128` fuzz runs on the probe status with an explicit log/note referencing `#873`) so fuzzing automatically re-enables `wasm32 +simd128` once LLVM is fixed.
   - Update [`docs/mir2llvm.md`](/docs/mir2llvm.md) (`L564`) to note that `--features +simd128` is currently refused fail-closed on affected LLVM 23 releases due to `#873`.
   - Note for [`/quest/m21/lower-codec-simd-and-masked-ops.md`](/quest/m21/lower-codec-simd-and-masked-ops.md) that its `mir2llvm` `wasm32 +simd128` web parity tests stay gated on the `llc` probe / wait for a fixed LLVM 23.1.x (while scalar `wasm32`, `x86_64`, `aarch64`, and `mir2rs` tests proceed independently).

4. **Prepare the upstream LLVM bug report text (for user submission only):**
   - Include the ready-to-submit upstream LLVM issue text in the PR summary/comment (never post to `llvm/llvm-project` autonomously): exact 6-line IR reproducer, `llc -O0 -mattr=+simd128` and `llc -O3 -mattr=+simd128` output showing the unmasked sign-extended `i32.const -128` + `i32.shr_u`, affected vector types (`<4 x i8>`, `<8 x i8>`, `<16 x i8>`, `<4 x i16>`, `<8 x i16>`), unaffected controls (`ashr`, `shl`, non-`simd128`), and exact tested LLVM versions (23.1.5 / 23.1.6 / 23.1.7).

5. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged.
   - **SMT-validated (`mir2llvm-tv`):** pre-`opt` LLVM IR is already valid; this bug occurs downstream in `llc`.
   - **Tested only:** `llc` probe positive/negative tests, `mir2llvm` and `mir2rs` (`wasm32-wasip1 +simd128`) differential tests, `just llvm-web`, `just fuzz-mir`, and `just ci`.

## Closes

- [LLVM 23 miscompiles lshr of 8/16-bit SIMD lanes for wasm32 +simd128](https://github.com/kixel-ai/snek/issues/873)

## Related

- [Expand mir2llvm-fuzz coverage](https://github.com/kixel-ai/snek/pull/863) - discovered this bug; keep fuzzing coordination explicit so `wasm32 +simd128` is not silently skipped
- [Lower codec SIMD MIR ops and masked vector loads/stores in mir2llvm and mir2rs](/quest/m21/lower-codec-simd-and-masked-ops.md) - `mir2llvm` `wasm32 +simd128` parity tests stay gated on the `llc` probe until fixed LLVM 23.1.x ships

## Hosts

- linux
- x86_64 - tests the `llc` probe on LLVM 23, runs `mir2rs` `wasm32-wasip1 +simd128` differential check under `wasmtime`, and runs `just ci`
