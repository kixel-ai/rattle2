# [M] Enforce fail-closed MIR freshness, sibling hashes, and materialized-source integrity

## Goal

Make it impossible for `mir2rs::build()`, `snek rs`, `snek c`, `snek js`, `snek ffi`, `snek ffi pack`, `snek test`, `snek upload --check`, or downstream consumer `build.rs` scripts to silently compile, test, materialize, pack, or publish stale MIR after `.rt`/`specs/`/`proofs/`/`snek.toml` edits, merge-skewed `mir/` files, or tampered `src/generated/*.rs` files:

1. **Full `mir/rpkg.sha256` sibling verification in `rattle-ir`:** move complete `mir/` directory verification (currently only in [`snek/src/mir.rs`](/snek/src/mir.rs)) into [`rattle-ir/src/proof.rs`](/rattle-ir/src/proof.rs) so `mir2rs::build()`, `mir2rs::write()`, `snek c`, `snek js`, and `snek ffi` all reject merge-skewed `mir/` directories.
2. **Fail-closed `mir/sources.sha256` freshness on every translation, test, materialize, pack, and upload path:** verify `.rt`, `specs/`, `lemmas/`, `proofs/`, `snek.toml`, dependencies, and the active `[rattle]` pin (including `Repo::settings`'s bundled-pin default) against `mir/sources.sha256` everywhere, with no stale bypass on `materialize`, `verify-package`, `ffi pack`, or `upload`.
3. **Full per-file integrity for materialized Rust (`src/generated/`) and `mir/sources.sha256` inclusion in `.crate` packages:** ship `mir/sources.sha256` in materialized crates, write a per-file SHA-256 manifest covering every generated `.rs` file (`lib.rs`, `mir.rs`, `api.rs`, `rt.rs`, `simd.rs`) + `snek.toml`, and verify it in both `snek rs verify-package` and consumer `build.rs`.
4. **Harden consumer `build.rs` and Windows `.gitattributes`:** fix missing `rerun-if-env-changed=PATH`/`XDG_CACHE_HOME`, missing `EXE_SUFFIX` (`snek.exe`), fragile `here.file_name()` crate naming, and silent `src/generated/` override in Git checkouts; fail closed on missing `-text` git attribute in `snek prove --write`.

Non-goals: bumping `.rpkg.zst` `SCHEMA_VERSION` (owned by [`rpkg-v2-interface-and-mir2rs-soundness.md`](/quest/m12/rpkg-v2-interface-and-mir2rs-soundness.md)), removing `Repo::settings`'s bundled `[rattle]` pin default (preserved per [`quest/m20/README.md`](/quest/m20/README.md)), or rewriting `snek ffi pack` from Python to Rust (owned by [`pure-rust-snek-ffi-pack.md`](/quest/m20/pure-rust-snek-ffi-pack.md)).

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`, PR `#659`):
- ✅ Verify freshness via the existing `mir/rpkg.sha256` + `mir/sources.sha256` cryptographic binding rather than embedding `sources.sha256` inside `rpkg.json`, preserving content-addressed `.rpkg.zst` deduplication on `mir.moq.dev` and avoiding a schema bump (rejected: embedding source hashes inside `rpkg.json`, which breaks dedup and forces repo-wide MIR regeneration before freshness checks can land).
- ✅ Keep `Repo::settings`'s bundled `[rattle]` pin default (respecting `m20`'s settled decision for repos like `moq-dev/metrics`), and enforce freshness against the resolved active pin so upgrading `snek` to a new bundled Rattle commit fails closed on stale MIR instead of silently translating old MIR (rejected: requiring explicit `[rattle]` in every root `snek.toml`).
- ✅ Include `mir/sources.sha256` in materialized `.crate` packages (reversing `snek/src/rs/package.rs:163-171`) and require `SNEK_ALLOW_MATERIALIZED=1` for `src/generated/` in non-packaged Git checkouts (`!Cargo.toml.orig`) so stale local `src/generated/` directories can never silently override `snek rs emit` (rejected: leaving `src/generated/` silently authoritative in Git checkouts with only a prose warning in `docs/proving.md`).

Implementation steps:

1. **Unify `mir/rpkg.sha256` sibling-hash checking in [`rattle-ir/src/proof.rs`](/rattle-ir/src/proof.rs):**
   - Move full-directory `mir/rpkg.sha256` verification from [`snek/src/mir.rs:42-77`](/snek/src/mir.rs#L42-L77) into `rattle_ir::proof::committed` (checking every file in `mir/` against `mir/rpkg.sha256` and requiring `sources.sha256` to be present and hashed).
   - Call `proof::committed` from `proof::package`, `mir2rs::build()`, `mir2rs::write()`, and `mir2llvm::library::module` so every consumer refuses merge-corrupted `mir/` folders.

2. **Enforce `ensure_fresh` across all `snek` commands and `mir2rs::build()`:**
   - Wire full `affected::is_stale` / `ensure_fresh` (checking `.rt`, `specs/`, `lemmas/`, `proofs/`, `snek.toml`, transitive dependencies, and the active resolved `[rattle]` pin against `mir/sources.sha256`) into:
     - Unconditionally (no bypass): `snek rs materialize`, `snek rs verify-package`, `snek ffi pack` (both input crate(s) AND generated glue crates + `snek.toml` inside `sources.sha256`), and `snek upload --check`.
     - Fail-closed by default (opt-out only via explicit `--allow-stale-mir` for local debugging): `snek rs emit`, `snek c`, `snek js`, `snek ffi`, and `snek test`.
   - Fix [`snek/src/js.rs`](/snek/src/js.rs) `texts()` to use full `ensure_fresh` rather than hashing only `.rt` entries listed in `sources.sha256` (which misses `specs/`, `proofs/`, `snek.toml`, new `.rt` files, and `[rattle]` pin bumps).
   - Fix [`snek/src/affected.rs`](/snek/src/affected.rs) non-proving external-dep staleness check to reject extra/removed external dependency lines instead of matching only a single suffix line and blindly stripping `bundle::CRATES`.
   - Make `snek rs emit --out DIR` write atomically and clean stale files in `DIR` (matching `mir2rs::build()` and `materialize()`).
   - In [`mir2rs/src/config.rs`](/mir2rs/src/config.rs), emit `cargo::rerun-if-changed` for `mir/sources.sha256` and every local source file listed in it, and verify local file digests against `mir/sources.sha256` during `mir2rs::build()`.

3. **Materialized `.rs` per-file SHA-256 verification and `consumer/build.rs` hardening ([`snek/src/rs/package.rs`](/snek/src/rs/package.rs), [`snek/tests/consumer/build.rs`](/snek/tests/consumer/build.rs), [`docs/proving.md`](/docs/proving.md)):**
   - Update `snek rs materialize` to emit a per-file SHA-256 checksum table (in `src/generated/manifest.sha256` or header lines in `src/generated/lib.rs`) covering every file in `src/generated/` (`lib.rs`, `mir.rs`, `api.rs`, `rt.rs`, `simd.rs`, `snek.toml`) and update `snek rs verify-package` (`check_contents`) to **require** `mir/sources.sha256` inside the `.crate` tarball and verify all generated-file hashes + freshness.
   - Harden [`snek/tests/consumer/build.rs`](/snek/tests/consumer/build.rs) (and consider exposing a tiny zero-dependency `snek-build` helper or validating the canonical template in `verify-package`):
     - Emit `cargo::rerun-if-env-changed=PATH` and `XDG_CACHE_HOME` on both emit and packaged branches, and probe `format!("snek{}", std::env::consts::EXE_SUFFIX)` so Windows tracks `snek.exe`.
     - Derive the Rattle crate name from `snek.toml` / `CARGO_PKG_NAME` instead of `here.file_name()`.
     - Verify every file's SHA-256 against `src/generated/manifest.sha256` (catching hand-edits or `rustfmt` corruption in `mir.rs`/`api.rs`/`rt.rs`/`simd.rs`).
     - In non-packaged Git checkouts (`!here.join("Cargo.toml.orig").exists()`), fail closed if `src/generated/` exists unless `SNEK_ALLOW_MATERIALIZED=1` is set (which `snek rs verify-package` and `snek release` set explicitly), and fail if `snek` is missing from `PATH` when `SNEK_ALLOW_MATERIALIZED=1` is set in a checkout.
   - Check `git check-attr text` on `crates_dir` during `snek prove --write` and fail closed with a clear fix (`rattle/** -text` in `.gitattributes`) when `-text` is missing, eliminating the Windows CRLF hash-mismatch trap.
   - Update [`snek/src/rs/cache.rs`](/snek/src/rs/cache.rs) to seal `sums` with a self-digest so truncated cache entries miss cleanly, and update [`snek/src/sandbox.rs`](/snek/src/sandbox.rs) `image_tools` to hash `LIBURING_INCLUDE`/`LIBURING_LIB`, `ld --version`, and `cargo --version`.

4. **Verification (proven vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged.
   - **Tested only:** Add negative tests covering: (a) editing a `.rt`/`specs/`/`proofs/`/`snek.toml` file without re-proving fails closed in `mir2rs::build()`, `snek rs emit`/`materialize`/`verify-package`, `snek c`, `snek js`, `snek ffi`, `snek ffi pack`, `snek test`, and `snek upload --check`, (b) merge-corrupted `mir/` fails in `rattle_ir::proof::package` and `mir2rs::build()`, (c) modifying a byte inside `src/generated/mir.rs` fails consumer `build.rs` and `verify-package`, (d) leaving `src/generated/` in a Git checkout without `SNEK_ALLOW_MATERIALIZED=1` fails consumer `build.rs`, and (e) missing `.gitattributes` `-text` fails `snek prove --write`. Update [`docs/proving.md`](/docs/proving.md) and run `just ci`.

## Related

- [Fail closed on snek release bump policy ceilings, archive attestation, and Rattle/FFI semver coverage](/quest/m20/fail-closed-release-policy-and-semver-coverage.md) - consumes the unified freshness checker in `snek-release`
- [Rewrite snek ffi pack in pure Rust and make it standalone in external repos](/quest/m20/pure-rust-snek-ffi-pack.md) - sibling `snek ffi pack` work

## Hosts

- linux - runs `just ci` and consumer materialization/packaging tests
