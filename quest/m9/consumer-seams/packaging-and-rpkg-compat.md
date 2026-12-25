# [S] Harden crates.io materialization, translator cache keys, and rpkg metadata envelope

## Goal

Eliminate four concrete upgrade and build footguns for external repositories consuming `snek` (`moq-dev/kodecs`, `moq-dev/moq`): make `build.rs` fail loudly when leftover `src/generated` files do not match `mir/rpkg.sha256` or `snek.toml` (and make `snek` check translator freshness too), key `snek rs` caches on a build-time translator digest rather than the entire `snek` binary, replace `rattle2`-specific `just` hints in `rattle-ir/src/proof.rs` with standalone `snek` commands, and add one dedicated explicitly ignorable non-safety-critical `metadata` object on `rpkg.json`'s `Whole` envelope while preserving strict `deny_unknown_fields` on every existing safety-bearing struct.

Non-goals: bundling `mirtext`/`interpret`/sandbox scripts or adding `crates_dir` (owned by [`snek-standalone`](/quest/m9/graduate/snek-standalone.md)), switching MIR downloads to R2 HTTPS (owned by [`mir-https-r2`](/quest/m9/graduate/mir-https-r2.md)), relaxing `deny_unknown_fields` on `Interface`/`Signature`/`Shape` or MIR items, or changing `SCHEMA_VERSION` away from `1`.

## Plan

Decided 2026-12-25:
- ✅ Keep `src/generated/` as the crates.io materialization path and embed three digests in `src/generated/lib.rs`'s header (`snek-rpkg-sha256`, `snek-toml-sha256`, `snek-translator-sha256`): [`snek/tests/consumer/build.rs`](/snek/tests/consumer/build.rs) checks `mir/rpkg.sha256` and `snek.toml` offline with zero build-dependencies, while `snek rs verify-package` (and `snek` commands inspecting materialized packages) additionally checks `snek-translator-sha256` against the running `snek`'s `SNEK_TRANSLATOR_DIGEST` (rejected: checking only `mir/rpkg.sha256`, which lets stale `src/generated` slip through after `[rs]` manifest edits or `snek` upgrades; rejected: adding Cargo `[build-dependencies]` to published crates).
- ✅ Compute a deterministic build-time `SNEK_TRANSLATOR_DIGEST` in `snek/build.rs` over `mir2rs/{Cargo.toml,src/**}`, `rattle-ir/{Cargo.toml,src/**}`, and `mir2rs-rt/{Cargo.toml,src/**}` (when present) instead of hashing `own_bytes()` in [`snek/src/rs.rs`](/snek/src/rs.rs) (rejected: hashing the entire `snek` binary, which busts every consumer's generated-Rust cache on unrelated CLI/planner edits; rejected: dropping translator identity from the cache key).
- ✅ Keep `schema_version == 1` strict and keep `#[serde(deny_unknown_fields)]` on **every** existing struct (`Whole`, `Interface`, `Signature`, `Shape`, and all MIR items in [`rattle-ir/src/pkg/wire.rs`](/rattle-ir/src/pkg/wire.rs)), adding **one dedicated optional `metadata` object** on `Whole` whose keys are explicitly non-safety-critical diagnostics (such as `.rt` source spans in `m13`) so older pinned `snek` binaries never ignore safety-restricting `Interface`/`Signature`/`Shape` fields (rejected: dropping `deny_unknown_fields` on `Interface`/`Signature`/`Shape`, which would weaken [`rattle-ir/tests/pkg.rs`](/rattle-ir/tests/pkg.rs)'s `no_field_can_be_left_out_or_added` soundness guard; rejected: bumping `SCHEMA_VERSION = 2` for purely diagnostic metadata).

Implementation:

- **Fail-loud digest checks on materialized `src/generated` ([`snek/src/rs/package.rs`](/snek/src/rs/package.rs), [`snek/tests/consumer/build.rs`](/snek/tests/consumer/build.rs)):**
  - Emit machine-readable header lines (`// snek-rpkg-sha256: ...`, `// snek-toml-sha256: ...`, `// snek-translator-sha256: ...`) in `package::packaged()` for `src/generated/lib.rs` (hashing `snek.toml` and passing `SNEK_TRANSLATOR_DIGEST`).
  - Update [`snek/tests/consumer/build.rs`](/snek/tests/consumer/build.rs) so when `src/generated/lib.rs` exists, it watches both `mir/rpkg.sha256` and `snek.toml` (`cargo::rerun-if-changed=...`), verifies the committed `rpkg.json` hash and a dependency-free SHA-256 of `snek.toml` against the header in `src/generated/lib.rs`, and panics loudly with an actionable message (`run 'snek rs materialize <crate>' or delete src/generated`) on any missing or mismatched digest.
  - Keep offline crates.io builds working with zero `snek` on `PATH` and zero `[build-dependencies]` (`mir/rpkg.sha256` and `snek.toml` are already required inside `.crate` archives by `package::check_contents`). Have `package::verify` also confirm `snek-translator-sha256` matches the running `snek`'s `SNEK_TRANSLATOR_DIGEST`.
- **Translator-only cache digest for `snek rs` ([`snek/src/rs.rs`](/snek/src/rs.rs), `snek/build.rs`):**
  - In `snek/build.rs` (creating it if [`snek-standalone`](/quest/m9/graduate/snek-standalone.md) has not landed yet, or extending it if present), walk sorted relative paths under `../mir2rs/{Cargo.toml,src}`, `../rattle-ir/{Cargo.toml,src}`, and `../mir2rs-rt/{Cargo.toml,src}` (if present), emit `cargo::rerun-if-changed` for each entry, and export `cargo::rustc-env=SNEK_TRANSLATOR_DIGEST=<sha256>`.
  - Use `SNEK_TRANSLATOR_DIGEST` in [`snek/src/rs.rs`](/snek/src/rs.rs) instead of `own_bytes()` for `~/.cache/snek/rs`.
- **Standalone error hints in [`rattle-ir/src/proof.rs`](/rattle-ir/src/proof.rs):**
  - Replace ``"`just fetch` gets it, or on x86-64 Linux `just mir` proves it"`` with standalone commands (`snek fetch` / `snek prove --write`) so downstream repos (`kodecs`, `moq`) see valid instructions.
- **Dedicated non-safety-critical `metadata` envelope in [`rattle-ir/src/pkg.rs`](/rattle-ir/src/pkg.rs) and [`rattle-ir/tests/pkg.rs`](/rattle-ir/tests/pkg.rs):**
  - Add `#[serde(default)] metadata: Metadata` (an explicitly ignorable diagnostic-only map/struct) on `Whole` while keeping `#[serde(deny_unknown_fields)]` on `Whole`, `Interface`, `Signature`, `Shape`, and every struct in [`rattle-ir/src/pkg/wire.rs`](/rattle-ir/src/pkg/wire.rs). Update the doc comment in [`rattle-ir/src/pkg.rs`](/rattle-ir/src/pkg.rs) to document the single exception: `Whole.metadata` is optional and strictly non-safety-critical (diagnostics only), while any change to `program`, `interface`, or `targets` still requires bumping `SCHEMA_VERSION`.
  - Preserve [`rattle-ir/tests/pkg.rs`](/rattle-ir/tests/pkg.rs)'s `no_field_can_be_left_out_or_added` guard on `Whole`, `Interface`, `Signature`, `Shape`, and MIR items, and add a focused test verifying unknown keys inside `Whole.metadata` are accepted while unknown keys anywhere else (and `schema_version: 2`) still fail closed.
- **Verification (tested, not proven):**
  - **Proven:** nothing new (Rattle proofs remain at 64-bit MIR). **Tested only:** `rattle-ir`, `snek`, and consumer package verification.
  - Add unit/integration tests covering:
    - `consumer/build.rs` succeeding offline when `src/generated/lib.rs` matches `mir/rpkg.sha256` and `snek.toml`, and failing loudly when either `mir/rpkg.sha256` or `snek.toml` changes while stale `src/generated/lib.rs` remains.
    - `Package::read` accepting an unknown key under `Whole.metadata` on `schema_version: 1`, while still refusing `schema_version: 2` and refusing an unknown field on `Whole`, `Interface`, `Signature`, `Shape`, or any MIR `Function`/`Statement`.
    - `SNEK_TRANSLATOR_DIGEST` being a valid 64-char hex digest independent of unrelated `snek/src/` edits.
  - Run `just ci` and `snek rs verify-package` on the consumer test fixture.

## Related

- [Package snek as a standalone multi-repo toolchain](/quest/m9/graduate/snek-standalone.md) - introduces `snek/build.rs` and `crates_dir`
- [Fetch MIR and stdlib over unauthenticated HTTPS with Cloudflare R2 upload](/quest/m9/graduate/mir-https-r2.md) - complementary multi-repo MIR transport
- [Eliminate snek test translation, cross-compile, and cache-bust overhead](/quest/m9/ci-speedup/snek-test-caching-and-rt.md) - shares `snek/src/rs.rs` cache and may extract `mir2rs-rt`
- [Add accumulating .rt-spanned translator diagnostics](/quest/m13/spanned-translator-diagnostics.md) - consumes `Whole.metadata` for optional `.rt` source spans
