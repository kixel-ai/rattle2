# [M] Add [rs.features] export subsets and Display/Error emission in mir2rs

## Goal

Close the two genuine remaining crate-surface gaps in [`mir2rs`](/mir2rs) from [`#934`](https://github.com/kixel-ai/snek/issues/934) (and absorb the `Display`/`Error` portion of [`#948`](https://github.com/kixel-ai/snek/issues/948)):

1. Add `[rs.features.<name>]` export subsets in [`snek-manifest`](/snek-manifest), [`rattle-lower`](/rattle-lower), and [`mir2rs`](/mir2rs) so generated `api.rs` and `mir.rs` emit exact `#[cfg(feature = "...")]` gates across exported APIs and their reachable MIR items — letting multi-feature `crates.io` packages (`kodecs-h265`, `kodecs-h264`, `kodecs-webrtc`) omit unused decoder/encoder/session MIR when features are disabled while staying verified by feature-matrix Cargo builds and `snek-semver` / `cargo-semver-checks`.
2. Root and export eligible Rattle `core::fmt::Display` implementations through `rattle/mirtext` and `.rpkg.zst` (coordinated with the next `.rpkg` `SCHEMA_VERSION` bump above `v4`, landed in [PR #982](https://github.com/kixel-ai/snek/pull/982), and [`authenticated-proved-mir-handoff.md`](/quest/m12/authenticated-proved-mir-handoff.md) / PR `#988`) and emit `core::fmt::Display` and `core::error::Error` impls on eligible `mir2rs` types.

Non-goals: re-implementing `From`/`TryFrom` or `.rt` doc-comment forwarding (both already exist on `main` in [`mir2rs/src/boundary.rs:272, 936-937, 1266-1267`](/mir2rs/src/boundary.rs#L936-L937)), exporting generic types, generic functions, traits, or stored `FnOnce` closures (`#948`, which conflicts with [`VISION.md:30`](/VISION.md)'s native `.rt` → MIR only anti-goal), or emitting declarative `snek.toml` error strings outside Rattle source/proofs.

## Plan

Verified baseline on `main`:
- `snek-manifest` and `mir2rs/src/` currently emit zero `#[cfg(feature = "...")]` gates; every `[rs]` export and its transitive MIR closure compiles unconditionally.
- [`docs/mir2rs.md:271`](/docs/mir2rs.md) confirms `mir2rs` emits no `core::fmt::Display` or `core::error::Error` impls today.
- [`mir2rs/src/boundary.rs:936-937`](/mir2rs/src/boundary.rs#L936-L937) already emits `From` / `TryFrom`, and [`mir2rs/src/boundary.rs:272, 1266-1267`](/mir2rs/src/boundary.rs#L1266-L1267) already forwards `.rt` doc comments on functions, types, fields, and variants ([`docs/mir2rs.md:269-271`](/docs/mir2rs.md)).
- [PR #982](https://github.com/kixel-ai/snek/pull/982) bumped `.rpkg` `SCHEMA_VERSION` to `v4` on `main`, and [`authenticated-proved-mir-handoff.md`](/quest/m12/authenticated-proved-mir-handoff.md) (PR `#988`) also bumps `SCHEMA_VERSION`; the `Display` schema addition must take the next unused `SCHEMA_VERSION` (`v5`/`v6`) without colliding.

Implementation steps:

1. **Add `[rs.features.<name>]` export subsets (zero `.rpkg` schema bump):**
   - Extend [`snek-manifest`](/snek-manifest) (`[rs.features.<name>]`) to declare feature-gated export subsets (refusing unknown keys, undeclared export paths, or feature names that are not valid Cargo feature identifiers).
   - Compute per-item feature reachability in [`rattle-lower`](/rattle-lower) / [`mir2rs`](/mir2rs): items reachable from default/unconditional `[rs].exports` stay ungated; items reachable only from feature subsets `{f_1, ..., f_k}` receive `#[cfg(any(feature = "f_1", ..., feature = "f_k"))]` (or `#[cfg(feature = "f_1")]` for singletons) across both `api.rs` and `mir.rs`, guaranteeing zero `dead_code` or unresolved-symbol errors under every subset of declared features (including `--no-default-features` and `--all-features`).
   - Update [`snek-semver`](/snek-semver) so feature-subset additions/removals and moving exports between features classify accurately against `[release].policy` (and remain compatible with `[release.crates.<name>].features`).
2. **Root and emit `core::fmt::Display` and `core::error::Error` (coordinated next `.rpkg` `SCHEMA_VERSION`):**
   - Mirror the `PartialEq::eq` rooting pattern from [PR #982](https://github.com/kixel-ai/snek/pull/982): collect monomorphic/lifetime-only `Display` impls without `requires` preconditions in `rattle/mirtext`, root their formatting MIR functions, record them (and `Error` eligibility) in `Interface`, bump `SCHEMA_VERSION` by `+1` above `main` (`v5` or `v6` relative to PR `#988`), update `rattle-ir` + `snek-semver`'s read-only baseline adapter, and refresh/upload affected MIR (`just mir --upload`).
   - Emit `impl core::fmt::Display` (and `impl core::error::Error` when eligible, requiring `Debug + Display` and no conflicting impl) in [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs), formatting soundly into `core::fmt::Formatter` without unwinding across MIR.
   - File downstream migration issues in `moq-dev/moq`, `moq-dev/kodecs`, and `moq-dev/metrics` if `SCHEMA_VERSION` bumped.
3. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** `rattle/mirtext` and updated Rattle fixtures prove cleanly (`just prove --check`), including rooted `Display` MIR functions.
   - **SMT-validated (`mir2llvm-tv`):** `just tv --fast` stays green on updated `.rpkg.zst` bundles.
   - **Tested only:** add a multi-feature fixture tested across the full Cargo feature power set (`--no-default-features`, each single feature, `--all-features`) verifying omitted MIR functions do not compile under disabled features, `Display`/`Error` output matches Rattle's interpreter (plus negative controls for `Display` with `requires` or non-`Error` types), `snek-semver` / `cargo-semver-checks` feature-matrix tests, Miri, [`docs/mir2rs.md`](/docs/mir2rs.md), and `nix develop --command quest gate just ci`.

## Closes

- [mir2rs: Cargo feature-gated export subsets (#[cfg(feature = ...)]) and direct Rust crate surface emission (Display/Error, doc comments) to retire thin Rust shells](https://github.com/kixel-ai/snek/issues/934)

## Related

- [mir2rs: support exported generic types, traits, and Display/Error impls for library crates (klaw)](https://github.com/kixel-ai/snek/issues/948) - `Display`/`Error` half absorbed here; exported generics/traits remain out of scope
- [PR #982](https://github.com/kixel-ai/snek/pull/982) - landed translated opaque `PartialEq`/`Eq` and `rpkg` `v4` trait-rooting pattern
- [Consume authenticated MirFile header and conditional verdict --mir from kixel-ai/rattle](/quest/m12/authenticated-proved-mir-handoff.md) - sibling `.rpkg` `SCHEMA_VERSION` bump (PR `#988`)
- [Port mir2rs to proven native Rattle (preserving crates.io publication)](/quest/m24/rattle-mir2rs.md) - native Rattle `mir2rs` carries forward feature subsets and `Display`/`Error`

## Hosts

- linux - proves `rattle/mirtext`, runs feature-matrix Cargo/Miri/`snek-semver`/`mir2llvm-tv` tests, and runs `just ci`
- x86_64
- aarch64
