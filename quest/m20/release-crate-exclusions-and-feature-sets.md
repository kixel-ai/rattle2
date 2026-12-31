# [M] Support per-crate release exclusions and semver feature sets in snek-release

## Goal

Add `[release.crates.<name>]` to root `snek.toml` supporting `release = false` (excluding unpublished/parked `publish = true` crates from release planning, bumping, and publishing) and `features = [["default"], ["session"]]` (explicit per-crate semver feature-set matrices so non-`_` internal features such as `internals`, `fuzz`, and `#[doc(hidden)] decode` stay outside the stable semver contract), unblocking `moq-dev/kodecs`'s migration off `release-plz` ([`moq-dev/kodecs#942`](https://github.com/moq-dev/kodecs/issues/942)).

Non-goals: adding compatibility shims for `.release-plz.toml`, silently ignoring unknown crate or feature names, or allowing non-excluded releasable crates to depend on unpublished excluded crates.

## Plan

Decided 2026-12-31 (maintainer, `/quest-import` for [`#819`](https://github.com/kixel-ai/snek/issues/819), real downstream consumer pull from [`moq-dev/kodecs#942`](https://github.com/moq-dev/kodecs/issues/942) satisfying the `m20` pull-gate):
- ✅ Add per-crate `[release.crates.<name>]` tables in root `snek.toml` (`release = false`, `features = [["default"], ["session"]]`) with strict fail-closed validation in `Workspace::validate()` and per-feature-set rustdoc caching and checking (rejected: top-level `exclude = [...]` + `[release.features]`; forcing `kodecs` to rename internal features to `_*` and flip `publish = false` on parked crates).

Verified baseline on `main`:
- [`snek-manifest/src/lib.rs:791-808`](/snek-manifest/src/lib.rs#L791-L808) defines `Release` (`#[serde(deny_unknown_fields, rename_all = "kebab-case")]`) with `groups`, `post_bump`, `check`, `policy`, and `ffi`, with no per-crate config.
- Every `.publish` reader across `snek-release` treats `krate.publish` unconditionally as releasable, including [`plan.rs:287,522`](/snek-release/src/plan.rs#L287), [`publish.rs:152-248,274,438`](/snek-release/src/publish.rs#L152-L248), [`order.rs:25`](/snek-release/src/order.rs#L25), [`scope.rs:185-197`](/snek-release/src/scope.rs#L185-L197), [`bump.rs:553`](/snek-release/src/bump.rs#L553), [`api.rs:580`](/snek-release/src/api.rs#L580), and [`workspace.rs:518,554,588`](/snek-release/src/workspace.rs#L518) (`path_edges`, `dev_edges`, etc.; `workspace.rs:277` parses the field).
- [`snek-release/src/rustdoc.rs:64-80`](/snek-release/src/rustdoc.rs#L64-L80) builds a single rustdoc JSON per crate using all non-`_` features into `side.target/doc/<lib>.json`, and [`snek-release/src/api.rs:475-525`](/snek-release/src/api.rs#L475-L525) diffs all non-`_` features.

Implementation steps:

1. **Extend `snek-manifest::Release` with `[release.crates.<name>]`:**
   - In [`snek-manifest/src/lib.rs:791-808`](/snek-manifest/src/lib.rs#L791-L808), add `#[serde(default)] pub crates: BTreeMap<String, CrateRelease>` where `CrateRelease` (`#[serde(deny_unknown_fields, rename_all = "kebab-case")]`) holds:
     - `pub release: Option<bool>` (defaults to `true` when omitted; `Some(false)` excludes the crate from release planning/bumping/publishing)
     - `pub features: Option<Vec<Vec<String>>>` (ordered list of feature sets to check for semver; each inner list names the exact features enabled with `--no-default-features` except `"default"` which enables Cargo default features — reject empty outer `[]` and duplicate sets/names fail-closed).
   - Keep `snek-manifest` pure and dependency-free; add unit tests for parsing and `deny_unknown_fields` rejection.
2. **Centralize releasability and enforce fail-closed validation in `Workspace`:**
   - Add a single releasable-crate helper (e.g. `Workspace::is_releasable(&self, name: &str) -> bool` / `Crate::is_releasable`) preserving the distinction between `publish = false` and `release = false` for clear error messages, and audit/migrate **every** `.publish` reader across `snek-release` (including `plan.rs:522` and `workspace.rs:518,554,588` — especially `path_edges`, so `bump.rs:137` never indexes a missing `published[&dep.package]` key and panics).
   - In `Workspace::validate()` ([`snek-release/src/workspace.rs:487-568`](/snek-release/src/workspace.rs#L487-L568)), fail closed on:
     - Unknown crate names in `[release.crates.<name>]`
     - Setting `release = false` on a crate that is already `publish = false` (fail closed on redundant/contradictory config)
     - Listing an excluded (`release = false`) crate in `[release].groups`, `[release].policy`, CLI `--package`, or an explicit `publish` batch
     - Any non-excluded releasable crate having a normal, build, or **versioned `[dev-dependencies]`** path dependency (`Workspace::dev_edges` at [`snek-release/src/workspace.rs:574`](/snek-release/src/workspace.rs#L574)) on an unpublished excluded crate (suggesting making the dev-dependency path-only, as `order.rs` already does, since Cargo retains versioned dev-dependencies when packaging)
     - Unknown feature names in `features` (validate every feature name against the current crate's `Cargo.toml` `[features]` table, treating `"default"` per Cargo's rules and rejecting unknown names explicitly).
3. **Support multi-feature-set rustdoc, baseline caching, and semver checking:**
   - In [`snek-release/src/rustdoc.rs`](/snek-release/src/rustdoc.rs), key both in-flight rustdoc output paths and `~/.cache/snek/release/rustdoc` baseline entries by the normalized feature set so multiple sets for one crate (e.g. `[["default"], ["session"]]`) never clobber `side.target/doc/<lib>.json` or collide in cache.
   - Handle baseline-missing features cleanly: when a configured feature set names a feature that does not exist in the published baseline's `Cargo.toml` (e.g., a crate adds `session` and configures `[["default"], ["session"]]` in the same release), report the new feature as an additive change and skip building the baseline rustdoc for that set instead of failing with a Cargo unknown-feature error.
   - Run `cargo-semver-checks`, `surface::added`, and `rustdoc::exposed` for every configured feature set present in both baseline and current, and aggregate breaks/additions cleanly (labeling which feature set reported each break/addition).
   - In [`snek-release/src/api.rs:475-525`](/snek-release/src/api.rs#L475-L525), when `[release.crates.<name>].features` is configured, scope `api::features()` gating to features covered by the configured sets (keeping omitted internal/pre-release features like `internals`, `fuzz`, and `decode` outside the stable semver contract; keep existing all-non-`_` behavior when `features` is omitted).
4. **Docs and verification (proven vs SMT-validated vs tested):**
   - Document `[release.crates.<name>]` (`release` and `features`) in [`docs/proving.md`](/docs/proving.md) (or wherever `[release]` is documented).
   - **Proven / SMT-validated:** unchanged (release/semver orchestration is tested only; Rattle MIR proofs and `mir2llvm-tv` are untouched).
   - **Tested only:** add unit + integration tests in `snek-manifest` and `snek-release/tests/` covering:
     - Excluded `publish = true` crate skipped by `plan`, `bump`, and `publish` (never `step.first`, and no `bump.rs` panic on `path_edges`)
     - Negative controls refusing unknown crate names, excluded crate in `groups`/`policy`/`--package`, releasable crate depending on unpublished excluded crate via normal, build, or versioned dev-dependency, unknown feature names, and empty `features = []`
     - Multi-feature-set crate (`[["default"], ["session"]]`) catching a break in `"session"` while ignoring changes behind an unconfigured `internals`/`fuzz` feature, a newly added configured feature missing from the published baseline (reported as additive, no baseline build error), plus baseline cache isolation across feature sets
     - `cargo test -p snek-manifest -p snek-release` and `just ci`.

## Closes

- [snek-release: support per-crate release exclusions and semver feature-set selection](https://github.com/kixel-ai/snek/issues/819)

## Related

- [`moq-dev/kodecs#942`](https://github.com/moq-dev/kodecs/issues/942) - downstream consumer pull unblocked by this quest
- [Support multi-root crates patterns and hyphenated directories](/quest/m9/multi-root-and-hyphenated-crates.md) - companion blocker for `moq-dev/kodecs` adoption

## Hosts

- linux - runs `snek-release` rustdoc and `cargo-semver-checks` integration tests and `just ci`
