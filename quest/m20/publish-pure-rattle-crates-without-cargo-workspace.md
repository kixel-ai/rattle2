# [L] Publish pure-Rattle (snek.toml-only) crates to crates.io without a checked-in Cargo workspace

## Goal

Allow pure-Rattle repositories with zero checked-in `Cargo.toml` or `.rs` files to declare `crates.io` publication metadata in `snek.toml` (including `[[bin]]` targets and `[foreign]` C/asm or built assets from [`#941`](https://github.com/kixel-ai/snek/issues/941) Part 3), synthesize reproducible scratch Cargo packages via `mir2rs`, gate releases with `snek-semver` + `cargo-semver-checks` + offline `cargo package` verification, bump versions directly in `snek.toml`, and publish to `crates.io` inside native-Rattle `rattle/snek_release`.

Non-goals: implementing this in Rust `snek-release` ahead of `m24` Wave 4 (avoids throwaway Rust work before [`rattle-snek-release.md`](/quest/m24/rattle-snek-release.md) replaces `snek-release/`), dropping support for checked-in hybrid Cargo+Rattle workspaces (including checked-in `[[bin]]` and `proc-macro` crates, whose existing `snek-release` support `rattle/snek_release` inherits in Wave 4), or retiring a downstream repo's checked-in Cargo workspace before release and reproducibility parity is verified.

## Plan

Target architecture (after `m24` Wave 4 lands `rattle/snek_release`):
- Wave 4's [`rattle-snek-release.md`](/quest/m24/rattle-snek-release.md) parity port inherits existing `snek-release` behavior, which discovers crates via `cargo metadata`, expects an enclosing `Cargo.toml` `[package]` for `snek rs materialize` (`src/generated/lib.rs`), and handles `[[bin]]` and `proc-macro` crates only when a checked-in Cargo workspace exists.
- The gap from [`#945`](https://github.com/kixel-ai/snek/issues/945) and [`#941`](https://github.com/kixel-ai/snek/issues/941) Part 3 is publishing pure-Rattle crates (`snek.toml` only, zero checked-in `Cargo.toml` or `.rs` files) — including `[[bin]]` targets, `[foreign]` C/asm sources, and compiled preload assets — by synthesizing canonical scratch Cargo packages via `rattle/mir2rs` and bumping versions directly in `snek.toml`.
- Kept as one `[L]` registry-contract quest (split into staged implementation PRs once unblocked after Wave 4 and `m20` consumer pull) because the `snek.toml` publish schema, canonical scratch Cargo synthesis, `snek.toml` version bumping, and offline verification form one end-to-end `crates.io` publication contract.

Implementation steps (in native-Rattle `rattle/snek_release` and `rattle/snek_bin`):

1. **Pure-Rattle `crates.io` publish schema in `snek.toml`:**
   - Extend `rattle/snek_manifest` and `rattle/snek_release` so `[rs]` / `[release]` in `snek.toml` can declare canonical `crates.io` metadata (crate name, version, edition, `rust-version`, description, license, repository, readme, keywords/categories, Cargo feature sets, `crates.io` dependency version mappings, optional `[[bin]]` / `cargo binstall` metadata, and declared `[foreign]` C/asm or built-asset inputs from `#941` Part 3).
   - Fail closed on missing required `crates.io` fields, undeclared or escaping `[foreign]`/asset paths, or conflicting `Cargo.toml` `[package]` / `[workspace.metadata.release]` tables.
2. **Reproducible scratch Cargo synthesis (`mir2rs` / `snek rs materialize`):**
   - Synthesize a canonical temporary Cargo package (`Cargo.toml`, `src/lib.rs` and/or `src/main.rs`, `mir2rs`-generated sources + `mir2rs-rt`, plus declared `[foreign]` C/asm / `build.rs` / embedded assets) in a scratch directory outside the repository checkout.
   - Canonicalize field ordering, relative paths, and archive metadata so repeated runs over identical Rattle MIR and `snek.toml` inputs produce byte-identical `.crate` archives and checksums across hosts.
3. **End-to-end `snek release {plan, bump, publish}` without a Cargo workspace:**
   - Keep the fast fail-first millisecond gate: check MIR freshness and diff `.rpkg.zst` interfaces via `rattle/snek_semver` against the last released tag's `mir/rpkg.sha256` and `snek.toml` before touching `rustc`.
   - Synthesize scratch Cargo packages for changed crates, run cached shared-rustdoc + parallel `cargo-semver-checks` against published `crates.io` baselines (preserving `[[bin]]` and `proc-macro` target rules), and enforce `CheckedPlan` `[release].policy` / `--max` ceilings.
   - Update `snek release bump` to bump versions and inter-crate dependency requirements directly in `snek.toml` using format-preserving `rattle/snek_toml::DocumentMut` while keeping hybrid Cargo+Rattle workspaces intact.
   - Verify each synthesized package offline via `snek rs verify-package` (`cargo package` + clean external consumer Cargo project build and dependency resolution), and run staged `cargo publish` with `--archive` checksum/manifest verification, OIDC Trusted Publishing, and resume/rollback safety.
4. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** pure manifest validation, canonical `Cargo.toml` synthesis, `snek.toml` `DocumentMut` version bumping, `.crate` archive verification, and `rattle/snek_semver` diffing inside `rattle/snek_release` prove panic-free, memory-safe, and syscall-free; hosted publish orchestration proves conditional on declared external runtime/process axioms.
   - **Tested only:**
     - End-to-end pure-Rattle fixture repository (zero checked-in `Cargo.toml` or `.rs` files, exercising a library crate, a `[[bin]]` crate, and a `[foreign]`-backed crate) running `snek release plan --json`, `snek release bump` (`snek.toml` diff), offline `verify-package` + clean external Cargo consumer resolution, and mock-registry staged publish.
     - Byte-reproducibility check confirming repeated synthesis produces identical `.crate` checksums, plus negative controls rejecting missing metadata, policy-ceiling violations, undeclared `[foreign]`/asset files, and tampered `--archive` tarballs.
     - Run `just fix`, `just docs`, and `nix develop --command quest gate just ci`.

## Waiting

- moq-dev/moq or moq-dev/kodecs: migrate off `release-plz` onto `snek release` before starting new `m20` feature work, matching the `m20` consumer-pull freeze recorded in [`/quest/m20/README.md`](/quest/m20/README.md). Check downstream issue or PR activity (`moq-dev/moq#15066`, `moq-dev/kodecs#942`) before clearing this wait.
- kixel-ai/snek: [`rattle-snek-release.md`](/quest/m24/rattle-snek-release.md) (`m24` Wave 4) lands native-Rattle `rattle/snek_release` on `main` so pure-Rattle workspace-less publishing is implemented once in native Rattle instead of as throwaway Rust `snek-release` code (kept here rather than `## Required` because `m20` precedes `m24`). Check that `rattle/snek_release/` exists on `main` and `quest/m24/rattle-snek-release.md` is closed/deleted before clearing this wait.

## Closes

- [snek release: publish pure-Rattle (snek.toml-only) crates to crates.io via mir2rs without a checked-in Cargo workspace](https://github.com/kixel-ai/snek/issues/945)

## Related

- [Support interposition cdylibs (LD_PRELOAD/DYLD), include_bytes! asset staging, and binary/foreign crates.io publishing](https://github.com/kixel-ai/snek/issues/941) - Part 3 (`[[bin]]` and `[foreign]` materialization for `crates.io` publication) is folded here
- [Port snek-release and snek ffi publish to native Rattle](/quest/m24/rattle-snek-release.md) - prerequisite Wave 4 native-Rattle parity port (`rattle/snek_release`) that this quest builds on once unblocked

## Hosts

- linux - proves `rattle/snek_release`, runs pure-Rattle `snek release` + offline `cargo package` / `cargo-semver-checks` fixtures, and runs `just ci`
- macos - verifies reproducible scratch `.crate` synthesis and offline package verification on Apple Silicon
- x86_64
- aarch64
