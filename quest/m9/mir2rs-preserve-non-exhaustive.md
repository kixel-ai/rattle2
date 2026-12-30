# [M] Preserve #[non_exhaustive] through mirtext, rpkg v3, snek-semver, and mir2rs

## Goal

Carry `#[non_exhaustive]` on public `.rt` enums and structs from Rattle source through [`rattle/mirtext`](/rattle/mirtext/src/interface.rt), [`rattle-ir`](/rattle-ir/src/interface.rs) (`SCHEMA_VERSION = 3` with a read-only `snek-semver::read_v2` baseline adapter), [`snek-semver`](/snek-semver/src/lib.rs), and [`mir2rs`](/mir2rs/src/boundary.rs) (`snek rs emit` and `snek rs materialize`), fail closed on unsupported per-variant `#[non_exhaustive]`, audit `snek-ffi` and `mir2llvm::web` for honest handling, and land ahead of [`snek-v0.3.0`](/quest/m19/release-snek-v0-3-0.md) so downstream repos take one `rpkg` `v1 -> v3` jump and [`moq-dev/kodecs#905`](https://github.com/moq-dev/kodecs/pull/905) deletes its `just/rattle.py` workaround immediately.

Non-goals: declaring `#[non_exhaustive]` per type in `snek.toml`, supporting per-variant `#[non_exhaustive]` (fail closed until pulled by a real consumer), adding Rust compatibility shims for `v3` packages in translators, or claiming Rattle MIR proofs over unproved `mirtext`, `rattle-ir`, `snek-semver`, or `mir2rs`.

## Plan

Decided 2026-12-30 (maintainer, `/quest-import` for [`#783`](https://github.com/kixel-ai/snek/issues/783)):
- ✅ Plan `quest/m9/mir2rs-preserve-non-exhaustive.md` (`[M]`) carrying `#[non_exhaustive]` via `rattle/mirtext` and `.rpkg` `SCHEMA_VERSION = 3` with `snek-semver` rules, and gate `quest/m19/release-snek-v0-3-0.md` on it so downstream repos take one `v1 -> v3` jump and `kodecs#905` drops its `just/rattle.py` hack immediately (rejected: cutting `v0.3.0` on v2 and deferring `#783` to `v0.4.0`; declaring `non_exhaustive` in `snek.toml`).

Verified baseline on `main`:
- Rattle already parses `#[non_exhaustive]` on enums and structs ([`rattle/thiserror/src/test.rt:5,44`](/rattle/thiserror/src/test.rt#L5)).
- [`rattle/mirtext/src/interface.rt:532-605`](/rattle/mirtext/src/interface.rt#L532-L605) (`Reader::type_item`) reads only `derive`, `derive_where`, and `repr` attributes, silently dropping `#[non_exhaustive]`; [`rattle/mirtext/src/interface.rt:356-385`](/rattle/mirtext/src/interface.rt#L356-L385) reads enum `variant.attributes()` only for docs (`docs::before`) and never checks for per-variant `#[non_exhaustive]`.
- [`rattle/mirtext/src/main.rt:34,98-102`](/rattle/mirtext/src/main.rt#L34), [`rattle-ir/src/pkg.rs:40`](/rattle-ir/src/pkg.rs#L40), and [`rattle-ir/src/interface.rs:192-227`](/rattle-ir/src/interface.rs#L192-L227) (`Shape`, `#[serde(deny_unknown_fields)]`) define `SCHEMA_VERSION = 2`. Commit `897fb7454` (`feat(rpkg)!: bump the package schema to v2`) provides the exact touchpoint checklist, including [`rattle-ir/fixtures/src/lib.rs`](/rattle-ir/fixtures/src/lib.rs), embedded [`mir2llvm/src/mir2llvm_wasm_rt.rpkg.json`](/mir2llvm/src/mir2llvm_wasm_rt.rpkg.json) and [`mir2llvm/src/mir2llvm_wide.rpkg.json`](/mir2llvm/src/mir2llvm_wide.rpkg.json), and `rattle/*/mir/{rpkg,sources}.sha256`.
- Baseline loaders and consumers decoding older schemas for release comparison only: [`snek/src/baseline.rs:88-105`](/snek/src/baseline.rs#L88-L105) (consumed by [`snek/src/ffi_publish.rs:1112-1117`](/snek/src/ffi_publish.rs#L1112-L1117), which currently matches `Baseline::First` with a hardcoded schema-1 message) and [`snek-release/src/rattle.rs:105-121,246-253,569-593`](/snek-release/src/rattle.rs#L569-L593), both calling [`snek-semver/src/lib.rs:155-216`](/snek-semver/src/lib.rs#L155-L216) (`read_v1`), documented in [`docs/proving.md` (`The package of a crate`, line 215)](/docs/proving.md#the-package-of-a-crate).
- [`mir2rs/src/boundary.rs:331-380`](/mir2rs/src/boundary.rs#L331-L380) (`wrapper`) and [`mir2rs/src/boundary.rs:464-615`](/mir2rs/src/boundary.rs#L464-L615) (`value_text`) emit exported `Opaque` and `Value` types for both `snek rs emit` and `snek rs materialize` ([`snek/src/rs/package.rs:81`](/snek/src/rs/package.rs#L81)), currently emitting only `#[derive(...)]` and `#[repr(...)]`.
- Editing `rattle/mirtext/src/` changes `mirtext`'s source hash in [`rattle/helpers.sh:13`](/rattle/helpers.sh#L13) and [`snek/src/repo.rs:1277-1302`](/snek/src/repo.rs#L1277-L1302) (used by the prebuilt ARM64/macOS stdlib bundles pinned in [`snek.toml:24-38`](/snek.toml#L24-L38)).

Implementation steps (sequence cleanly after open PRs `#766`, `#771`, and `#781` land if they are active, since they edit `mir2rs/src/boundary.rs` and `snek-semver/src/lib.rs` / `snek-release/src/rattle.rs`):

1. **Extract `is_non_exhaustive` and fail closed on variant attributes ([`rattle/mirtext/src/interface.rt`](/rattle/mirtext/src/interface.rt), [`rattle/mirtext/src/main.rt`](/rattle/mirtext/src/main.rt)):**
   - In `Reader::type_item` ([`rattle/mirtext/src/interface.rt:532-605`](/rattle/mirtext/src/interface.rt#L532-L605)), check `has(item, "non_exhaustive")` ([`rattle/mirtext/src/interface.rt:797`](/rattle/mirtext/src/interface.rt#L797)) and emit `"is_non_exhaustive": true|false` in sorted key order in the `Shape` JSON object (failing closed if `#[non_exhaustive(...)]` carries unexpected arguments).
   - In the enum variant loop ([`rattle/mirtext/src/interface.rt:361-383`](/rattle/mirtext/src/interface.rt#L361-L383)), inspect `variant.attributes()` and return an explicit error naming the enum and variant if any variant carries `#[non_exhaustive]` (never silently drop it).
   - Bump `SCHEMA_VERSION` from `2` to `3` in [`rattle/mirtext/src/main.rt:34`](/rattle/mirtext/src/main.rt#L34).

2. **Bump `rpkg` schema to `3` and add read-only `read_v2` baseline adapter ([`rattle-ir`](/rattle-ir), [`snek-semver`](/snek-semver), [`snek`](/snek), [`snek-release`](/snek-release)):**
   - Bump [`rattle-ir/src/pkg.rs:40`](/rattle-ir/src/pkg.rs#L40) `SCHEMA_VERSION` from `2` to `3` and add `pub is_non_exhaustive: bool` to `Shape` in [`rattle-ir/src/interface.rs:192-227`](/rattle-ir/src/interface.rs#L192-L227) (updating [`rattle-ir/fixtures/src/lib.rs`](/rattle-ir/fixtures/src/lib.rs) and unit tests).
   - In [`snek-semver/src/lib.rs:155-216`](/snek-semver/src/lib.rs#L155-L216), add `pub fn read_v2(json: &[u8]) -> Result<Package, String>` (for release-baseline comparison only, never called by translators) that verifies `schema_version == 2`, upgrades `schema_version` to `3`, populates `is_non_exhaustive: false` on every type shape, and runs strict `Package::read`; chain `read_v1` through the same v3 shape defaults. Decide and document pre-v3 baseline semantics explicitly: because pre-v3 `.rpkg` packages did not record `#[non_exhaustive]` (and downstream crates such as `kodecs` patched it externally via `just/rattle.py`), track whether the baseline came from pre-v3 (e.g., an explicit baseline schema/unknown flag passed to `Comparator`, matching how v1 skips unknown `c_order` comparisons) and skip the `"gained #[non_exhaustive]"` check with a release note when comparing against a schema 1/2 baseline rather than emitting a false-positive breaking bump.
   - Update all baseline loaders, consumers, and docs — [`snek/src/baseline.rs:88-105`](/snek/src/baseline.rs#L88-L105), [`snek/src/ffi_publish.rs:1112-1117`](/snek/src/ffi_publish.rs#L1112-L1117), [`snek-release/src/rattle.rs:105-121,246-253,569-593`](/snek-release/src/rattle.rs#L569-L593), and [`docs/proving.md` (`The package of a crate`, line 215)](/docs/proving.md#the-package-of-a-crate) — with distinct schema-1 vs schema-2 baseline handling and accurate notes on which fields each older schema omitted (never misreporting a schema-2 baseline as schema 1).
   - Update `Comparator` (`shape`, `fields`, `variants`) in [`snek-semver/src/lib.rs:445-745`](/snek-semver/src/lib.rs#L445-L745) with Rust semver rules for `#[non_exhaustive]`:
     - On v3-to-v3 comparisons, gaining `#[non_exhaustive]` on an enum or an all-public struct emitted as a `Value` is **breaking**; gaining it on an `Opaque` struct (which already has private fields in [`mir2rs/src/boundary.rs:372-380`](/mir2rs/src/boundary.rs#L372-L380) and cannot be constructed or exhaustively destructured externally) is non-breaking; losing `#[non_exhaustive]` is **additive** (non-breaking).
     - For `Callers::Rust` only (keeping `Callers::Foreign` in [`snek/src/ffi_publish.rs:1172`](/snek/src/ffi_publish.rs#L1172) breaking unless step 3 establishes that the foreign target preserves non-exhaustiveness): adding a variant to an enum whose `old.is_non_exhaustive` is `true` is **additive** (not breaking), and adding a public field to an all-public struct whose `old.is_non_exhaustive` is `true` is **additive** (not breaking, while keeping `#[repr(C)]` layout-change breaking checks intact); adding a variant or field to an exhaustive type remains breaking.

3. **Emit `#[non_exhaustive]` in [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs) and audit `snek-ffi` / `mir2llvm::web`:**
   - Emit `#[non_exhaustive]\n` on both `Value` types (`value_text`, [`mir2rs/src/boundary.rs:580-605`](/mir2rs/src/boundary.rs#L580-L605)) and `Opaque` wrappers (`wrapper`, [`mir2rs/src/boundary.rs:372-380`](/mir2rs/src/boundary.rs#L372-L380)) whenever `shape.is_non_exhaustive` is `true`, covering both `snek rs emit` and `snek rs materialize` (including materialized `crates.io` tarballs). Verify internal `into_mir` / `from_mir` conversions inside the generated crate compile cleanly (same-crate exhaustive match and struct construction remain valid in Rust) and `#[repr(C)]` / `#[repr(uN)]` layout checks stay unaffected.
   - Audit [`snek-ffi/src/collect.rs`](/snek-ffi/src/collect.rs) and [`mir2llvm/src/web.rs`](/mir2llvm/src/web.rs) for exported types carrying `is_non_exhaustive`: either carry non-exhaustiveness honestly in `api.json` / generated target surfaces where representable, or fail closed with a clear diagnostic naming the type when an FFI/web target cannot preserve non-exhaustiveness — never silently emit an exhaustive binding without recording it.

4. **Regenerate and upload v3 MIR packages and embedded fixtures:**
   - Following commit `897fb7454`, refresh embedded [`mir2llvm/src/mir2llvm_wasm_rt.rpkg.json`](/mir2llvm/src/mir2llvm_wasm_rt.rpkg.json) and [`mir2llvm/src/mir2llvm_wide.rpkg.json`](/mir2llvm/src/mir2llvm_wide.rpkg.json), re-prove/re-package and upload every crate's `rattle/*/mir/{rpkg,sources}.sha256` (plus affected `lines.sha256`) via `just mir --upload`, and rebuild/repin ARM64/macOS helper bundles in [`snek.toml:24-38`](/snek.toml#L24-L38) as needed so `rattle/helpers.sh` (`mirtext`) matches before cutting `snek-v0.3.0`.
   - Note: [`/quest/m21/authenticated-proved-mir-handoff.md`](/quest/m21/authenticated-proved-mir-handoff.md) will subsequently bump `SCHEMA_VERSION` from `3 -> 4`.

5. **Tests and verification (proven vs tested):**
   - **Proven:** Existing and refreshed 64-bit Rattle MIR proofs across `rattle/` via `just mir --upload`; `rattle/mirtext`, `rattle-ir`, `snek-semver`, and `mir2rs` are unproved host tooling.
   - **Tested only:**
     - Source → `mirtext` → `rattle-ir` → `mir2rs` golden and readback tests covering `#[non_exhaustive]` on `Value` enums, `Value` structs (named and tuple/unit), and `Opaque` structs across both `snek rs emit` and `snek rs materialize` (including published tarball verification).
     - Downstream external-crate compilation tests proving: (a) an exhaustive `match` on an exported `#[non_exhaustive]` enum or struct-literal construction of an exported `#[non_exhaustive]` struct fails to compile from an external crate, and (b) a wildcard `_ =>` match compiles identically before and after adding a new variant.
     - Negative refusal test proving `#[non_exhaustive]` on an individual enum variant fails closed in `rattle/mirtext` rather than silently disappearing.
     - `snek-semver`, `snek-release`, and `snek/src/ffi_publish.rs` unit tests covering `read_v1`, `read_v2` (including distinct schema-1 vs schema-2 notes and no false-positive `"gained #[non_exhaustive]"` break on pre-v3 baselines), gaining/losing `#[non_exhaustive]` on enums, all-public `Value` structs, and `Opaque` structs, adding a variant/field to an already `#[non_exhaustive]` type vs an exhaustive type under both `Callers::Rust` and `Callers::Foreign`, and `mir2rs` interpreter parity + `just ci`.

## Closes

- [mir2rs silently drops #[non_exhaustive] from exported enums](https://github.com/kixel-ai/snek/issues/783)

## Related

- [Release snek-v0.3.0 with macOS proving and universal LLVM backend fallback](/quest/m19/release-snek-v0-3-0.md) - gated on this quest so downstream repos take one `rpkg` `v1 -> v3` migration
- [Queue interface types in mirtext::print::package for unread borrowed exports](/quest/m12/mirtext-include-interface-types.md) - also edits `rattle/mirtext` and ARM64/macOS helper bundles
- [Consume authenticated MirFile header and conditional verdict --mir from kixel-ai/rattle](/quest/m21/authenticated-proved-mir-handoff.md) - subsequent `.rpkg` schema bump (`3 -> 4`)
- [Support safe in-place zeroed heap construction of large exported states in mir2rs](/quest/m9/mir2rs-zero-init-large-states.md) - open PR `#766` edits `mir2rs/src/boundary.rs`
- [Export Option refs, const-len array refs, disjoint mut-Vec borrows, and remaining borrowed struct/slice shapes in mir2rs](/quest/m9/mir2rs-export-borrowed-inputs-and-array-refs.md) - open PR `#771` edits `mir2rs/src/boundary.rs`
- [Fail closed on snek release bump policy ceilings, archive attestation, and Rattle/FFI semver coverage](/quest/m20/fail-closed-release-policy-and-semver-coverage.md) - open PR `#781` edits `snek-semver/src/lib.rs` and `snek-release/src/rattle.rs`

## Hosts

- linux - re-proves/re-packages `rattle/` crates into v3 `.rpkg.zst`, uploads to `mir.moq.dev`, and runs `just ci`
- macos - rebuilds/verifies `aarch64-darwin` `mirtext` helper bundle if helper bundles are refreshed ahead of `v0.3.0`
- x86_64
- aarch64
