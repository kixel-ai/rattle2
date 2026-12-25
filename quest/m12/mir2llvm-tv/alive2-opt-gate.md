# [M] Validate mir2llvm opt -O3 passes with Alive2

## Goal

Run Alive2 (`alive-tv`) automatically in `just ci` on `mir2llvm`'s `-O0` vs. `opt -O3` LLVM IR across validated crates so every LLVM optimization pass and emitted UB fact (`nuw`, `nsw`, `!range`, `!nonnull`, `llvm.assume`) is formally checked for refinement, catching planted UB-fact bugs that runtime replay tests miss.

## Plan

Decided 2026-12-24: ✅ validate `mir2llvm`'s `opt -O3` optimization passes with Alive2 (`alive-tv`) as half of replacing `wasm2lean` (rejected: keeping `wasm2lean` on `mir2rs`+`rustc`; relying on replay/planted-bug tests alone).

- **Nix devShell (`devShells.tv` in [`flake.nix`](/flake.nix)):**
  - Note: `nixpkgs#alive2` is currently `21.0` while `devShells.llvm` pins `llvmPackages_23` (matching `rustc`'s LLVM). Override or build Alive2 against `llvmPackages_23` (or verify IR syntax/bitcode compatibility and pin the matching Alive2 commit) alongside `pkgs.z3`, so `alive-tv` parses `mir2llvm`'s exact LLVM 23 `.ll` output without version skew.
  - Keep `devShells.tv` separate from the default shell (like `devShells.llvm` and `devShells.nightly`) so normal Rust edits pay no closure cost.
- **Validation runner (in [`mir2llvm/`](/mir2llvm) or `just llvm-tv`):**
  - Emit pre-opt (`-O0`, with all `mir2llvm` facts enabled) and post-opt (`opt -O3`) `.ll` modules for `spike`, `varint`, `boundary`, `h264_transform`, `wire_simd`, `moq_auth`, `kuic_wire`, `moq_wire`, and `moq_track` (excluding functions whose constructs Alive2 itself doesn't support, listed explicitly by reason in a checked coverage manifest — never silently skipped!).
  - Run `alive-tv` with bounded SMT timeouts and deterministic flags; fail loud on any unsound refinement counterexample or unexpected regression in the validated function set.
  - Note: Alive2 checks `-O0 → -O3` refinement; any UB flag (`nuw`/`nsw`/`!range`/`noalias`) that causes `-O3` to drop behavior that `-O0` without the flag had is caught by running `-O0` **without** facts as src against `-O3` **with** facts as tgt (plus `-O0` with facts vs `-O3` with facts).
- **Negative controls (must fail loudly in CI):**
  - Reuse `mir2llvm`'s planted UB-fact mistakes ([`README.md`](/README.md#straight-to-llvm)): `nsw` on a wrapping op, `exact` on division, `!range` missing the last tag, and `noalias` on equal pointers (which runtime replay tests on real crates cannot see). Confirm Alive2 rejects every single one on real translated functions.
- **CI integration & documentation:**
  - Add a path-scoped cached gate `[tests.mir2llvm-alive2]` in [`quest.toml`](/quest.toml) watching `mir2llvm/`, `rattle-ir/`, `flake.*`, and the validated crates' `mir/` hashes.
  - Document in [`README.md`](/README.md) exact per-crate Alive2 coverage, timeout bounds, and trust base (`alive-tv`, Z3, pre-opt IR, `llc`).

## Related

- [Delete wasm2lean and fix README provenance](/quest/m12/delete-wasm2lean.md) - retires the unshipped `wasm2lean` proofs
- [SMT translation validation for mir2llvm MIR to LLVM IR](/quest/m12/mir2llvm-tv/mir-ir-bisim.md) - validates the upstream `MIR → -O0 LLVM IR` half
