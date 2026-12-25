# [S] Retire moq_auth shadow port after moq graduation

## Goal

Once `moq-dev/moq` owns `moq_auth` (and its `moq`-owned foundations `kio`, `paths`, `kixel_net`) as native Rattle for both `rs/moq-auth` and `js/auth` ([moq-dev/moq#13783](https://github.com/moq-dev/moq/issues/13783)), delete `rattle/moq_auth`, `generated/moq_auth`, `parity/auth`, and `moq_auth`'s drift pin from `rattle2` (and repoint remaining `rattle2` crates and `ffi` cleanly to `moq-dev/moq`'s canonical Rattle crates via pinned external Git dependencies).

## Plan

Decided 2026-12-25:
- ✅ Graduate `moq_auth` second (Vertical Slice #2, after `kodecs_h265` proves the Rust + `crates.io` workflow), covering both `rs/moq-auth` and `js/auth` via `snek js` (rejected: starting with `moq_auth` first; keeping `rust2-wasm` for `js/auth`).
- ✅ Delete `parity/auth`, `[oracle.files]`, and `moq_auth`'s drift pin in the same graduation cutover after migrating unique regression vectors into permanent `moq-auth` tests (rejected: keeping a frozen historical oracle for one release cycle).

Steps once [moq-dev/moq#13783](https://github.com/moq-dev/moq/issues/13783) lands on `moq-dev/moq` `main`:

- Verify all unique regression vectors from [`parity/auth`](/parity/auth) are covered by `moq-dev/moq`'s permanent Rust and JS auth tests.
- Add pinned `[external.*]` entries in root [`snek.toml`](/snek.toml) pointing at the landed `moq-dev/moq` commit SHA for any moved foundation crates (`kio`, `paths`, `kixel_net`) still depended on by ungraduated `rattle2` crates (`moq_wire`, `moq_route`, `moq_session`, `kongest`, etc.), and delete their duplicate `rattle/` copies here so one canonical copy exists. (`record` is bundled inside `snek` by [standalone `snek`](/quest/m9/graduate/snek-standalone.md), so neither `moq` nor `rattle2` duplicates it or depends back on `rattle2`.)
- Delete `rattle/moq_auth`, `generated/moq_auth`, `parity/auth`, and `[upstream.moq.pins].auth` from [`snek.toml`](/snek.toml) (plus `rattle/moq_auth/src/{cases,leases}.rt` from [`flake.nix`](/flake.nix) `rustfmt.includes`).
- Update [`quest.toml`](/quest.toml), [`Cargo.toml`](/Cargo.toml), [`ffi/`](/ffi) (retiring duplicate `ffi` scaffolding once `moq` owns it), [`rattle/stdlib32/catalog.txt`](/rattle/stdlib32/catalog.txt), and [`README.md`](/README.md).
- Re-prove affected crates, upload updated MIR to `mir.moq.dev`, and verify `just ci` and `just drift` pass with `moq_auth` gone from drift tracking.

## Waiting

- moq-dev/moq: [Graduate moq_auth from rattle2 as native Rattle (rs/moq-auth + js/auth via snek js)](https://github.com/moq-dev/moq/issues/13783) lands on `moq-dev/moq` `main` (with both `rs/moq-auth` and `js/auth` built from Rattle and unique `parity/auth` vectors migrated). Check that issue `#13783` is closed on `moq-dev/moq`.

## Required

- [Package snek as a standalone multi-repo toolchain](/quest/m9/graduate/snek-standalone.md) - bundles `record` as a built-in toolchain crate so `moq_auth` needs no reverse dependency on `rattle2`
- [Support pinned external Git Rattle dependencies in snek.toml](/quest/m9/graduate/snek-external-deps.md) - lets remaining `rattle2` crates depend on `moq-dev/moq`'s moved foundation crates without duplication
- [Wrap and verify MoQ's proven cores for the web](/quest/m14/mir2js-collections-and-moq.md) - supplies the caller-facing web API and parity output `js/auth` uses

## Related

- [Retire kodecs_h265 and rbsp shadow ports after kodecs graduation](/quest/m9/graduate/retire-kodecs-h265.md) - Vertical Slice #1 preceding `moq_auth`
- [Delete wasm2lean and fix README provenance](/quest/m12/delete-wasm2lean.md) - retires `wasm2lean/` before `moq_auth` graduates

## Hosts

- linux - re-proving remaining dependents of moved foundation crates requires x86-64 Linux
- x86_64
