# [M] Unify strict snek.toml parsing and seal rattle-ir, rattle-lower, and mir2rs typestates

## Goal

Eliminate duplicate unvalidated `snek.toml` parsers, TOML key casing traps, and open/unvalidated IR structs across [`rattle-ir`](/rattle-ir), [`rattle-lower`](/rattle-lower), [`mir2rs`](/mir2rs), [`snek-ffi`](/snek-ffi), [`snek-release`](/snek-release), and [`snek`](/snek) so invalid configuration or skipped invariant checks fail at parse or compile time:

1. **One shared strict manifest crate (`snek-manifest`):** replace duplicate `snek.toml` deserializers lacking `#[serde(deny_unknown_fields)]` ([`rattle-lower/src/library.rs`](/rattle-lower/src/library.rs), [`snek-ffi/src/package.rs`](/snek-ffi/src/package.rs), raw `toml::Value`/`Table` catch-alls in [`snek/src/manifest.rs`](/snek/src/manifest.rs) and [`snek-release/src/workspace.rs`](/snek-release/src/workspace.rs)) with one strict `#[serde(deny_unknown_fields)]` schema, normalize inconsistent snake/kebab keys (`avx2_roots` -> `avx2-roots`, `crates_dir` -> `crates-dir`, `mir_url` -> `mir-url`), validate `[ffi]` (including multi-crate `refused` merging) and `Root.skipped` paths at load time.
2. **Seal provenance, binding, library, and extern-policy typestates:** make `VerifiedPackage` (only from `proof::load` validating `mir/rpkg.sha256`), `CheckedBinding` (only from `Binding::verify` running `check`, `check_types`, `check_axioms`), private-field `Library` with `enum LibraryModules { Root(Module), Named(Vec<NamedModule>) }`, and `enum ExternPolicy { Refuse, Checked(&CheckedBinding), AllowModelsForTesting }` replacing raw `runs_models: bool` and `foreign: &[(&str, &str)]`.
3. **Eliminate prose-only join/heap preconditions, `*const` AST map keys, and scattered deferred lowering errors:** enforce `Types::has_own_heap()` directly inside [`rattle-ir/src/join.rs`](/rattle-ir/src/join.rs) `Program::join`, compute `has_own_heap` internally in `ExportSchema` (removing the mutable `pub bool`), replace raw `*const Callee`/`*const Statement`/`*const Opened` map keys in [`rattle-lower/src/mono.rs`](/rattle-lower/src/mono.rs) `Scope` with dense indices (`CalleeId`/`StmtId`) so AST cloning can never silently under-approximate `EffectFlags::NONE`, and add `LoweredUnit::finalize() -> Result<ValidatedUnit>` so backends consume error-free IR rather than checking ~15 scattered `Result` fields individually.

Non-goals: bumping `.rpkg.zst` `SCHEMA_VERSION` (owned by [`rpkg-v2-interface-and-mir2rs-soundness.md`](/quest/m12/rpkg-v2-interface-and-mir2rs-soundness.md)), removing `Repo::settings`'s bundled `[rattle]` pin default (preserved per [`quest/m20/README.md`](/quest/m20/README.md)), or changing `mir2llvm`'s own `Options`/`Module` API (owned by [`typed-mir2llvm-options-and-abi-guards.md`](/quest/m21/typed-mir2llvm-options-and-abi-guards.md)).

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`, PR `#659`):
- ✅ Extract a thin zero-heavy-dep `snek-manifest` crate shared by `snek`, `rattle-lower`, `mir2rs`, `snek-ffi`, `mir2llvm`, and `snek-release` with `#[serde(deny_unknown_fields)]` everywhere and consistent `kebab-case` keys (`avx2-roots`, `crates-dir`, `mir-url`) with no silent alias shims (updating every in-repo `snek.toml` in the same PR and filing issues in `moq-dev/moq`, `moq-dev/kodecs`, and `moq-dev/metrics` on landing per [`AGENTS.md`](/AGENTS.md)) (rejected: keeping five diverging `snek.toml` deserializers; adding permanent snake/kebab alias shims).
- ✅ Split `VerifiedPackage` from an explicit `UnverifiedPackage` test wrapper (rather than keeping open `pub` fields on `Package`/`Library`/`Binding`), and replace `*const` AST keys in `Scope` with dense indices assigned during `pkg::decode` (rejected: leaving `Scope` keyed on raw pointers where cloning silently yields `EffectFlags::NONE`).

Implementation steps:

1. **Create `snek-manifest` and unify all `snek.toml` parsing:**
   - Add workspace crate `snek-manifest` containing the canonical `#[serde(deny_unknown_fields, rename_all = "kebab-case")]` types for root and crate `snek.toml` (`Root`, `Entry`, `Rs`, `C`, `Ffi`, `Foreign`, `Release`, `External`, `Upstream`).
   - Normalize `avx2_roots` -> `avx2-roots`, `crates_dir` -> `crates-dir`, and `mir_url` -> `mir-url` across all in-repo `snek.toml` files and docs (replacing raw `toml::Value` / `Option<toml::Table>` fields in `snek/src/manifest.rs` and `snek-release/src/workspace.rs`).
   - Switch [`rattle-lower/src/library.rs`](/rattle-lower/src/library.rs) (`config::Config`) and [`snek-ffi/src/package.rs`](/snek-ffi/src/package.rs) (`Ffi`) onto `snek-manifest` so `mir2rs::build()` and `snek-ffi` reject typos like `stand_ins` or `avx2_roots` immediately.
   - Validate `[ffi]` fields in `Manifest::new` (merging/checking per-crate `refused` / `refused-by-python` in multi-crate `library.toml` instead of silently dropping them at `snek-ffi/src/package.rs:95`) and validate that every `Root.skipped` directory exists.

2. **Seal `Package`, `Binding`, `Library`, `ExportSchema`, and `ExternPolicy` typestates:**
   - In [`rattle-ir/src/pkg.rs`](/rattle-ir/src/pkg.rs) and [`rattle-ir/src/proof.rs`](/rattle-ir/src/proof.rs), introduce `VerifiedPackage` (holding private `Package` + verified `Digest`, constructible only via `proof::load(folder)`) and an explicit `UnverifiedPackage::for_testing(...)` constructor for synthetic unit tests.
   - In [`rattle-lower/src/binding.rs`](/rattle-lower/src/binding.rs), seal `CheckedBinding` (constructible only via `Binding::verify(folder, program, interface)` running `check`, `check_types`, and `check_axioms`).
   - In [`rattle-lower/src/library.rs`](/rattle-lower/src/library.rs) and [`mir2rs/src/config.rs`](/mir2rs/src/config.rs), make `Library` fields private, replace `Module { name: Option<String> }` with `enum LibraryModules { Root(Module), Named(Vec<NamedModule>) }` (making `super::the crate::T` unrepresentable in [`mir2rs/src/modules.rs`](/mir2rs/src/modules.rs)), and remove `mir2rs::generate(folder, package)`'s uncoupled `(folder, package)` mismatch by taking `VerifiedPackage` (or `Library`).
   - In [`rattle-lower/src/mono.rs`](/rattle-lower/src/mono.rs), replace `Request::{runs_models, foreign}` with `enum ExternPolicy<'a> { Refuse, Checked(&'a CheckedBinding), AllowModelsForTesting }`, and move `mir2rs::translate` to an explicit test-only entrypoint that still enforces `DROPPED_AT_EXIT` and `target_check()`.

3. **Close `Program::join`, `has_own_heap`, `*const` `Scope`, and deferred `LoweredUnit` error holes:**
   - In [`rattle-ir/src/join.rs`](/rattle-ir/src/join.rs), inspect `has_own_heap` on both `self` and `more` inside `Program::join` and fail closed if `more` defines a conflicting `#[global_allocator]` instead of silently discarding it.
   - Make `ExportSchema.has_own_heap` private and derived exclusively from `Types::has_own_heap()`.
   - Assign dense `StmtId` / `CalleeId` / `OpenedId` indices during IR decoding ([`rattle-ir/src/syntax.rs`](/rattle-ir/src/syntax.rs)) and key `rattle-lower/src/mono.rs::Scope` maps on those IDs instead of raw `*const` AST pointers.
   - Add `LoweredUnit::finalize() -> Result<ValidatedUnit>` collecting all deferred lowering errors (`compares`, `calls`, `arms`, `layouts`, `FuncKind::Refused`, zero-length `Constant::Repeat` elements, etc.) so `mir2rs`, `mir2llvm`, and `snek-ffi` consume validated IR without risking a missed check.

4. **Verification (proven vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged.
   - **Tested only:** Add unit tests confirming: (a) unknown or wrong-case keys (`stand_ins`, `avx2_roots`) fail in both `snek` CLI and `mir2rs::build()` / `snek-ffi`, (b) multi-crate `library.toml` preserves/checks member `refused` lists, (c) `Program::join` rejects conflicting custom `#[global_allocator]`, (d) `Scope` effect lookup survives AST cloning without returning `EffectFlags::NONE`, and (e) `LoweredUnit::finalize()` catches every deferred lowering refusal upfront. Run `just ci` and file downstream key-rename issues (`crates-dir`, `mir-url`) in `moq-dev/moq`, `moq-dev/kodecs`, and `moq-dev/metrics` upon landing.

## Related

- [Enforce fail-closed MIR freshness, sibling hashes, and materialized-source integrity](/quest/m12/fail-closed-mir-freshness-and-materialization.md) - builds on `proof::committed` / `VerifiedPackage`
- [Typed mir2llvm options, ModuleMeta verification, and 128-bit/hosted ABI guards](/quest/m21/typed-mir2llvm-options-and-abi-guards.md) - companion typestate hardening in `mir2llvm`

## Hosts

- linux - runs workspace tests across `rattle-ir`, `rattle-lower`, `mir2rs`, `mir2llvm`, `snek-ffi`, `snek-release`, `snek`, and `just ci`
