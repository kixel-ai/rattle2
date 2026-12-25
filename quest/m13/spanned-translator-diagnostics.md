# [S] Add accumulating .rt-spanned translator diagnostics

## Goal

Make translator refusals in `rattle-ir` and `mir2rs` fast to diagnose on first failure: emit optional `.rt` source spans from `rattle/mirtext` inside the dedicated non-safety-critical `Whole.metadata` object of `rpkg.json` (keeping `schema_version = 1` and every safety-bearing struct strictly `deny_unknown_fields`), and upgrade `rattle-ir` + `mir2rs` boundary and lowering errors from fail-fast `Result<T, String>` to an accumulating diagnostic list with `.rt` file:line spans and monomorphization call stacks.

Non-goals: modifying upstream Rattle's AnTT error messages or step limits, placing any safety-critical or codegen-semantics field (such as closure trait IDs) inside ignorable `Whole.metadata`, changing `SCHEMA_VERSION` away from `1`, or rewriting `snek/src/goals.rs` proof-goal scraping.

## Plan

Decided 2026-12-25:
- ✅ Emit `.rt` source spans strictly inside `Whole.metadata` (introduced by [`packaging-and-rpkg-compat`](/quest/m9/consumer-seams/packaging-and-rpkg-compat.md), keeping `Signature`/`Shape`/`Interface` and all MIR items fail-closed) and build accumulating structured diagnostics once in `rattle-ir` after [`mir2rs-on-rattle-ir`](/quest/m13/mir2rs-on-rattle-ir.md) so all backends (`mir2rs`, `mir2llvm`, `mir2js`, `snek-ffi`) share one `Diagnostic` type (rejected: adding fields directly to `Signature`/`Shape` under `schema_version = 1`, which would either break older `snek` builds or weaken fail-closed safety checks; rejected: putting codegen-relevant `closure_traits` inside ignorable `metadata`, keeping `mir2rs`'s fail-closed `FN`/`FN_MUT` check intact for the pinned Rattle commit).

Rollout order:
- External consumers (`kodecs`, `moq`) must be pinned to a `snek` release containing [`packaging-and-rpkg-compat`](/quest/m9/consumer-seams/packaging-and-rpkg-compat.md)'s `Whole.metadata` reader before `mirtext` starts writing `metadata.spans` into shared `mir.moq.dev` bundles (existing bundles without `metadata` continue decoding cleanly with `span: None`).

Implementation:

- **Diagnostic-only spans in [`rattle/mirtext`](/rattle/mirtext/src/interface.rt) (`Whole.metadata.spans`):**
  - Emit an optional `metadata: { spans: { "<item_path>": { file, line, column }, ... } }` entry on the top-level package object in [`rattle/mirtext/src/main.rt`](/rattle/mirtext/src/main.rt) / [`interface.rt`](/rattle/mirtext/src/interface.rt) (workspace-relative `.rt` paths for exported functions and types), leaving `interface`, `targets`, and `program` schemas unchanged and `SCHEMA_VERSION = 1`. Update `SCHEMA_VERSION`'s doc comment in [`rattle/mirtext/src/main.rt`](/rattle/mirtext/src/main.rt) to state that only `metadata` accepts additive non-safety-critical diagnostic fields under version `1`, while any change to `program`, `interface`, or `targets` still requires bumping `SCHEMA_VERSION`.
- **Structured accumulating diagnostics in [`rattle-ir`](/rattle-ir/src/export.rs) and [`mir2rs`](/mir2rs/src/boundary.rs):**
  - Add a structured `Diagnostic { span: Option<Span>, item: String, call_chain: Vec<String>, message: String }` (and `Diagnostics(Vec<Diagnostic>)` formatter) in `rattle-ir`, reading `Whole.metadata.spans` when present and falling back gracefully to `span: None` on older spanless packages.
  - Update `ExportSchema` validation and `mir2rs` boundary/body lowering to accumulate all independent refusals in one pass (reporting all rejected exports/types/ops instead of stopping at the first error) and attach the `.rt` `file:line:col` span plus the monomorphization call chain when a transitive callee (such as `usize::MAX` or an unsupported intrinsic in a helper) triggers a refusal.
- **Verification (proven vs tested):**
  - **Proven:** only input 64-bit Rattle MIR. **Tested only:** `rattle/mirtext` (`#![dialect(Rust)]`), `rattle-ir` decoding/diagnostics, and `mir2rs`.
  - Rebuild `mirtext` on x86-64 Linux, verify existing `.rpkg.zst` bundles without `metadata` decode cleanly, and add tests in `rattle-ir` and [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs) confirming:
    - Multiple invalid exports in one crate are all reported in a single run with `.rt` file:line spans.
    - A transitive lowering refusal inside a helper includes the caller -> callee monomorphization chain.
    - `rattle-ir/tests/pkg.rs::no_field_can_be_left_out_or_added` still passes with every safety-bearing struct fail-closed.
  - Run `just ci` on x86-64 Linux.

## Hosts

- linux - rebuilding `rattle/mirtext` requires Rattle on x86-64 Linux
- x86_64

## Required

- [Harden crates.io materialization, translator cache keys, and rpkg metadata envelope](/quest/m9/consumer-seams/packaging-and-rpkg-compat.md) - introduces the non-safety-critical `Whole.metadata` envelope in `rattle-ir` before `mirtext` emits `metadata.spans`
- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - ensures structured diagnostics live once in `rattle-ir`

## Related

- [Close mir2rs, rattle/mirtext, and rattle-ir soundness and parity gaps](/quest/m12/mir2rs-mirtext-and-rattle-ir-soundness.md) - earlier `mirtext` extraction fixes
