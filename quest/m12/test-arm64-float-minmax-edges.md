# [S] Add differential tests and mir2llvm-tv modeling for ARM64 float min/max edge cases

## Goal

Add deterministic bit-exact differential tests (`mir2llvm` at `-O0` and `-O3` against Rattle's interpreter, covering scalar `f32`/`f64` and SIMD vectors across `aarch64`, `x86-64`, and `wasm32`) for `Binary::Min`, `Binary::Max`, `Binary::Minimum`, and `Binary::Maximum` on `(+0.0, -0.0)`, `(-0.0, +0.0)`, quiet NaNs, and signaling NaNs (`0x7f80_0001` / `0x7ff0_0000_0000_0001`), add signaling-NaN seeds to [`mir2llvm-fuzz/src/mir.rs`](/mir2llvm-fuzz/src/mir.rs#L741-L764), model `Binary::Minimum`/`Maximum` in [`mir2llvm-tv/src/source.rs`](/mir2llvm-tv/src/source.rs#L1031-L1054) with negative controls, and fix any ARM64 LLVM `-O3` lowering divergence uncovered.

Non-goals: rewriting `mir2llvm/src/code.rs` speculatively if ARM64 `-O3` already matches Rattle's interpreter bit-for-bit, copying external code verbatim (treat `xymoxy/rattle` (Apache-2.0) strictly as a test-design reference and verify exact bit patterns against Rattle's own interpreter), or claiming LLVM `-O3` backend codegen is SMT-validated (`mir2llvm-tv` covers pre-`opt` LLVM IR only).

## Plan

Decided 2026-12-31 (orchestrator triage, `/quest-import` for [`#841`](https://github.com/kixel-ai/snek/issues/841)):
- ✅ Add bit-exact differential tests (scalar + SIMD, `-O0` and `-O3`, `aarch64`/`x86-64`/`wasm32`) against Rattle's interpreter, add `sNaN` seeds to `mir2llvm-fuzz`, and model `Binary::Minimum`/`Maximum` in `mir2llvm-tv` with negative controls, touching `mir2llvm/src/code.rs` only if ARM64 `-O3` actually diverges from the interpreter (rejected: treating closed `#788` — which covered `mir2rs`/`mir2rs-rt` SIMD only — as covering `mir2llvm` ARM64 execution; patching `mir2llvm/src/code.rs` before measuring real ARM64 `-O3` behavior).

Verified baseline on `main`:
- Closed `#788` covered `mir2rs`/`mir2rs-rt` SIMD only, leaving `mir2llvm` ARM64 `-O3` execution of `Binary::Min`/`Max`/`Minimum`/`Maximum` on signed zeros and signaling NaNs untested natively.
- [`mir2llvm/src/code.rs#L948-L956`](/mir2llvm/src/code.rs#L948-L956) lowers `Binary::Min | Binary::Max` via `is_nan` + `fcmp ogt`/`olt` + `or` + `select` (matching [`mir2llvm-tv/src/source.rs#L1039-L1049`](/mir2llvm-tv/src/source.rs#L1039-L1049) and [`mir2rs-rt/src/rt.rs#L518-L527`](/mir2rs-rt/src/rt.rs#L518-L527): non-NaN wins, first operand wins on `±0.0` ties).
- [`mir2llvm/src/code.rs#L958-L966`](/mir2llvm/src/code.rs#L958-L966) lowers `Binary::Minimum | Binary::Maximum` via `@llvm.minimum`/`@llvm.maximum` + `Unary::Canonical`, which is not yet modeled in `mir_float_binary` ([`mir2llvm-tv/src/source.rs#L1031-L1054`](/mir2llvm-tv/src/source.rs#L1031-L1054)).
- [`mir2llvm-fuzz/src/mir.rs#L741-L764`](/mir2llvm-fuzz/src/mir.rs#L741-L764) (`edges32`/`edges64`) includes `±0.0`, `±Inf`, and quiet NaN (`0x7fc0_0000` / `0x7ff8_0000_0000_0000`), but omits signaling NaNs (`0x7f80_0001` / `0x7ff0_0000_0000_0001`).

Implementation steps:

1. **Add deterministic bit-exact differential tests against Rattle's interpreter:**
   - Add scalar `f32`/`f64` and SIMD vector tests comparing `mir2llvm` at `-O0` and `-O3` bit-for-bit against Rattle's interpreter across `aarch64`, `x86-64`, and `wasm32` for `Binary::Min`, `Binary::Max`, `Binary::Minimum`, and `Binary::Maximum` on `(+0.0, -0.0)`, `(-0.0, +0.0)`, quiet NaNs, signaling NaNs (`0x7f80_0001` / `0x7ff0_0000_0000_0001`, both operand orders and NaN+NaN pairs), and finite/infinity pairs.
   - Verify exact expected bit patterns directly against Rattle's interpreter (never assuming third-party semantics without interpreter confirmation).
   - Keep [`mir2llvm/src/code.rs`](/mir2llvm/src/code.rs) untouched unless native ARM64 `-O3` execution diverges from Rattle's interpreter; if a divergence is uncovered (e.g. LLVM AArch64 `fminnm`/`fmaxnm` folding violating signed-zero or NaN semantics), fix it cleanly and prove the fix with the new regression test.

2. **Add `sNaN` seeds to `mir2llvm-fuzz`:**
   - Add signaling NaN bit patterns (`0x7f80_0001` to `edges32`, `0x7ff0_0000_0000_0001` to `edges64`) in [`mir2llvm-fuzz/src/mir.rs#L741-L764`](/mir2llvm-fuzz/src/mir.rs#L741-L764) and run `just fuzz-mir` to confirm clean differential execution.

3. **Model `Binary::Minimum` / `Binary::Maximum` in `mir2llvm-tv` with negative controls:**
   - Extend `mir_float_binary` in [`mir2llvm-tv/src/source.rs#L1031-L1054`](/mir2llvm-tv/src/source.rs#L1031-L1054) (and LLVM intrinsic decoding in `mir2llvm-tv` if needed) to model `Binary::Minimum` and `Binary::Maximum` plus `Unary::Canonical` accurately.
   - Add positive tests and negative controls (e.g. mutating `@llvm.minimum` to `@llvm.maximum`, swapping `Binary::Min` tie behavior, or dropping `Unary::Canonical`) confirming `mir2llvm-tv` rejects incorrect pre-`opt` IR.

4. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged.
   - **SMT-validated (pre-`opt` LLVM IR):** `mir2llvm-tv` covers `Binary::Min`, `Binary::Max`, `Binary::Minimum`, and `Binary::Maximum` pre-`opt` lowering with negative controls (`just tv --fast`).
   - **Tested only:** native `aarch64`, `x86-64`, and `wasm32` `-O0`/`-O3` runtime execution against Rattle's interpreter, `mir2llvm-fuzz` with `sNaN` seeds, and `just ci`.

## Related

- [`kixel-ai/snek#841`](https://github.com/kixel-ai/snek/issues/841) - split from issue `#841`
- [Spike mir2llvm wasm64 + Binaryen memory64-lowering vs shipped wasm32](/quest/m14/spike-wasm64-memory64-lowering.md) - sibling quest owning `Closes #841`

## Hosts

- linux
- aarch64 - verifies ARM64 LLVM -O3 float min/max codegen natively
- x86_64 - verifies x86-64 and wasm32 differential tests, `mir2llvm-tv`, and `just ci`
