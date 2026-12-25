# [S] Add accumulating .rt-spanned diagnostics and drop hardcoded closure hashes

## Goal

Make translator refusals in `rattle-ir` and `mir2rs` fast to diagnose on first failure and resilient to Rattle compiler upgrades: emit optional `.rt` source spans and canonical closure-trait identity from `rattle/mirtext` (as additive metadata in `rpkg.json`, keeping `schema_version = 1` compatible with older packages), remove the hardcoded Rattle compiler hashes (`FN = "#439e1941fee4bcdf"`, `FN_MUT = "#3021f60df3e50959"`) from `mir2rs`, and upgrade `rattle-ir` + `mir2rs` boundary and lowering errors from fail-fast `Result<T, String>` to an accumulating diagnostic list with `.rt` file:line spans and monomorphization call stacks.

Non-goals: modifying upstream Rattle's AnTT error messages or step limits, changing `SCHEMA_VERSION` away from `1`, or rewriting `snek/src/goals.rs` proof-goal scraping.

## Plan

Decided 2026-12-25:
- ✅ Emit source spans and closure-trait identity as optional additive fields in `rpkg.json` (defaulting cleanly when absent so existing `.rpkg.zst` bundles keep working without a flag-day re-proof across repos) and migrate `mir2rs` after [`mir2rs-on-rattle-ir`](/quest/m13/mir2rs-on-rattle-ir.md) so all backends (`mir2rs`, `mir2llvm`, `mir2js`, `snek-ffi`) inherit the same structured `Diagnostic` type from `rattle-ir` (rejected: bumping `SCHEMA_VERSION = 2` and forcing immediate re-upload of every crate; rejected: implementing accumulating errors twice before `mir2rs-on-rattle-ir`).

Implementation:

- **Additive spans and closure-trait markers in [`rattle/mirtext`](/rattle/mirtext/src/interface.rt):**
  - Record optional `span: { file, line, column }` (workspace-relative `.rt` path) on exported `Signature`s and `Shape`s in `mirtext`'s `interface` JSON output.
  - Record explicit `closure_traits: { fn_trait, fn_mut_trait }` (resolved from Rattle's `core::ops::{Fn, FnMut}` trait IDs during `mirtext` extraction) in `interface` JSON so translators never depend on pinned compiler-hash literals.
- **Structured accumulating diagnostics in [`rattle-ir`](/rattle-ir/src/export.rs) and [`mir2rs`](/mir2rs/src/boundary.rs):**
  - Add a structured `Diagnostic { span: Option<Span>, item: String, call_chain: Vec<String>, message: String }` (and `Diagnostics(Vec<Diagnostic>)` formatter) in `rattle-ir`.
  - Update `ExportSchema` validation and `mir2rs` boundary/body lowering to accumulate all independent refusals in one pass (cap formatting cleanly rather than stopping at the first rejected export or type) and attach the `.rt` `file:line:col` span (when present in the package) plus the monomorphization call chain when a transitive callee (such as `usize::MAX` or an unsupported intrinsic in a helper) triggers a refusal.
  - Replace hardcoded `FN` / `FN_MUT` constants in [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs) with the `closure_traits` emitted by `mirtext` (falling back to the pinned 3237c149 IDs only when reading an older spanless package that omits `closure_traits`, still failing loudly if mismatched).
- **Verification (proven vs tested):**
  - **Proven:** only input 64-bit Rattle MIR. **Tested only:** `rattle/mirtext` (`#![dialect(Rust)]`), `rattle-ir` decoding/diagnostics, and `mir2rs`.
  - Rebuild `mirtext` on x86-64 Linux, verify existing `.rpkg.zst` bundles without `span`/`closure_traits` decode cleanly, and add tests in `rattle-ir` and [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs) confirming:
    - Multiple invalid exports in one crate are all reported in a single run with `.rt` file:line spans.
    - A transitive lowering refusal inside a helper includes the caller -> callee monomorphization chain.
    - A synthetic package with altered `Fn`/`FnMut` internal trait IDs declared in `closure_traits` translates cleanly without touching `mir2rs` constants (and mismatched IDs still fail closed).
  - Run `just ci` on x86-64 Linux.

## Hosts

- linux - rebuilding `rattle/mirtext` requires Rattle on x86-64 Linux
- x86_64

## Required

- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - ensures structured diagnostics and closure-trait resolution live once in `rattle-ir`

## Related

- [Harden crates.io materialization, translator cache keys, and rpkg minor compatibility](/quest/m9/consumer-seams/packaging-and-rpkg-compat.md) - allows additive `rpkg.json` metadata fields on `schema_version = 1`
- [Close mir2rs, rattle/mirtext, and rattle-ir soundness and parity gaps](/quest/m12/mir2rs-mirtext-and-rattle-ir-soundness.md) - earlier `mirtext` extraction fixes
