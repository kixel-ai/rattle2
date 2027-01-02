# [M] Support library.toml multi-crate packages in snek rs materialize and verify-package

## Goal

Extend `snek rs materialize`, `snek rs verify-package`, and the consumer `build.rs` materialization verification checks ([`snek/tests/consumer/build.rs`](/snek/tests/consumer/build.rs)) to accept `library.toml` multi-crate folders (matching already-working `snek rs emit`) — recording every member crate's `mir/rpkg.sha256`, `mir/sources.sha256`, and `library.toml` digests in `manifest.sha256` and verifying offline `.crate` tarballs without `snek` on `PATH` — reversing the 2026-12-28 single-crate limit in [`quest/m9/README.md:32`](/quest/m9/README.md) on concrete `kixel-ai/kixel` consumer pull.

Non-goals: modifying `snek-release/src/rattle.rs:367-406` discovery while `m20` remains frozen behind downstream `release-plz` migration ([`quest/m20/README.md:33`](/quest/m20/README.md)) — `snek-release` integration follows once `m20` unfreezes or in `rattle/snek_release`; or replacing cross-crate independent `crates.io` linking ([`mir2rs-cross-crate-linking-spike.md`](/quest/m23/mir2rs-cross-crate-linking-spike.md)).

## Plan

Verified baseline on `main`:
- `snek rs emit` already handles `Target::Library` via `library_rust()` ([`snek/src/rs.rs:132, 446-485`](/snek/src/rs.rs#L132)), sharing one cache entry and unified Rust type identity across member crates.
- `snek rs materialize` ([`snek/src/rs.rs:148-153`](/snek/src/rs.rs#L148-L153)) and `snek rs verify-package` ([`snek/src/rs.rs:166-171`](/snek/src/rs.rs#L166-L171)) explicitly bail on `Target::Library`.
- [`snek/src/rs/package.rs:29-62, 186-215`](/snek/src/rs/package.rs#L29-L62) (`packaged`, `check_contents`) and [`snek/tests/consumer/build.rs:11-45`](/snek/tests/consumer/build.rs#L11-L45) assume a single `snek.toml` + `mir/rpkg.sha256` + `mir/sources.sha256` per materialized package.
- [`snek-release/src/rattle.rs:367-406`](/snek-release/src/rattle.rs#L367-L406) also assumes single-crate discovery, but [`quest/m20/README.md:33`](/quest/m20/README.md) freezes new `m20` `snek-release` features until `moq`/`kodecs` migrates off `release-plz`.

Implementation steps:

1. **Extend `snek/src/rs.rs` and `snek/src/rs/package.rs` for `Target::Library`:**
   - Accept `Target::Library { folder }` in `Task::Materialize` and `Task::VerifyPackage` ([`snek/src/rs.rs:146-184`](/snek/src/rs.rs#L146-L184)), validating MIR freshness (`ensure_named_fresh`) across every member crate declared in `library.toml` before calling `library_rust()`.
   - Extend `package::packaged` and `manifest.sha256` ([`snek/src/rs/package.rs:29-65`](/snek/src/rs/package.rs#L29-L65)) to record `library.toml` plus every member crate's `snek.toml`, `mir/rpkg.sha256`, `mir/sources.sha256`, and any `stand-ins.axioms` / `imports.axioms` deterministically (preserving the existing single-crate format untouched for `Target::Crate` packages).
   - Stamp accurate provenance banners across all member crates (marking `CONDITIONAL` whenever *any* member declares stand-ins or foreign imports).
   - Extend `check_contents` ([`snek/src/rs/package.rs:186-215`](/snek/src/rs/package.rs#L186-L215)) so `cargo package` / `verify-package` enforces that the `.crate` tarball includes `library.toml` and every member's `snek.toml`, `mir/{rpkg,sources}.sha256`, axioms, and Rattle sources (`src`, `specs`, `lemmas`, `proofs`) and passes offline `cargo check --offline` + `cargo test --offline` with `snek` removed from `PATH`.
2. **Update consumer `build.rs` verification & docs:**
   - Update [`snek/tests/consumer/build.rs`](/snek/tests/consumer/build.rs) (and [`docs/proving.md`](/docs/proving.md) / [`docs/mir2rs.md`](/docs/mir2rs.md)) so materialized `library.toml` packages verify every member's digests and `manifest.sha256` cleanly in `build.rs`.
   - File a short cross-reference note (or follow-up issue if needed) for wiring `library.toml` discovery into `rattle/snek_release` once `m20` unfreezes.
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:**
     - Add an end-to-end `library.toml` multi-crate package test exercising `snek rs materialize` and `snek rs verify-package` (offline without `snek` on `PATH`).
     - Add negative controls confirming fail-closed refusal when any single member's `mir/rpkg.sha256` is stale, `library.toml` is modified after materialization, a member's source file is omitted from `Cargo.toml` `include`, or a generated file is tampered with.
     - Run `just fix` and `nix develop --command quest gate just ci`.

## Closes

- [snek rs materialize / verify-package: support library.toml multi-crate packages](https://github.com/kixel-ai/snek/issues/972)

## Related

- [snek rs emit: support library.toml multi-crate folders](https://github.com/kixel-ai/snek/issues/648) - prior `emit`-only support
- [snek release: publish pure-Rattle (snek.toml-only) crates to crates.io via mir2rs without a checked-in Cargo workspace](https://github.com/kixel-ai/snek/issues/945) - future `snek-release` multi-crate / workspace-less publishing once `m20` unfreezes
- [Spike fail-closed cross-crate mir2rs dependency linking](/quest/m23/mir2rs-cross-crate-linking-spike.md) - complementary multi-package `crates.io` linking
- [Wire rs, c, js, ffi, tv, release, build, run, and test into native-Rattle snek](/quest/m24/rattle-snek-cli-backends-and-test.md) - self-hosted `snek` preserves `library.toml` materialization and verification

## Hosts

- linux - runs `snek rs materialize`/`verify-package` offline tests and `just ci`
- x86_64
- aarch64
