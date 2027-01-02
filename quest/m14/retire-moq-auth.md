# [S] Retire moq_auth shadow port after moq graduation

## Goal

Once `moq-dev/moq` owns `moq_auth` (and its `moq`-owned foundation `kixel_net`) as native Rattle for `rs/moq-auth` ([moq-dev/moq#13783](https://github.com/moq-dev/moq/issues/13783)), delete `rattle/moq_auth`, `generated/moq_auth`, `parity/auth`, and `moq_auth`'s drift pin from `snek` (and repoint remaining `snek` crates and `ffi` cleanly to `moq-dev/moq`'s canonical Rattle crates via pinned external Git dependencies). `js/auth` is decoupled and follows once [the web backend cutover](/docs/mir2llvm.md#for-the-web) settles the web backend.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Split [`moq-dev/moq#13783`](https://github.com/moq-dev/moq/issues/13783#issuecomment-8126317129) so `rs/moq-auth` (Rust-only via `snek rs`) graduates immediately once `snek-v0.2.0` and `kodecs#539` land, without waiting on `js/auth` or the former WebAssembly GC backend (rejected: keeping `rs/moq-auth` coupled to `js/auth` on that backend).

Decided 2026-12-25:
- ✅ Graduate `moq_auth` second (Vertical Slice #2, after `kodecs_h265` proves the Rust + `crates.io` workflow) (rejected: starting with `moq_auth` first; keeping `rust2-wasm` for `js/auth`).
- ✅ Delete `parity/auth`, `[oracle.files]`, and `moq_auth`'s drift pin in the same graduation cutover after migrating unique regression vectors into permanent `moq-auth` tests (rejected: keeping a frozen historical oracle for one release cycle).

Steps once the `rs/moq-auth` half of [moq-dev/moq#13783](https://github.com/moq-dev/moq/issues/13783) lands on `moq-dev/moq` `main` ([`docs/mir2llvm.md`](/docs/mir2llvm.md#for-the-web) has the web numbers of `moq_auth`):

- Verify all unique regression vectors from [`parity/auth`](/parity/auth) are covered by `moq-dev/moq`'s permanent Rust auth tests, and migrate or preserve any JS-only vectors/fixtures (`parity/auth` / `just ffi-js` / `parity/js/compare.ts`) in `moq-dev/moq` (or keep a minimal JS-only fixture and update [`just/ffi.just`](/just/ffi.just) so `just ffi-js` never breaks on deleted `parity/auth` before `js/auth` lands).
- Add or advance the pinned `[external.kixel_net]` entry in root [`snek.toml`](/snek.toml) when `moq_auth` lands, and delete its duplicate `rattle/` copy here so one canonical copy exists. Keep the existing shared `moq` revision for `kio`, `paths` and `rangemap` consistent when advancing that pin. (`record` is bundled inside `snek` by standalone `snek`, so neither `moq` nor `snek` duplicates it or depends back on `snek`.)
- Delete `rattle/moq_auth`, `generated/moq_auth`, `parity/auth` (once JS vectors/references in `just/ffi.just` are migrated or decoupled), and `[upstream.moq.pins].auth` from [`snek.toml`](/snek.toml) (plus `rattle/moq_auth/src/{cases,leases}.rt` from [`nix/fmt.nix`](/nix/fmt.nix#L8-L9) and [`quest.toml`](/quest.toml#L106)).
- Update [`quest.toml`](/quest.toml), [`Cargo.toml`](/Cargo.toml), [`ffi/`](/ffi) (retiring duplicate `ffi` scaffolding once `moq` owns it), and [`README.md`](/README.md).
- Re-prove affected crates, upload updated MIR to `mir.moq.dev`, and verify `just ci` passes and `just drift` no longer lists `moq_auth` (frozen ungraduated ports may still report upstream drift).

## Waiting

- moq-dev/moq: `rs/moq-auth` (plus `kixel_net`) lands on `moq-dev/moq` `main` per [moq-dev/moq#13783](https://github.com/moq-dev/moq/issues/13783#issuecomment-8126317129) (`js/auth` follows [the web backend cutover](/docs/mir2llvm.md#for-the-web)). Check `moq-dev/moq` `main` for native-Rattle `rs/moq-auth` and migrated `parity/auth` vectors.


## Hosts

- linux - re-proving remaining dependents of moved foundation crates requires x86-64 Linux
- x86_64
