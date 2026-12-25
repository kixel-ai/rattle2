# [S] Add .rt item spans in Whole.metadata and monomorphization call chains to diagnostics

## Goal

Extend `rattle_ir::diagnostic::Diagnostic` (introduced by [`compiler-structured-diagnostics.md`](/quest/m13/compiler-structured-diagnostics.md)) with two capabilities missing for crates without `lines.sha256`: emit optional workspace-relative `.rt` item spans from `rattle/mirtext` inside the dedicated non-safety-critical `Whole.metadata` envelope of `rpkg.json` (keeping `schema_version = 1` and every safety-bearing struct strictly `deny_unknown_fields`) so diagnostics report `.rt` `file:line:col` even when `Lines` data is absent, and attach the caller -> callee monomorphization call chain whenever a transitive helper triggers a lowering refusal.

Non-goals: introducing `rattle_ir::diagnostic::Diagnostic` / `Diagnostics` multi-error sinks or replacing `Result<T, String>` (owned by [`compiler-structured-diagnostics.md`](/quest/m13/compiler-structured-diagnostics.md)), modifying upstream Rattle's AnTT error messages or step limits, placing any safety-critical or codegen-semantics field (such as closure trait IDs) inside ignorable `Whole.metadata`, changing `SCHEMA_VERSION` away from `1`, or rewriting `snek/src/goals.rs` proof-goal scraping.

## Plan

Decided 2026-12-25:
- ✅ Emit `.rt` item spans strictly inside `Whole.metadata` (introduced by [`packaging-and-rpkg-compat`](/quest/m9/consumer-seams/packaging-and-rpkg-compat.md), keeping `Signature`/`Shape`/`Interface` and all MIR items fail-closed) and wire them plus monomorphization call chains into `rattle_ir::diagnostic::Diagnostic` after [`compiler-structured-diagnostics`](/quest/m13/compiler-structured-diagnostics.md) lands so all backends (`mir2rs`, `mir2llvm`, `mir2js`, `snek-ffi`) benefit without duplicating the `Diagnostic` type (rejected: adding fields directly to `Signature`/`Shape` under `schema_version = 1`, which would either break older `snek` builds or weaken fail-closed safety checks; rejected: generating `lines.sha256` for every crate just to report item locations; rejected: putting codegen-relevant `closure_traits` inside ignorable `metadata`).

Rollout order:
- External consumers (`kodecs`, `moq`) must be pinned to a `snek` release containing [`packaging-and-rpkg-compat`](/quest/m9/consumer-seams/packaging-and-rpkg-compat.md)'s `Whole.metadata` reader before `mirtext` starts writing `metadata.spans` into shared `mir.moq.dev` bundles (existing bundles without `metadata` continue decoding cleanly with `span: None`).

Implementation:

- **Diagnostic-only spans in [`rattle/mirtext`](/rattle/mirtext/src/interface.rt) (`Whole.metadata.spans`):**
  - Emit an optional `metadata: { spans: { "<item_path>": { file, line, column }, ... } }` entry on the top-level package object in [`rattle/mirtext/src/main.rt`](/rattle/mirtext/src/main.rt) / [`interface.rt`](/rattle/mirtext/src/interface.rt) (workspace-relative `.rt` paths for exported functions and types), leaving `interface`, `targets`, and `program` schemas unchanged and `SCHEMA_VERSION = 1`. Update `SCHEMA_VERSION`'s doc comment in [`rattle/mirtext/src/main.rt`](/rattle/mirtext/src/main.rt) to state that only `metadata` accepts additive non-safety-critical diagnostic fields under version `1`, while any change to `program`, `interface`, or `targets` still requires bumping `SCHEMA_VERSION`.
- **Span fallback and monomorphization call chains in [`rattle-ir`](/rattle-ir/src/mono/lower.rs) and [`mir2rs`](/mir2rs/src/boundary.rs):**
  - Populate `rattle_ir::diagnostic::Location` from `Whole.metadata.spans` whenever statement-level `Lines` data is absent (falling back cleanly to `None` on older spanless packages).
  - Add `call_chain: Vec<String>` to `rattle_ir::diagnostic::Diagnostic` and record the active export -> caller -> callee monomorphization stack in `rattle-ir` lowering (`mono/lower.rs` and `export.rs`) and `mir2rs` body lowering whenever a transitive helper (such as `usize::MAX` or an unsupported intrinsic in an internal helper) triggers a refusal.
- **Verification (proven vs tested):**
  - **Proven:** only input 64-bit Rattle MIR. **Tested only:** `rattle/mirtext` (`#![dialect(Rust)]`), `rattle-ir` decoding/diagnostics, and `mir2rs`.
  - Rebuild `mirtext` on x86-64 Linux, verify existing `.rpkg.zst` bundles without `metadata` decode cleanly, and add tests in `rattle-ir` and [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs) confirming:
    - Refusals on a crate with `Whole.metadata.spans` and no `lines.sha256` include `.rt` `file:line:col` spans.
    - A transitive lowering refusal inside a helper includes the export -> caller -> callee monomorphization call chain.
    - `rattle-ir/tests/pkg.rs::no_field_can_be_left_out_or_added` still passes with every safety-bearing struct fail-closed.
  - Run `just ci` on x86-64 Linux.

## Hosts

- linux - rebuilding `rattle/mirtext` requires Rattle on x86-64 Linux
- x86_64

## Required

- [Harden crates.io materialization, translator cache keys, and rpkg metadata envelope](/quest/m9/consumer-seams/packaging-and-rpkg-compat.md) - introduces the non-safety-critical `Whole.metadata` envelope in `rattle-ir` before `mirtext` emits `metadata.spans`
- [Replace string errors with structured compiler diagnostics and multi-error sinks](/quest/m13/compiler-structured-diagnostics.md) - introduces `rattle_ir::diagnostic::Diagnostic` and `Location` (and already requires `mir2rs-on-rattle-ir.md`)

## Related

- [Close mir2rs, rattle/mirtext, and rattle-ir soundness and parity gaps](/quest/m12/mir2rs-mirtext-and-rattle-ir-soundness.md) - earlier `mirtext` extraction fixes
