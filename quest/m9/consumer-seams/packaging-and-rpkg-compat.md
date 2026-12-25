# [S] Harden crates.io materialization, translator cache keys, and rpkg minor compatibility

## Goal

Eliminate four concrete upgrade and build footguns for external repositories consuming `snek` (`moq-dev/kodecs`, `moq-dev/moq`): make `build.rs` fail loudly when leftover `src/generated` files do not match `mir/rpkg.sha256` (preventing silent stale builds after `snek rs materialize`), key `snek rs` caches on a build-time translator digest rather than the entire `snek` binary, replace `rattle2`-specific `just` hints in `rattle-ir/src/proof.rs` with standalone `snek` commands, and let `rattle-ir`'s `.rpkg` decoder tolerate additive metadata fields while staying strictly fail-closed on MIR semantics.

Non-goals: bundling `mirtext`/`interpret`/sandbox scripts or adding `crates_dir` (owned by [`snek-standalone`](/quest/m9/graduate/snek-standalone.md)), switching MIR downloads to R2 HTTPS (owned by [`mir-https-r2`](/quest/m9/graduate/mir-https-r2.md)), or changing `mirtext`'s emitted MIR schema version (`SCHEMA_VERSION` stays `1`).

## Plan

Decided 2026-12-25:
- ✅ Keep `src/generated/` as the crates.io materialization path and embed a machine-readable `// snek-rpkg-sha256: <64-hex>` header in materialized `src/generated/lib.rs`, with [`snek/tests/consumer/build.rs`](/snek/tests/consumer/build.rs) checking it against `mir/rpkg.sha256` on every build and failing loudly on mismatch (rejected: hiding materialized code in a separate Cargo staging crate, which complicates `cargo publish`; rejected: silently preferring stale `src/generated` as today).
- ✅ Compute a deterministic build-time `SNEK_TRANSLATOR_DIGEST` in `snek/build.rs` over `mir2rs/{Cargo.toml,src/**}`, `rattle-ir/{Cargo.toml,src/**}`, and `mir2rs-rt/{Cargo.toml,src/**}` (when present) instead of hashing `own_bytes()` in [`snek/src/rs.rs`](/snek/src/rs.rs) (rejected: hashing the entire `snek` binary, which busts every consumer's generated-Rust cache on unrelated CLI/planner edits; rejected: dropping translator identity from the cache key, which would risk stale Rust on `mir2rs` updates).
- ✅ Keep `schema_version == 1` strict and keep `#[serde(deny_unknown_fields)]` on every MIR semantic item (`Item`, `Function`, `Statement`, `Rvalue`, `Vector`, `Callee`, `Definition`, `Impl`, `Static`, `ThreadLocal`, `Constant`), while relaxing `deny_unknown_fields` only on the outer package envelope `Whole` and non-semantic `Interface` metadata structs (plus optional `schema_minor: u32`) in [`rattle-ir/src/pkg.rs`](/rattle-ir/src/pkg.rs) and [`rattle-ir/src/interface.rs`](/rattle-ir/src/interface.rs) so future additive metadata (such as `.rt` source spans in `m13`) never causes flag-day consumer breaks (rejected: bumping `SCHEMA_VERSION = 2` for additive metadata; rejected: dropping `deny_unknown_fields` on MIR bodies, which could silently ignore new instructions).

Implementation:

- **Fail-loud digest check on materialized `src/generated` ([`snek/src/rs/package.rs`](/snek/src/rs/package.rs), [`snek/tests/consumer/build.rs`](/snek/tests/consumer/build.rs)):**
  - Include the canonical `mir` digest marker in `package::packaged()` (`src/generated/lib.rs`) alongside the existing generated-file banner.
  - Update [`snek/tests/consumer/build.rs`](/snek/tests/consumer/build.rs) so when `src/generated/lib.rs` exists, it also watches `mir/rpkg.sha256` (`cargo::rerun-if-changed=mir/rpkg.sha256`), reads the committed `rpkg.json` hash from `mir/rpkg.sha256`, and panics loudly with an actionable message (`run 'snek rs materialize <crate>' or delete src/generated`) if the header digest in `src/generated/lib.rs` is missing or differs from `mir/rpkg.sha256`.
  - Keep offline crates.io builds working with zero `snek` on `PATH` because `mir/rpkg.sha256` is already required in the published `.crate` by `package::check_contents`.
- **Translator-only cache digest for `snek rs` ([`snek/src/rs.rs`](/snek/src/rs.rs), `snek/build.rs`):**
  - In `snek/build.rs` (creating it if [`snek-standalone`](/quest/m9/graduate/snek-standalone.md) has not landed yet, or extending it if present), walk sorted relative paths under `../mir2rs/{Cargo.toml,src}`, `../rattle-ir/{Cargo.toml,src}`, and `../mir2rs-rt/{Cargo.toml,src}` (if present), emitting `cargo::rerun-if-changed` for each file/dir and computing `cargo::rustc-env=SNEK_TRANSLATOR_DIGEST=<sha256>`.
  - Use `SNEK_TRANSLATOR_DIGEST` in [`snek/src/rs.rs`](/snek/src/rs.rs) instead of `own_bytes()` for the `~/.cache/snek/rs` cache key (keeping `own_bytes()` only where whole-`snek` behavior matters, such as `snek prove --check`'s host-local stamp).
- **Standalone error hints in [`rattle-ir/src/proof.rs`](/rattle-ir/src/proof.rs):**
  - Replace ``"`just fetch` gets it, or on x86-64 Linux `just mir` proves it"`` with standalone commands (`snek fetch` / `snek prove --write`) so downstream repos (`kodecs`, `moq`) see valid instructions.
- **Forward-compatible additive metadata in [`rattle-ir/src/pkg.rs`](/rattle-ir/src/pkg.rs) and [`rattle-ir/src/interface.rs`](/rattle-ir/src/interface.rs):**
  - Allow unknown additive fields on top-level `Whole` (and `Interface` metadata objects such as `Signature` / `Shape` when strictly additive) while keeping `#[serde(deny_unknown_fields)]` on every MIR semantic type in [`rattle-ir/src/pkg/wire.rs`](/rattle-ir/src/pkg/wire.rs) and rejecting any `schema_version != SCHEMA_VERSION` loudly.
- **Verification (tested, not proven):**
  - **Proven:** nothing new (Rattle proofs remain at 64-bit MIR). **Tested only:** `rattle-ir`, `snek`, and consumer package verification.
  - Add unit/integration tests covering:
    - `consumer/build.rs` succeeding offline when `src/generated/lib.rs` matches `mir/rpkg.sha256`, and failing loudly when `mir/rpkg.sha256` changes while stale `src/generated/lib.rs` remains.
    - `Package::read` accepting an unknown additive top-level metadata key on `schema_version: 1`, while still refusing `schema_version: 2` and refusing an unknown field inside a MIR `Function` or `Statement`.
    - `SNEK_TRANSLATOR_DIGEST` being a valid 64-char hex digest independent of unrelated `snek/src/` edits.
  - Run `just ci` and `snek rs verify-package` on the consumer test fixture.

## Related

- [Package snek as a standalone multi-repo toolchain](/quest/m9/graduate/snek-standalone.md) - introduces `snek/build.rs` and `crates_dir`
- [Fetch MIR and stdlib over unauthenticated HTTPS with Cloudflare R2 upload](/quest/m9/graduate/mir-https-r2.md) - complementary multi-repo MIR transport
- [Eliminate snek test translation, cross-compile, and cache-bust overhead](/quest/m9/ci-speedup/snek-test-caching-and-rt.md) - shares `snek/src/rs.rs` cache and may extract `mir2rs-rt`
- [Add accumulating .rt-spanned diagnostics and drop hardcoded closure hashes](/quest/m13/spanned-translator-diagnostics.md) - uses additive `rpkg.json` metadata without breaking older `snek` readers
