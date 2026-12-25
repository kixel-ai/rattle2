# [S] Retire kodecs_h265 and rbsp shadow ports after kodecs graduation

## Goal

Once `moq-dev/kodecs` owns `rbsp` and `kodecs_h265` as native Rattle ([moq-dev/kodecs#539](https://github.com/moq-dev/kodecs/issues/539)), delete `rattle/kodecs_h265`, `generated/kodecs_h265`, `rattle/rbsp`, `generated/rbsp`, the H.265 half of `parity/kodecs`, and `kodecs_h265`'s drift pin from `rattle2`, repointing remaining `rbsp`/`kodecs_h265` dependents here (`kodecs_h264`, `av1_sequence`, `moq_mux_core`, `mux_size`, `mux_sets`) to `moq-dev/kodecs` via pinned external Git dependencies.

## Plan

Decided 2026-12-25:
- ✅ Graduate `kodecs_h265` + `rbsp` first as Vertical Slice #1, exposing the generated Rattle API directly in `kodecs-h265`'s next breaking minor (rejected: starting with `moq_auth`, `kongest`, `moq_mux_core`, `kuic_base`, or `moq_wire`; keeping a thin `Arc<Sps>` compatibility wrapper).
- ✅ Delete `parity/<crate>`, `[oracle.files]`, and its drift pin in the same graduation cutover after migrating unique regression vectors into permanent crate tests (rejected: keeping a frozen historical Rust oracle for one release cycle).

Steps once [moq-dev/kodecs#539](https://github.com/moq-dev/kodecs/issues/539) lands on `moq-dev/kodecs` `main`:

- Verify all unique H.265 regression vectors from [`parity/kodecs`](/parity/kodecs) are covered by `moq-dev/kodecs`'s permanent test suite.
- Add pinned `[external.rbsp]` and `[external.kodecs_h265]` entries in root [`snek.toml`](/snek.toml) pointing at the landed `moq-dev/kodecs` commit SHA, so `rattle/kodecs_h264`, `rattle/av1_sequence`, `rattle/moq_mux_core`, `rattle/mux_size`, and `rattle/mux_sets` consume `kodecs`'s canonical Rattle crates with zero duplication.
- Delete `rattle/kodecs_h265`, `generated/kodecs_h265`, `rattle/rbsp`, `generated/rbsp`, and the H.265 harness/cases in `parity/kodecs` (keeping `kodecs_rtmp_wire`'s parity harness until RTMP graduates).
- Preserve full planted-mistake and AVX2 translator coverage before removing `rbsp` and `kodecs_h265`: move the `set-leak`, `rbsp-bitmask`, `rbsp-bounds`, and `kodecs_h265` rows in [`mir2rs/tests/planted.txt`](/mir2rs/tests/planted.txt), the `("rbsp", "%ymm")` assembly check in [`mir2rs/tests/sets.rs`](/mir2rs/tests/sets.rs), and the `rattle/rbsp` entries in [`snek/src/testing/workspace.rs`](/snek/src/testing/workspace.rs) onto staying `avx2 = true` crates (`moq_mux_core`, `wire_simd`, or `loudness`) so no planted mistake loses coverage.
- Remove deleted workspace members and paths from [`Cargo.toml`](/Cargo.toml), [`quest.toml`](/quest.toml), [`rattle/stdlib32/catalog.txt`](/rattle/stdlib32/catalog.txt), and [`README.md`](/README.md) (updating the README to link `moq-dev/kodecs` as the source of truth for `kodecs_h265` and `rbsp`).
- Re-prove affected crates (`kodecs_h264`, `av1_sequence`, `moq_mux_core`, `moq_mux_fmp4`), upload updated MIR to `mir.moq.dev`, and verify `just ci` and `just drift` pass with `kodecs-h265` gone from drift tracking.

## Waiting

- moq-dev/kodecs: [Graduate kodecs-h265 and rbsp from rattle2 as native Rattle](https://github.com/moq-dev/kodecs/issues/539) lands on `moq-dev/kodecs` `main` (with `rbsp` + `kodecs_h265` proven via `snek`, `.crate` verified without `snek`, and unique `parity/kodecs` H.265 vectors migrated). Check that issue `#539` is closed and `kodecs-h265` builds from Rattle on `moq-dev/kodecs` `main`.

## Required

- [Package snek as a standalone multi-repo toolchain](/quest/m9/graduate/snek-standalone.md) - supplies the standalone `snek` toolchain `kodecs` pins
- [Provision mir.moq.dev R2 bucket and cut rattle2 over from GitHub Releases](/quest/m9/graduate/r2-bucket-cutover.md) - provides `mir.moq.dev` for `kodecs` MIR fetch/upload
- [Zero-build-dep Rust generation and crates.io .rs materialization](/quest/m9/graduate/crates-io-materialize.md) - supplies `snek rs emit` and `snek rs materialize` for `kodecs`
- [Support pinned external Git Rattle dependencies in snek.toml](/quest/m9/graduate/snek-external-deps.md) - lets remaining `rattle2` crates depend on `moq-dev/kodecs`'s canonical `rbsp` and `kodecs_h265`

## Hosts

- linux - re-proving remaining `rbsp` dependents requires x86-64 Linux
- x86_64
