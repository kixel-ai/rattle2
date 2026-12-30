# [M] Auto-derive and verify quest.toml gate paths mechanically

## Goal

Replace the 2,017 lines of hand-maintained `paths = [...]` globs in [`quest.toml`](/quest.toml) with a deterministic generator + fail-closed `--check` verifier derived from `Cargo.toml` workspace dependencies, `snek list` Rattle crate closures, `ffi/library.toml`, and `snek`'s bundled inputs, retiring the partial [`[setup.ffi-paths]`](/quest.toml) workaround and eliminating silent gate-skip risk and PR merge conflicts.

Non-goals: changing `quest`'s own task-cache hashing rules, disabling task-level caching, or widening gate blast radius by collapsing unrelated tasks into `paths = ["**"]`.

## Plan

Decided 2026-12-29 (maintainer, `/quest-plan` vision/agents audit):
- ✅ Generate and check `quest.toml` `paths` mechanically from workspace and Rattle dependency graphs rather than maintaining 2,017 lines of hand-edited globs (rejected: keeping hand-maintained `paths` lists with partial `[setup.ffi-paths]` checks).

Verified baseline on `main`:
- [`quest.toml`](/quest.toml) has 32 `[tests.*]` tasks and 2,017 lines, mostly duplicated `paths = [...]` blocks repeating `snek`'s ~30 bundled `rattle/*` paths and per-crate `rattle/*/src/**` closures.
- `[setup.ffi-paths]` only checks `snek ffi`/`c`/`js` invocations at runtime and does not cover `clippy`, `tools`, `crates`, `mir2llvm`, `mir2llvm-tv`, `prove`, or `plans`.

Implementation steps:

1. **Build deterministic path-graph generator (`snek` helper or `scripts/quest_paths.py`):**
   - Compute exact `paths` per `[tests.*]` and `[setup.*]` entry from:
     - `cargo metadata --no-deps --format-version 1` for Rust crate transitive dependencies and manifests.
     - `snek list` (or shared `snek-manifest` graph) for Rattle crate transitive `src/**` / `mir/**` / `snek.toml` closures and `ffi/library.toml` members.
     - A single canonical list of `snek`-bundled inputs (matching [`snek/src/bundle.rs`](/snek/src/bundle.rs)) and task-specific non-code fixtures (Nix shells, test scripts, `mir2llvm/tests/**`, `mir2llvm-tv/coverage.toml`, `parity/**`).
   - Keep task definitions (commands, `after`, `phase`, `cache`, explicit extra fixtures) in a small declarative source (or annotated sections in `quest.toml`) and regenerate sorted, deduplicated `paths = [...]` deterministically.
2. **Wire fast `--check` gate and `just fix` / `just quest-paths`:**
   - Add a `phase = "fast"` gate check in [`quest.toml`](/quest.toml) failing closed whenever `quest.toml`'s `paths` drift from the derived dependency graph.
   - Retire `[setup.ffi-paths]` once the static generator strictly subsumes its `ffi`/`c`/`js` path coverage (verify with a negative control removing a `rattle/` dependency glob and confirming the checker fails).
3. **Verification (proven vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged.
   - **Tested only:** Verify generated `paths` are a superset of every file read by each gate task (no regressions in `just ci`), run negative controls for missing Cargo/Rattle/FFI dependencies, and run `just ci`.

## Hosts

- linux - runs `quest.toml` path derivation, negative controls, and `just ci`
