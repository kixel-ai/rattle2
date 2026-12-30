# [S] Retire moq_msf shadow port after moq graduation

## Goal

Once `moq-dev/moq` owns `moq_msf` as native Rattle for `rs/moq-msf` (re-filed after `moq-dev/moq#14292` closed `NOT_PLANNED`; `js/msf` decoupled behind [the web backend cutover](/docs/mir2llvm.md#for-the-web)), delete `rattle/moq_msf`, `generated/moq_msf`, `parity/msf`, and `moq_msf`'s drift pin from `snek`.

## Plan

Steps once native-Rattle `rs/moq-msf` lands on `moq-dev/moq` `main`:

- Verify unique regression vectors from [`parity/msf`](/parity/msf) are covered by `moq-dev/moq`'s permanent Rust MSF tests, and migrate or preserve any JS-only vectors/catalogs used by [`just/ffi.just`](/just/ffi.just) (`ffi-js`) and `parity/js/compare.ts` in `moq-dev/moq` (updating `just/ffi.just` so `just ffi-js` never breaks on deleted `parity/msf` before `js/msf` lands).
- Delete `rattle/moq_msf`, `generated/moq_msf`, `parity/msf`, and `[upstream.moq.pins].msf` from [`snek.toml`](/snek.toml). No remaining `snek` crate depends on `moq_msf`, so no new `[external.*]` entry is needed (if any `moq-dev/moq` `[external.*]` pin in root `snek.toml` is updated, advance all `moq-dev/moq` pins together to one shared landed commit SHA).
- Remove the `msf-js` recipe from [`just/parity.just`](/just/parity.just), update [`Cargo.toml`](/Cargo.toml), [`quest.toml`](/quest.toml), `mir2llvm` tests, and [`README.md`](/README.md), then verify `just ci` passes and `just drift` no longer lists `moq_msf`.

## Waiting

- moq-dev/moq: native-Rattle `rs/moq-msf` graduation ([moq-dev/moq#14981](https://github.com/moq-dev/moq/issues/14981), replacing closed-`NOT_PLANNED` [moq-dev/moq#14292](https://github.com/moq-dev/moq/issues/14292)) lands on `moq-dev/moq` `main`. Check `gh issue view 14981 --repo moq-dev/moq --json state` and `moq-dev/moq` `main` for native-Rattle `rs/moq-msf` and migrated `parity/msf` vectors.

## Hosts

- linux - from fetched MIR, or `x86_64` Linux if dependent proofs rerun
