# [M] Port snek-release and snek ffi publish to native Rattle

## Goal

Port [`snek-release`](/snek-release/src) (13,509 prod LOC: `snek release {plan, bump, publish}`, `CheckedPlan` typestate, `[release]` phase ceilings, cached shared-rustdoc + parallel `cargo-semver-checks`, `Cargo.toml` surgical bumps, offline `verify-package`, `.crate` archive verification, OIDC Trusted Publishing) and [`snek/src/ffi_publish.rs`](/snek/src/ffi_publish.rs) (`snek ffi publish` for npm, PyPI, Maven/Gradle, Go, Swift, and web) into native Rattle (`rattle/snek_release`), keeping `crates.io` and multi-ecosystem FFI package publication 100% intact with zero Rust host code.

Non-goals: deleting Rust `snek-release` yet (kept until Wave 5 cutover so no throwaway Rust↔Rattle `rattle-ir`/`snek-manifest` bridge is built across hosted `git`/`cargo`/`curl` runners), replacing external registry CLIs (`cargo`, `cargo-semver-checks`, `npm`, `uv`/`twine`, Gradle/Maven, `gh`, `git`, `curl`), or adding new release features outside existing `m20` specs (pure-Rattle `snek.toml`-only `crates.io` publishing without a checked-in Cargo workspace is tracked separately in [`publish-pure-rattle-crates-without-cargo-workspace.md`](/quest/m20/publish-pure-rattle-crates-without-cargo-workspace.md)).

## Plan

Verified baseline on `main`:
- [`snek-release`](/snek-release/src) has 20 prod files (13,509 LOC) + 7 test files (7,014 LOC), depending on `rattle-ir`, `snek-semver`, `snek-manifest`, `toml`/`toml_edit`, `serde_json`, `semver`, `tar`, `flate2`, `zstd`, `sha1`/`sha2`, and spawning `git`, `cargo`, `cargo-semver-checks`, and `curl`.
- `snek/src/ffi_publish.rs` (3,533 LOC) uses `roxmltree`, `zip`, `tar`, `flate2`, `base64`, `semver`, `git`, `curl`, and platform CLIs — all of which are now provided by `rattle/snek_archive`, `rattle/snek_toml`, `rattle/snek_json`, `rattle/sha256`, and portable `std::process::Command`.
- Keep `rattle/snek_release` cleanly decoupled from translator digests so release-tooling edits never invalidate MIR or Rust caches.

Implementation steps:

1. **Port `snek-release` (`rattle/snek_release`):**
   - Port pure planning, `CheckedPlan` typestate, `[release]` / `[release.crates.*]` policy validation, `Cargo.toml` format-preserving edits (via `rattle/snek_toml::DocumentMut`), `.crate` tarball inspection/verification (via `rattle/snek_archive`), and semver-ceiling enforcement (via `rattle/snek_semver`) under zero-syscall `Allows.antt` modules.
   - Port `git` isolation helper (stripping `GIT_*` + `GIT_NO_REPLACE_OBJECTS=1`), cached shared-rustdoc + parallel `cargo-semver-checks` runner, materialized-crate `verify-package`, and `cargo publish` / OIDC orchestration using portable `std::process::Command` and `curl`.
2. **Port `snek ffi publish` (`rattle/snek_release::ffi_publish`):**
   - Port per-ecosystem publishers (`npm`, `pypi`, `maven` using `rattle/snek_archive::maven_xml`, `go`, `swift`, `verify`) and `api.json` baseline lock checks, reusing the shared isolated `git` and hardened `curl` helpers, and port `snek-release` / `ffi_publish` negative-control tests (ceiling refusals, corrupt `--archive`, tampered manifest, bad Maven XML) into native Rattle `#[test]` suites so deleting Rust `snek-release/` loses zero coverage.
3. **Differential & end-to-end verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** pure planning/semver/archive/TOML-edit modules prove panic-free, memory-safe, and syscall-free; the hosted publish driver proves conditional on `calls_with_children` external runtime axioms.
   - **Tested only:**
     - Run every `snek-release` and `ffi_publish` unit/integration fixture differentially against Rust `snek-release` (`plan --json`, `bump --dry-run` / scratch worktree diffs, `--archive` integrity refusal, `--max` ceiling enforcement, Maven XML parsing, and mock-registry publish flows).
     - Verify an offline `snek release bump` + `snek rs verify-package` roundtrip on a materialized `crates.io` crate (`snek/tests/consumer`).
     - Run `just fix`, `just docs`, and `nix develop --command just ci`.

## Required

- [Port snek-semver and snek-ts to proven native Rattle](/quest/m24/rattle-snek-semver-and-ts.md) - provides `rattle/snek_semver`
- [Expand mir2llvm hosted runtime syscall parity and portable Command on Linux and macOS](/quest/m24/hosted-syscall-parity-and-portable-command.md) - provides portable `Command` + `current_dir` for `git`, `cargo`, `cargo-semver-checks`, `curl`, and registry CLIs

## Related

- [Publish pure-Rattle (snek.toml-only) crates to crates.io without a checked-in Cargo workspace](/quest/m20/publish-pure-rattle-crates-without-cargo-workspace.md) - follow-on `m20` feature adding pure-Rattle workspace-less `crates.io` publishing on top of this parity port
- [Wire rs, c, js, ffi, tv, release, build, run, and test into native-Rattle snek](/quest/m24/rattle-snek-cli-backends-and-test.md) - wires `rattle/snek_release` into `snek release` and `snek ffi publish`

## Hosts

- linux - proves `rattle/snek_release`, runs differential release/publish fixtures, and runs `just ci`
- x86_64
- aarch64
