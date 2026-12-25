# [M] Split rattle-ir into core, rattle-typed, and rattle-lower crates

## Goal

Eliminate `rattle-ir`'s 76-crate / 18-gate rebuild fan-out by splitting [`rattle-ir`](/rattle-ir) into three cycle-free workspace crates — `rattle-ir` (core MIR package, syntax, types, layout, arms, join, marks, and surface/written helpers), `rattle-typed` (`typed/*` pointer/flow analysis used only by `mir2js` and `mir2wasmgc`), and `rattle-lower` (`mono/*`, `export`, `binding`, and `lines` used by `mir2llvm`, `mir2js`, `snek-ffi`, and `snek`, with zero dependency on `rattle-typed`) — and scoping [`quest.toml`](/quest.toml) paths per crate so edits to web typed-memory analysis or lowering/ABI stop recompiling `mir2rs` (`-O3`) and all 57 `generated/*` build scripts.

Non-goals: changing any lowered IR, `ExportSchema`, `MonoProgram`, or `typed` semantics; migrating `mir2rs` onto `rattle-lower` (owned by [`mir2rs-on-rattle-ir`](/quest/m13/mir2rs-on-rattle-ir.md)); or altering `rattle-ir/fixtures` (owned by [`fixtures-drop-syn`](/quest/m9/dep-trim/fixtures-drop-syn.md)).

## Plan

Decided 2026-12-25:
- ✅ Split into three crates (`rattle-ir`, `rattle-typed`, `rattle-lower`) and move `typed::flow::operands` into `rattle-ir::syntax` and `typed::written` (`id_of`, `whole`, `check` — which already imports only core `interface`/`surface`/`syntax`/`types`) into `rattle-ir::written` so `rattle-lower` has zero dependency on `rattle-typed` (rejected: leaving `rattle-lower` depending on `rattle-typed`, which would re-couple `mir2rs` to web typed-memory edits after `m13/mir2rs-on-rattle-ir`; rejected: a fourth `rattle-lines` crate for a single small module; rejected: keeping `rattle-ir` monolithic).
- ✅ Keep `rattle-ir` crate name and module paths unchanged for core consumers (`mir2rs`, `rattle-fixtures`, and `generated/*`) so zero generated build scripts or external package readers churn, while keeping `mir2llvm-tv` in the `rattle-ir` + `rattle-lower` group because `mir2llvm-tv` depends on `mir2llvm` and validates `mir2llvm::translate`'s output.

Implementation:

- **Decouple `typed` from `mono`/`export` inside core `rattle-ir` ([`rattle-ir/src/syntax.rs`](/rattle-ir/src/syntax.rs), [`rattle-ir/src/typed/flow.rs`](/rattle-ir/src/typed/flow.rs), [`rattle-ir/src/typed/written.rs`](/rattle-ir/src/typed/written.rs), [`rattle-ir/src/lib.rs`](/rattle-ir/src/lib.rs)):**
  - Move `operands` (and its private `in_rvalue`/`in_place`/`in_vector`/`in_callee` helpers, which read only `syntax` AST types) from `rattle-ir/src/typed/flow.rs` into `rattle-ir/src/syntax.rs` (re-exporting in `rattle_typed::flow::operands` if convenient for internal callers).
  - Move `rattle-ir/src/typed/written.rs` (`id_of`, `whole`, `check`) into core `rattle-ir` as `rattle_ir::written` (it depends solely on `interface`, `surface`, `syntax`, and `types`).
  - Keep core `rattle-ir` exporting: `arms`, `interface`, `join`, `layout`, `marks`, `parse`, `pkg`, `proof`, `surface`, `syntax`, `types`, `words`, and `written`.
- **Extract `rattle-typed` and `rattle-lower` workspace crates ([`Cargo.toml`](/Cargo.toml), `rattle-typed/`, `rattle-lower/`):**
  - Create `rattle-typed` depending only on `rattle-ir` (`typed/{mod,facts,flow,fold,instead,vars}` and its unit/integration tests).
  - Create `rattle-lower` depending only on `rattle-ir` (`mono/*`, `export`, `binding`, `lines`, and their tests including `tests/export.rs` and `tests/lines.rs`).
  - Register both crates in root [`Cargo.toml`](/Cargo.toml) `[workspace] members`, `[workspace.dependencies]`, and `[profile.dev.package.*]` (matching `rattle-ir`'s dev optimization level as tuned by [`quest-paths-splits-and-loom`](/quest/m9/ci-speedup/quest-paths-splits-and-loom.md)).
  - Register `rattle-typed` and `rattle-lower` in [`snek/src/testing/targets.rs`](/snek/src/testing/targets.rs) `TOOLS` (or via `[package.metadata.snek]` if [`decouple-snek-and-flake-hotspots`](/quest/m9/dag-and-conflicts/decouple-snek-and-flake-hotspots.md) has already replaced `TOOLS`).
- **Update backend Cargo manifests and imports:**
  - `mir2rs` and `rattle-fixtures`: keep depending **only** on `rattle-ir` (verify with `cargo tree` that neither `rattle-typed` nor `rattle-lower` enters their dependency graphs).
  - `mir2wasmgc`: depend on `rattle-ir` + `rattle-typed` (no `rattle-lower`).
  - `mir2llvm`, `mir2llvm-tv` (transitively via `mir2llvm`), `snek-ffi`, `snek`: depend on `rattle-ir` + `rattle-lower` (no `rattle-typed`).
  - `mir2js`: depend on `rattle-ir` + `rattle-typed` + `rattle-lower`.
- **Scope [`quest.toml`](/quest.toml) paths per layer:**
  - `[tests.crates]`, `[tests.emit]`, `[tests.ffi]`: watch only `rattle-ir/**` (drop `rattle-typed/**` and `rattle-lower/**`).
  - `[tests.mir2wasmgc]`: watch `rattle-ir/**` and `rattle-typed/**` (no `rattle-lower/**`).
  - `[tests.mir2llvm]`, `[tests.mir2llvm-tv]`, `[tests.snek-ffi]`, `[tests.snek-ffi-c]`, `[tests.snek-ffi-libraries]`, `[tests.snek-ffi-python]`, `[tests.prove]`, `[tests.plans]` (or `[tests.plans]` + `[tests.plans-standing]` if split): watch `rattle-ir/**` and `rattle-lower/**` (no `rattle-typed/**`).
  - `[tests.mir2js]`: watch `rattle-ir/**`, `rattle-typed/**`, and `rattle-lower/**`.
  - `[tests.tools]`: add `-p rattle-typed -p rattle-lower` alongside `-p rattle-ir` and include both in `paths`.
  - If `[setup.snek]` already exists from [`cargo-lock-convoy-and-setup`](/quest/m9/ci-speedup/cargo-lock-convoy-and-setup.md), include `rattle-typed/**` and `rattle-lower/**` in `[setup.snek]` `inputs` (for `snek` + `mir2js` + `mir2llvm` + `snek-ffi`).
  - If `snek/build.rs`'s `SNEK_TRANSLATOR_DIGEST` already exists from [`packaging-and-rpkg-compat`](/quest/m9/consumer-seams/packaging-and-rpkg-compat.md), leave both `rattle-lower` and `rattle-typed` out of `SNEK_TRANSLATOR_DIGEST` (since `mir2rs` depends on neither until [`mir2rs-on-rattle-ir`](/quest/m13/mir2rs-on-rattle-ir.md)).
- **Verification (tested, not proven):**
  - Confirm `cargo tree -p mir2rs` contains neither `rattle-typed` nor `rattle-lower`, and `cargo tree -p rattle-lower` and `cargo tree -p mir2llvm-tv` do not contain `rattle-typed`.
  - Confirm via `quest test --explain-key` that touching a file in `rattle-typed/src/` invalidates only `tools`, `clippy`, `mir2js`, and `mir2wasmgc` (never `crates`, `emit`, `mir2llvm`, `mir2llvm-tv`, or `snek-ffi*`), and touching `rattle-lower/src/` still invalidates `mir2llvm` and `mir2llvm-tv` while never invalidating `crates`, `emit`, `ffi`, or `mir2wasmgc`.
  - Run `just ci`.

## Related

- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - later switches `mir2rs` onto `rattle-lower` while remaining isolated from `rattle-typed`
- [Break Cargo and snek-ffi lock convoys with prebuilt snek setup and per-task target dirs](/quest/m9/ci-speedup/cargo-lock-convoy-and-setup.md) - shares `[setup.snek]` input list in `quest.toml`
- [Harden crates.io materialization, translator cache keys, and rpkg metadata envelope](/quest/m9/consumer-seams/packaging-and-rpkg-compat.md) - keeps `SNEK_TRANSLATOR_DIGEST` scoped strictly to `mir2rs`'s dependencies (`rattle-lower` joins only in `mir2rs-on-rattle-ir`)
- [Decouple snek registries, backend builds, and flake.nix modules](/quest/m9/dag-and-conflicts/decouple-snek-and-flake-hotspots.md) - replaces hardcoded `TOOLS` array in `snek/src/testing/targets.rs`
