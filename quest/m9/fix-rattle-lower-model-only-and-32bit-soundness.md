# [M] Fix silent model-only bypass, 32-bit needs_64bit omissions, and rattle-lower/mirtext bugs

## Goal

Close verified fail-closed, 32-bit soundness, and conversion bugs across [`rattle-lower`](/rattle-lower), [`snek-manifest`](/snek-manifest), and [`rattle/mirtext`](/rattle/mirtext):

1. **Eliminate the silent `model-only` bypass ([`rattle-lower/src/library.rs`](/rattle-lower/src/library.rs#L649-L745), [`snek-manifest/src/lib.rs`](/snek-manifest/src/lib.rs#L861-L885)):**
   - Currently `config::model_only` ignores any root `snek.toml` lacking both `repository` and `release`, silently returning `Ok(Vec::new())` and compiling/executing `model-only = true` proof stubs (e.g. all-zero crypto models) with no error; meanwhile `config::root` mistakes an empty crate `snek.toml` for a repo root, and `config::crates` misses crates nested inside intermediate grouping directories.
   - Unify root `snek.toml` classification across `snek-manifest` and `rattle-lower`, traverse intermediate grouping directories in `config::crates`, validate `crates-dir`/`External.{rev,path}`/`Foreign`/`C.{drivers,sources}` against path traversal / invalid commit hashes, reject duplicate `[rs.types]` target names, and fix [`snek-manifest/src/aliases.rs`](/snek-manifest/src/aliases.rs#L62-L82) so aliases never rewrite substrings inside hyphenated MIR names (`impl-T`, `extern-foo`).
2. **Close 32-bit `NEEDS_64BIT` / `needs_64bit` false negatives ([`rattle-lower/src/mono/effects.rs`](/rattle-lower/src/mono/effects.rs#L290-L292,L488-L578), [`rattle/mirtext/src/layout.rt`](/rattle/mirtext/src/layout.rt#L20-L26,L86-L111)):**
   - `effects.rs`: catch `usize >= 2^32` and positive `isize >= 2^31` in statics (including `Ty::Term` and `static.terms`), `usize` `Switch` arms, `WithWitness` scopes/terms/locals/atomics, and `ConstantTarget::Number(>= 2^32)`.
   - `mirtext/src/layout.rt`: catch `from_le_bytes`/`from_be_bytes`/`from_ne_bytes`, compile-time-folded `usize::MAX`/`isize::MAX`/`isize::MIN`, and `size_of`/`align_of`/`size_of_val`/`align_of_val` **only when the resolved type's layout actually differs between the 64-bit and 32-bit ABIs** (such as omitted pointer-bearing stdlib types `HashMap`, `BTreeMap`, `BTreeSet`, `Slots`, `RefSlice`, `MutSlice`, `RefStr`, user structs containing pointer/`usize`/`isize` fields, or unresolved generics; never marking layout-invariant structs like `slab`'s `SliceRef` (`rattle/slab/src/cache.rt:634,648`), which is 12 bytes everywhere and sets `test-32bit = true`). For `align_of::<u64|i64|f64>()` (which is 8 on 64-bit, `wasm32`, and `armv7`, and 4 only on `i686` `Narrow4`), distinguish `Narrow4`-only alignment dependence rather than rejecting `wasm32`/`armv7`.
3. **Close `rattle-lower` conversion, binding, and `ValidatedUnit` bugs ([`rattle-lower/src/safe.rs`](/rattle-lower/src/safe.rs#L171-L225,L514-L518,L738-L747,L899-L1010), [`rattle-lower/src/binding.rs`](/rattle-lower/src/binding.rs#L64-L73), [`rattle-lower/src/mono.rs`](/rattle-lower/src/mono.rs#L116-L188), [`rattle-lower/src/mono/share.rs`](/rattle-lower/src/mono/share.rs#L148-L168), [`rattle-lower/src/stand_ins.rs`](/rattle-lower/src/stand_ins.rs#L95)):**
   - Reject (or fully validate + seed `callback_dispatches`) `Surface::Callback` in `From`/`TryFrom` conversions (and handle elided lifetimes cleanly with `mir2rs/src/boundary.rs:840-842`).
   - Fix `CheckedBinding::join` to merge all fields (`exports`, `handles`, `pointers`, `borrows`, `values`, `jni`), enforce non-overlap invariants, and allow multiple `"*"` callback imports.
   - Fail closed on custom non-derived `Drop` with `Copy` in `safe.rs::value` and `safe.rs::named` (matching `check_zeros`), reject `Opaque` in `Storage`/`SizeOf`/locals and out-of-bounds `Statement::Exit(depth)` in `LoweredUnit::finalize()`, add cycle guard to `share.rs::has_pointer`, reject short-name collisions in `stand_ins::axioms`, call `check_ffi()` / preserve `[rs]` in `config::read_for`, and deduplicate unlisted-crate exports in `library.rs:560-566`.
4. **Fix [`rattle/mirtext`](/rattle/mirtext) bugs:**
   - Resolve destructors in `checked.rt::drop_of` (`checked.rt:193-199`) via `it.members()` + `Names` instead of raw string concatenation.
   - Fix `interface.rt::fields` (`interface.rt:622-654`) so tuple real-field numbering ignores ghost fields.
   - Support `name/mod.rt` directory modules (`interface.rt:398`), stop rooting private/unused `From`/`TryFrom` impls unconditionally (`interface.rt:134-162`), normalize qualified `#[derive(core::marker::Copy)]` (`interface.rt:539`), fix doc-comment clearing on `pub (crate)` / `extern "Rattle"` (`docs.rt:44-50`), and use `Names::new` in `print.rt:21-29` (`mirtext list`).

Non-goals: multi-root `crates = [...]` schema changes (tracked in [`/quest/m9/multi-root-and-hyphenated-crates.md`](/quest/m9/multi-root-and-hyphenated-crates.md)), `#[non_exhaustive]` preservation (tracked in [`/quest/m9/mir2rs-preserve-non-exhaustive.md`](/quest/m9/mir2rs-preserve-non-exhaustive.md)), or unread borrowed interface types (tracked in [`/quest/m12/mirtext-include-interface-types.md`](/quest/m12/mirtext-include-interface-types.md)).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` read-only bug hunt):
- ✅ Reject `Surface::Callback` in `From`/`TryFrom` conversions fail-closed (no consumer converts from `&dyn Fn`), unify root `snek.toml` identification across `snek-manifest` and `rattle-lower` so `model-only` cannot be silently disabled, and close the `NEEDS_64BIT` / `layout.rt` / `CheckedBinding::join` / `mirtext` bugs together with focused unit tests (rejected: supporting callbacks in `From`/`TryFrom`; keeping the ad-hoc `repository.is_some() || release.is_some()` root heuristic).

1. **Manifest & `model-only` hardening ([`snek-manifest/src/lib.rs`](/snek-manifest/src/lib.rs), [`snek-manifest/src/aliases.rs`](/snek-manifest/src/aliases.rs), [`rattle-lower/src/library.rs`](/rattle-lower/src/library.rs)):**
   - Derive repository-root recognition from the fields of `snek_manifest::Root`, including `targets` and `upstream`, and use one shared classifier in `config::root`, `config::model_only`, and `snek::repo::Repo::above`. Never treat an empty crate `snek.toml` as root.
   - Validate `crates-dir`, `External.{rev,path}`, `Foreign`, `C.{drivers,sources}`, `[rs.types]` uniqueness, and fix `Aliases::apply` boundary checks for `'-'`.
   - Make `config::crates` recurse through non-crate intermediate folders, fix `config::read_for` (`check_ffi` + `[rs]`), and deduplicate unlisted-crate exports.
   - Add a regression test in `rattle-lower/src/stand_ins/test.rs` with a root `snek.toml` containing `[rattle]` only (no `repository`/`release`) proving `model-only = true` is enforced.

2. **32-bit `NEEDS_64BIT` & `mirtext` fixes ([`rattle-lower/src/mono/effects.rs`](/rattle-lower/src/mono/effects.rs), [`rattle/mirtext/src/{layout,checked,interface,docs,print}.rt`](/rattle/mirtext/src)):**
   - Update `effects.rs` (`has_negative` -> `has_wide_constant`, `has_wide`, `Seeds::constant`) and fix `effects/test.rs:362` (where `(1 << 63) - 1` `isize` was misclassified as `NONE`).
   - Update `rattle/mirtext/src/{layout,checked,interface,docs,print}.rt` as tested-only host tooling because no proof covers `mirtext`. Add tests for folded `usize::MAX`/`from_*_bytes`/pointer-bearing struct `size_of`/Narrow4-only `align_of::<u64>`, disambiguated `Drop` impls, ghost fields in tuple structs, `mod.rt`, and qualified `#[derive(core::marker::Copy)]`. Rebuild and pin the ARM64 Linux/macOS mirtext helper bundles, then refresh every affected crate `.rpkg`/MIR artifact. Verify that `rattle/slab` (`test-32bit = true`, calling `size_of::<SliceRef>()`) still passes 32-bit `armv7`/`i686`/`wasm32` builds without hitting `needs_64bit`.

3. **`rattle-lower` conversion, binding, `ValidatedUnit`, and `stand_ins` fixes:**
   - Reject `Surface::Callback` in `Builder::conversion`, fix `CheckedBinding::join`, fail closed on `Copy` + custom `Drop` in `value()`/`named()`, validate `Opaque` in `Storage`/`SizeOf` and out-of-bounds `Exit` in `finalize()`, add cycle guard to `share.rs::has_pointer`, bound `Lines::parse` RLE expansion, and reject short-name collisions in `stand_ins::axioms`.

## Related

- [`/quest/m9/fix-rattle-ir-layout-overflow-and-unwind-soundness.md`](/quest/m9/fix-rattle-ir-layout-overflow-and-unwind-soundness.md) - sibling `rattle-ir` soundness fixes
- [`/quest/m9/multi-root-and-hyphenated-crates.md`](/quest/m9/multi-root-and-hyphenated-crates.md) - coordinate `snek-manifest` / `library.rs` edits with PR #825
- [`/quest/m9/mir2rs-preserve-non-exhaustive.md`](/quest/m9/mir2rs-preserve-non-exhaustive.md) - coordinate `mirtext` edits with PR #799
- [`/quest/m12/mirtext-include-interface-types.md`](/quest/m12/mirtext-include-interface-types.md) - sibling `mirtext` completeness fix
