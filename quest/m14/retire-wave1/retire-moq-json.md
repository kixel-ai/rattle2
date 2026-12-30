# [S] Retire moq_json shadow port after moq graduation

## Goal

Once `moq-dev/moq` owns `moq_json` (plus `moq_json_doc`, `moq_json_patch`, `moq_json_window`) as native Rattle for `rs/moq-json` (re-filed after `moq-dev/moq#14293` closed `NOT_PLANNED`; `js/json` decoupled behind [the web backend cutover](/docs/mir2llvm.md#for-the-web)), delete `rattle/moq_json*`, `generated/moq_json`, `json/`, `parity/json`, and `moq_json`'s drift pin from `snek`.

## Plan

Steps once native-Rattle `rs/moq-json` lands on `moq-dev/moq` `main`:

- Verify unique regression vectors from [`parity/json`](/parity/json) are covered by `moq-dev/moq`'s permanent Rust JSON tests, and migrate or preserve any JS-only vectors/scripts used by [`just/ffi.just`](/just/ffi.just) (`ffi-js`) and `parity/js/compare.ts` in `moq-dev/moq` (updating `just/ffi.just` so `just ffi-js` never breaks on deleted `parity/json` before `js/json` lands).
- Delete `rattle/moq_json`, `rattle/moq_json_doc`, `rattle/moq_json_patch`, `rattle/moq_json_window`, `generated/moq_json`, `json/`, `parity/json`, and `[upstream.moq.pins].json` from [`snek.toml`](/snek.toml). No remaining `snek` crate depends on `moq_json*`, so no new `[external.*]` entry is needed (if any `moq-dev/moq` `[external.*]` pin in root `snek.toml` is updated, advance all `moq-dev/moq` pins together to one shared landed commit SHA).
- Remove the `json-js` recipe from [`just/parity.just`](/just/parity.just), update [`Cargo.toml`](/Cargo.toml), [`quest.toml`](/quest.toml), `mir2llvm` tests, and [`README.md`](/README.md), then verify `just ci` passes and `just drift` no longer lists `moq_json`.

## Waiting

- moq-dev/moq: native-Rattle `rs/moq-json` graduation ([moq-dev/moq#14982](https://github.com/moq-dev/moq/issues/14982), replacing closed-`NOT_PLANNED` [moq-dev/moq#14293](https://github.com/moq-dev/moq/issues/14293)) lands on `moq-dev/moq` `main` (or closes No-Go). Check `gh issue view 14982 --repo moq-dev/moq --json state` and `moq-dev/moq` `main` for native-Rattle `rs/moq-json` and migrated `parity/json` vectors.

## Hosts

- linux - from fetched MIR, or `x86_64` Linux if dependent proofs rerun
