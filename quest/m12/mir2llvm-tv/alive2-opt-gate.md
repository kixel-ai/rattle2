# [M] Validate mir2llvm opt -O3 passes with Alive2

## Goal

Run Alive2 (`alive-tv`) automatically in `just ci` on `mir2llvm`'s `-O0` vs. `opt -O3` LLVM IR (both sides carrying `mir2llvm`'s emitted facts) across validated crates so LLVM's `opt -O3` optimization passes are formally checked for refinement within a stated loop unroll bound, leaving UB-fact soundness (`nuw`, `nsw`, `exact`, `!range`, `noalias`) to `mir-ir-bisim.md`.

## Plan

Decided 2026-12-24: ✅ validate `mir2llvm`'s `opt -O3` optimization passes with Alive2 (`alive-tv`) as the optimizer half of replacing `wasm2lean` (rejected: keeping `wasm2lean` on `mir2rs`+`rustc`; relying on replay/planted-bug tests alone).

- **Nix devShell (`devShells.tv` in [`flake.nix`](/flake.nix)):**
  - Note: `nixpkgs#alive2` is currently `21.0` while `devShells.llvm` pins `llvmPackages_23` (matching `rustc`'s LLVM). Override or build Alive2 against `llvmPackages_23` (or verify IR syntax/bitcode compatibility and pin the matching Alive2 commit) alongside `pkgs.z3`, so `alive-tv` parses `mir2llvm`'s exact LLVM 23 `.ll` output without version skew.
  - Keep `devShells.tv` separate from the default shell (like `devShells.llvm` and `devShells.nightly`) so normal Rust edits pay no closure cost.
- **Validation runner (in [`mir2llvm/`](/mir2llvm) or `just llvm-tv`):**
  - Emit pre-opt (`-O0`, with `mir2llvm`'s facts enabled) as `src` and post-opt (`opt -O3`, from that same IR) as `tgt` for `spike`, `varint`, `boundary`, `h264_transform`, `wire_simd`, `moq_auth`, `kuic_wire`, `moq_wire`, and `moq_track` (excluding functions whose constructs Alive2 itself doesn't support, listed explicitly by reason in a checked coverage manifest — never silently skipped!).
  - Run `alive-tv` with explicit, documented SMT timeout and loop-unroll bounds (`--src-unroll` / `--tgt-unroll`); fail loud on any refinement counterexample or unexpected regression in the validated function set.
  - Why both sides carry the same facts: `nuw`/`nsw`/`!range` are extra UB assumptions justified by Rattle's MIR `.strict` semantics (not refinements of unannotated wrapping LLVM IR), so comparing fact-free `-O0` against fact-annotated `-O3` would reject valid `mir2llvm` code. `mir-ir-bisim.md` validates that every emitted fact follows from MIR; `alive-tv` validates that LLVM's `-O3` passes refine the annotated `-O0` IR.
- **Negative controls (must fail loudly in CI):**
  - Plant an unsound optimization transform on the post-`-O3` IR (e.g., flipping a comparison, dropping a guard, or introducing an unsound `nuw`/poison narrowing between `-O0` and `-O3`) and confirm `alive-tv` rejects every planted miscompilation on real translated functions.
- **CI integration & documentation:**
  - Add a path-scoped cached gate `[tests.mir2llvm-alive2]` in [`quest.toml`](/quest.toml) watching `mir2llvm/`, `rattle-ir/`, `flake.*`, and the validated crates' `mir/` hashes.
  - Document in [`README.md`](/README.md) exact per-crate Alive2 coverage, loop-unroll and timeout bounds (noting loops are only checked up to the unroll bound), and trust base (`alive-tv`, Z3, pre-opt IR, `llc`).

## Related

- [Delete wasm2lean and fix README provenance](/quest/m12/delete-wasm2lean.md) - retires the unshipped `wasm2lean` proofs
- [SMT translation validation for mir2llvm MIR to LLVM IR](/quest/m12/mir2llvm-tv/mir-ir-bisim.md) - validates `MIR → -O0 LLVM IR` lowering and emitted UB-fact soundness
