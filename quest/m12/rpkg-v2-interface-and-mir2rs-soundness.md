# [M] Bump rpkg schema v2 to fix From/TryFrom UB, callback silent aborts, and interface blind spots

## Goal

Execute one coordinated breaking `.rpkg.zst` bump (`SCHEMA_VERSION = 1 -> 2` in [`rattle/mirtext`](/rattle/mirtext) and [`rattle-ir`](/rattle-ir)) to eliminate silent UB and brittle heuristics across [`rattle-lower`](/rattle-lower), [`mir2rs`](/mir2rs), [`mir2llvm`](/mir2llvm), and [`snek-semver`](/snek-semver):

1. **Fix `From`/`TryFrom` reference type-confusion UB:** emit the exact MIR `method_path` (and `error` `interface::Type` for `TryFrom`) in `interface.impls`, include conversion impl methods in `mirtext`'s MIR roots, delete heuristic prefix-scanning in [`rattle-lower/src/safe.rs`](/rattle-lower/src/safe.rs) `find_conversion`, verify `TryFrom::Error` and `core::result::Result`, and run `Signature::check_elided`.
2. **Eliminate silent callback `_ => rt::abort()` and hardcoded closure trait hashes:** emit canonical `Fn`/`FnMut` trait IDs in `rpkg.json` (deleting hardcoded `#439e1941fee4bcdf` / `#3021f60df3e50959` in [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs)), eagerly validate callback parameter/return surfaces in `rattle-lower/src/safe.rs`, and refuse `WithWitness` / `Purpose::Pointer` / `Drop` / supertrait dispatch reachable by external callbacks at translation time instead of silently emitting `_ => rt::abort()`.
3. **Emit missing interface & layout metadata needed for fail-closed soundness and semver:**
   - Record `derives` alongside `implements`, `is_derived_drop`, and private field layouts on `#[repr(C)]` structs in `interface.types` (and wire them into [`snek-semver`](/snek-semver/src/lib.rs)).
   - Record declaration `source` lines (signatures + `requires`/`ensures`/`where` clauses, no bodies) for functions with contract clauses (unblocking `stand-ins.axioms` in [`stand-ins-axioms-and-model-only-guards.md`](/quest/m12/stand-ins-axioms-and-model-only-guards.md)).
   - Record compiler-derived 64-bit layout-sensitivity flags (`usize::BITS`, `size_of`/`align_of` of pointer-sized types, `usize::to_*_bytes`) in `rpkg.json`, wiring fail-closed 32-bit guards into `mir2rs` and replacing brittle regex source scanning in [`mir2llvm/src/web/source.rs`](/mir2llvm/src/web/source.rs).
4. **Tighten `rattle-ir` decoding:** reject `discriminants.len() != variants.len()` in [`rattle-ir/src/pkg/decode.rs`](/rattle-ir/src/pkg/decode.rs) (instead of silently falling back to `index as i64`) and reject `pkg::program` silently dropping `interface`/`targets` when handed a full `rpkg.json` (`Bare` lacking `deny_unknown_fields`).

Non-goals: embedding `sources.sha256` inside `rpkg.json` (freshness is enforced via `mir/rpkg.sha256` + `mir/sources.sha256` in [`fail-closed-mir-freshness-and-materialization.md`](/quest/m12/fail-closed-mir-freshness-and-materialization.md)), diffing AnTT `requires`/`ensures` contract bodies in `snek-semver` (explicit non-goal of [`quest/m20/README.md`](/quest/m20/README.md)), or carrying a v1 fallback inside the translators (`mir2rs`, `mir2llvm`, `snek-ffi` strictly require `SCHEMA_VERSION == 2` per [`AGENTS.md`](/AGENTS.md); only `snek-semver`'s release-baseline diff keeps a minimal read-only v1 `Interface` adapter so the first release after v2 does not skip interface diffing).

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`, PR `#659`):
- ✅ Batch all schema-requiring soundness fixes (`From`/`TryFrom` exact `method_path`, canonical `Fn`/`FnMut` IDs, `derives`/`is_derived_drop`/`#[repr(C)]` private fields, contract `source` lines for stand-ins, and 64-bit layout-sensitivity flags) into ONE coordinated `SCHEMA_VERSION = 2` bump with no v1 translator shim, while adding a minimal read-only v1 `Interface` baseline reader strictly inside `snek-semver` / `snek-release` so the first release after v2 still diffs against v1 tags instead of silently skipping `snek-semver` (and regenerating committed MIR in `snek` via `just mir --upload` plus filing tracking issues in `moq-dev/moq`, `moq-dev/kodecs`, and `moq-dev/metrics` when it lands) (rejected: multiple separate schema bumps causing repeated full-repo MIR churn; leaving `snek-release/src/rattle.rs` silently skipping the first release's interface diff on v1 baselines; carrying a v1 fallback inside `mir2rs`/`mir2llvm`/`snek-ffi`).
- ✅ Keep `rattle/mirtext` decoupled from `snek.toml` (only compiler AST/MIR metadata goes into `rpkg.json`; `model-only = true` stays in `snek.toml` under [`stand-ins-axioms-and-model-only-guards.md`](/quest/m12/stand-ins-axioms-and-model-only-guards.md)) (rejected: teaching `mirtext` to parse `snek.toml`).

Implementation steps:

1. **Update `rattle/mirtext` to `SCHEMA_VERSION = 2` ([`rattle/mirtext/src/main.rt`](/rattle/mirtext/src/main.rt), [`rattle/mirtext/src/interface.rt`](/rattle/mirtext/src/interface.rt), [`rattle/mirtext/src/print.rt`](/rattle/mirtext/src/print.rt)):**
   - Bump `SCHEMA_VERSION` to `2`.
   - In `interface::conversions`, write `method_path` (the exact MIR path of the `from`/`try_from` item) and `error` (`Option<Type>` for `TryFrom::Error`) on each `Impl` entry, and include conversion impl methods in `main.rt`'s MIR reachability roots (alongside `interface.destructors`).
   - Emit canonical `Fn` and `FnMut` trait paths/IDs in `rpkg.json` from compiler `ItemId`s so `mir2rs` never hardcodes `#439e1941fee4bcdf` / `#3021f60df3e50959`.
   - In `interface::types`, emit `derives` distinct from `implements`, `is_derived_drop: bool`, and private fields (name/type/offset-order) on `#[repr(C)]` structs so C ABI layout changes are visible to `snek-semver`.
   - In `interface::functions`, populate `source` declaration lines (signature + `requires`/`ensures`/`where` clauses, no function body) for functions with non-empty contract clauses or `is_total` in dependency crates so `stand-ins.axioms` can verify stand-in contracts directly from `Package.interface`.
   - Record 64-bit layout-sensitivity flags (uses of `usize::BITS`, `isize::BITS`, `size_of`/`align_of` of pointer-sized types, and `usize`/`isize::to_*_bytes`) per function/crate from the compiler AST/MIR.

2. **Update `rattle-ir` decoder & eliminate `From`/`TryFrom` and callback UB ([`rattle-ir/src/pkg.rs`](/rattle-ir/src/pkg.rs), [`rattle-ir/src/pkg/decode.rs`](/rattle-ir/src/pkg/decode.rs), [`rattle-lower/src/safe.rs`](/rattle-lower/src/safe.rs), [`rattle-lower/src/export.rs`](/rattle-lower/src/export.rs), [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs)):**
   - Bump `rattle_ir::pkg::SCHEMA_VERSION = 2`, parse all new fields under `#[serde(deny_unknown_fields)]`, fail closed in `decode.rs` when `discriminants.len() != variants.len()`, and make `pkg::program` reject full `rpkg.json` packages (requiring explicit `Package::read` when `interface`/`targets` are present).
   - Delete heuristic scanning in `Builder::find_conversion` (`rattle-lower/src/safe.rs:602-648`): look up `it.method_path` directly in `program.functions`, check `core::result::Result` and `TryFrom::Error` against `it.error`, and run `Signature::check_elided` (eliminating silent `&Small` -> `&Big` and `&T` -> `&mut T` type confusion).
   - Eagerly validate every `Crossing::Callback`'s parameter and return surfaces in `rattle-lower/src/safe.rs` / `export.rs` (instead of skipping `Callback` in `check_boundary`), consume canonical `Fn`/`FnMut` IDs in `mir2rs/src/boundary.rs`, and refuse `WithWitness`, `Purpose::Pointer`, `Drop`, or supertrait dispatch reachable by external callbacks instead of emitting `_ => rt::abort()`.

3. **Wire new v2 metadata into `snek-semver`, `snek-release`, `mir2rs`, and `mir2llvm::web`:**
   - In [`snek-semver/src/lib.rs`](/snek-semver/src/lib.rs), flag `#[derive(Trait)] -> manual impl Trait` (`has_own` trait drops in generated Rust/FFI), `#[derive(Drop)] -> custom Drop` (plain struct turning opaque), and private-field changes on `#[repr(C)]` structs as breaking.
   - Add a minimal read-only v1 `Interface` baseline decoder strictly for release baseline diffing (`snek-semver` / [`snek-release/src/rattle.rs`](/snek-release/src/rattle.rs), clearly scoped out of `mir2rs`/`mir2llvm`/`snek-ffi` and removable once published tags use v2) so the first release after v2 still runs the Rattle interface diff over all v1-common fields (noting only v2-only fields like `derives`/`#[repr(C)]` private fields as unavailable in the v1 baseline) instead of skipping the entire diff with `Baseline::OlderSchema`.
   - In [`mir2llvm/src/web/source.rs`](/mir2llvm/src/web/source.rs) and [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs), consume `rpkg.json`'s 64-bit layout-sensitivity flags to refuse `usize::BITS`/`size_of::<usize>()`/`to_*_bytes` on 32-bit targets (replacing `check_text()`'s regex scanner in `web/source.rs`).
   - Regenerate and upload committed MIR across `snek` (`just mir --upload`), and file breaking-schema update issues in downstream repos (`moq-dev/moq`, `moq-dev/kodecs`, `moq-dev/metrics`) when the PR lands.

4. **Verification (proven vs tested):**
   - **Proven:** All in-repo Rattle crates re-proved under pinned Rattle (`just mir --upload`); `mirtext` itself remains unproved tooling.
   - **Tested only:** Add regression tests in [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs), [`rattle-ir/tests/pkg.rs`](/rattle-ir/tests/pkg.rs), [`snek-semver/src/lib.rs`](/snek-semver/src/lib.rs), [`snek-release/tests/`](/snek-release/tests), and [`mir2llvm/tests/web.rs`](/mir2llvm/tests/web.rs) covering: (a) module with unreached `From<&Small>` + reached `From<&Big>` failing/matching exact `method_path` with zero type confusion, (b) external callback hitting `WithWitness`/`Drop`/untranslatable parameter refused at translation time, (c) `discriminants.len() != variants.len()` refused, (d) `#[derive(PartialEq)] -> impl PartialEq`, derived->custom `Drop`, and `#[repr(C)]` private field reorder caught by `snek-semver`, (e) diffing a v2 crate against a v1 release baseline still catching breaking interface changes instead of skipping, and (f) `usize::BITS` / `size_of::<usize>()` / `usize::to_le_bytes` refused on 32-bit `mir2rs` and `wasm32`. Run `just ci`.

## Related

- [Require stand-ins.axioms, conditional standing, and model-only guards for rs.stand-ins](/quest/m12/stand-ins-axioms-and-model-only-guards.md) - consumes v2 function contract `source` lines
- [Make mir2rs fail closed on 32-bit targets and eliminate global allow_avx2 feature leakage](/quest/m9/mir2rs-32bit-soundness-and-simd-isolation.md) - pairs with v2 64-bit layout-sensitivity flags
- [Fail closed on snek release bump policy ceilings, archive attestation, and Rattle/FFI semver coverage](/quest/m20/fail-closed-release-policy-and-semver-coverage.md) - sibling `snek-semver` hardening

## Hosts

- linux - builds `mirtext` and re-proves/uploads v2 MIR across `snek`
- x86_64
- aarch64
