# [M] Fix audit soundness bugs and consolidate single-source-of-truth helpers

## Goal

Close verified soundness/correctness bugs and single-source-of-truth violations introduced across the 2026-12-31 / 2027-01-01 PR wave ([#709](https://github.com/kixel-ai/snek/pull/709), [#799](https://github.com/kixel-ai/snek/pull/799), [#818](https://github.com/kixel-ai/snek/pull/818), [#825](https://github.com/kixel-ai/snek/pull/825), [#835](https://github.com/kixel-ai/snek/pull/835), [#844](https://github.com/kixel-ai/snek/pull/844), [#850](https://github.com/kixel-ai/snek/pull/850), [#856](https://github.com/kixel-ai/snek/pull/856), [#860](https://github.com/kixel-ai/snek/pull/860), [#867](https://github.com/kixel-ai/snek/pull/867), [#885](https://github.com/kixel-ai/snek/pull/885), [#899](https://github.com/kixel-ai/snek/pull/899)):

1. **Close four concrete soundness/correctness bugs:**
   - **C++ nested callback fallback UB ([`snek-ffi/src/cpp.rs:49-73,413-427`](/snek-ffi/src/cpp.rs#L49-L73)):** `contains_unconstructible_fallback` allows `Bytes`/`String` `Type::Object` inside `Tuple`/`Result`/`Array`/`Record`/`Enum`, while `empty()` only builds `_zeroed(0)`/`_clone("")` for top-level `Type::Object(i)` and falls through to zero-initialized NULL pointers (`self.first(ty)`) for nested ones (and `variants[0]` panics on empty enums).
   - **`repr(transparent)` `.zip()` length-mismatch false negative ([`snek-semver/src/lib.rs:773-797`](/snek-semver/src/lib.rs#L773-L797)):** changing a `repr(transparent)` struct from 1 non-ZST field to all-ZST (or vice versa) executes 0 `.zip()` iterations and reports no breaking change.
   - **Overlapping prefix/suffix glob bug ([`snek-manifest/src/lib.rs:176-189`](/snek-manifest/src/lib.rs#L176-L189), [`snek/src/repo.rs:497`](/snek/src/repo.rs#L497), [`snek-release/src/rattle.rs:514`](/snek-release/src/rattle.rs#L514)):** `starts_with(prefix) && ends_with(suffix)` omits `child.len() >= prefix.len() + suffix.len()`, so `rattle/foo*foo` falsely matches `rattle/foo`.
   - **Installer CRLF redirect bug ([`site/public/install.sh:89`](/site/public/install.sh#L89)):** `wget` redirect header extraction retains trailing `\r` on CRLF responses.
2. **Restore single source of truth (`AGENTS.md`):**
   - **Unify `snek-semver`'s two disagreeing opaque classifiers** ([`is_mir2rs_opaque` at `snek-semver/src/lib.rs:1128-1166`](/snek-semver/src/lib.rs#L1128-L1166) vs [`is_opaque` at `snek-semver/src/lib.rs:1281-1294`](/snek-semver/src/lib.rs#L1281-L1294)) into one shared shape-level opacity classification aligned with `rattle-lower::safe`.
   - **Consolidate `#825`'s crate discovery and delete leaky `Repo::crates_dir`:** move `CratePattern` matching, directory discovery, and legacy `crates-dir` adaptation into one shared implementation in [`snek-manifest`](/snek-manifest/src/lib.rs), removing duplicated walkers/shims in `snek/src/repo.rs`, `snek-release/src/rattle.rs`, `snek/src/external.rs`, and `snek/src/ffi_publish.rs:1331-1369`, and deleting the leaky `Repo::crates_dir` field (`snek/src/repo.rs:34,240-298`) that falls back to `"rattle"` on exact patterns.
   - **Unify the three `LIBRARY` stdlib-name lists** ([`rattle-ir/src/stdlib.rs:15-24`](/rattle-ir/src/stdlib.rs#L15-L24), [`snek-manifest/src/lib.rs:205-207`](/snek-manifest/src/lib.rs#L205-L207), [`snek/src/cmd/init.rs:24-26`](/snek/src/cmd/init.rs#L24-L26)), removing the stale `"bump"` entry from `init.rs`.
3. **Small polish from the same PR wave:**
   - Replace `#[cfg_attr(not(unix), test)]` with `#[cfg(unix)]` on `failing_ld_version_probe_is_rejected` ([`snek/src/sandbox/test.rs:57`](/snek/src/sandbox/test.rs#L57), matching `hard_links_keep_the_mode_of_the_cache` at line 108 — on Unix it already runs inside `staged_work()` at line 89 to avoid Linux `ETXTBSY`, while running a `#!/bin/sh` script on `not(unix)` Windows is broken) and align missing-`cc` handling in `macos_ld_version()` ([`snek/src/sandbox.rs:111-143`](/snek/src/sandbox.rs#L111-L143)) with `tool_version()`.
   - Clean up the leaked `simd128.ll` tempfile in [`mir2llvm/src/web/simd128.rs:102`](/mir2llvm/src/web/simd128.rs#L102).
   - Scope `--allow-new` / `--allow-regression` waivers in [`snek/src/rs/bench.rs:643-648`](/snek/src/rs/bench.rs#L643-L648) by crate name (accepting `crate::bench` or rejecting ambiguous bare names cleanly) and fail closed upfront on non-Linux hosts where BSD `size` lacks `-A`.
   - Remove the redundant `NamedTempFile` double-rename in [`snek/src/hosted_llvm.rs:490-493`](/snek/src/hosted_llvm.rs#L490-L493).

Non-goals: unifying `GIT_*` / `library.toml` / freeze-thaw helpers across `snek/src` (handled separately in [`consolidate-snek-core-plumbing.md`](/quest/m12/consolidate-snek-core-plumbing.md)), bumping `.rpkg` `SCHEMA_VERSION`, or modifying any Rattle `.rt`/`.antt` proofs.

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` 35h audit):
- ✅ Fix all verified soundness/correctness regressions and single-source-of-truth violations from the 2026-12-31 / 2027-01-01 PR wave in one focused `[M]` quest, keeping `snek/src/` core infrastructure consolidation cleanly separated in [`consolidate-snek-core-plumbing.md`](/quest/m12/consolidate-snek-core-plumbing.md) (rejected: leaving nested C++ callback NULL-pointer fallbacks, `repr(transparent)` length-mismatch false negatives, and duplicated diverging `is_opaque`/`CratePattern`/`LIBRARY` copies in place).

Implementation steps:

1. **C++ callback fallback soundness ([`snek-ffi/src/cpp.rs`](/snek-ffi/src/cpp.rs)):**
   - Either refuse nested `Bytes`/`String` `Type::Object` fallbacks inside `Tuple`/`Result`/`Array`/`Record`/`Enum` in `contains_unconstructible_fallback` (simplest fail-closed fix if no consumer needs them) OR make `first()` / `empty()` recursively construct `_zeroed(0)` / `_clone("")` for nested `Bytes`/`String` handles. Also reject empty enums (`variants.is_empty()`) cleanly instead of panicking in `settle()`.
   - Add positive and negative C++ generator unit tests in `snek-ffi/src/cpp/test.rs` (or `cpp.rs` tests) proving a callback returning `(Bytes, u32)` or `Result<u32, String>` never emits zero-initialized NULL handle pointers.

2. **`snek-semver` `repr(transparent)` & single-source-of-truth opacity ([`snek-semver/src/lib.rs`](/snek-semver/src/lib.rs), [`rattle-lower`](/rattle-lower)):**
   - In [`snek-semver/src/lib.rs:773-797`](/snek-semver/src/lib.rs#L773-L797), check `old_fields.len() != new_fields.len()` before zipping and report a breaking ABI change when a `repr(transparent)` struct gains or loses its non-ZST field. Add a unit test covering 1 non-ZST field <-> all-ZST.
   - Merge `is_mir2rs_opaque` (`L1128-L1166`) and `is_opaque` (`L1281-L1294`) into one shared shape-opacity function (hosted in `rattle-ir` or `rattle-lower` and called by both `rattle-lower` and `snek-semver` so `snek-semver` never re-implements `rattle-lower::safe` opacity rules by hand, keeping `snek-semver`'s minimal dependency footprint in mind). Add tests proving linear types, generics, variant ghosts, and custom `Drop` agree across `Debug` and `#[non_exhaustive]` checks.

3. **`snek-manifest` glob fix, crate discovery consolidation, and `LIBRARY` unification:**
   - Fix `CratePattern::matches` ([`snek-manifest/src/lib.rs:176-189`](/snek-manifest/src/lib.rs#L176-L189)) to require `child.len() >= prefix.len() + suffix.len()`, with unit tests for overlapping prefix/suffix (`foo*foo` vs `foo`).
   - Move `CratePattern` filesystem/tree matching and legacy `crates-dir` adaptation into [`snek-manifest`](/snek-manifest/src/lib.rs), replace the duplicated walkers/shims in `snek/src/repo.rs`, `snek-release/src/rattle.rs`, `snek/src/external.rs`, and `snek/src/ffi_publish.rs:1331-1369`, and remove `Repo::crates_dir` (`snek/src/repo.rs:34,240-298`) so exact and multi-root patterns always compute real paths.
   - Expose one canonical `LIBRARY` list (from `rattle-ir` or `snek-manifest`) reused by `rattle-ir/src/stdlib.rs`, `snek-manifest/src/lib.rs`, and `snek/src/cmd/init.rs` (removing stale `"bump"` from `init.rs`).

4. **Installer and driver polish:**
   - Strip `\r` in [`site/public/install.sh:89`](/site/public/install.sh#L89) (`sub(/\r$/, "", location)`) and add a CRLF redirect test in [`packaging/tests/install.test.sh`](/packaging/tests/install.test.sh).
   - Fix `snek/src/sandbox/test.rs:57` (`#[cfg(unix)]`, keeping it invoked inside `staged_work()` to preserve the `#844` `ETXTBSY` fix), `snek/src/sandbox.rs:111-143`, `mir2llvm/src/web/simd128.rs:102` (use `TempDir` or unlink `simd128.ll`), `snek/src/rs/bench.rs:643-648` (crate-scoped waivers + non-Linux fail-closed check), and `snek/src/hosted_llvm.rs:490-493`.

5. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:** `cargo test -p snek-ffi -p snek-semver -p snek-manifest -p snek-release -p snek -p mir2llvm`, `packaging/tests/install.test.sh`, `just fix`, and `nix develop --command just ci`.

## Related

- [Consolidate duplicated core snek/src and mir2rs plumbing](/quest/m12/consolidate-snek-core-plumbing.md) - sibling deduplication of `git`, `library.toml`, freeze/thaw, and `main.rs`

## Hosts

- linux - runs full workspace tests, `install.test.sh`, and `just ci`
- macos - verifies `macos_ld_version()` and `install.sh` on BSD `awk`
