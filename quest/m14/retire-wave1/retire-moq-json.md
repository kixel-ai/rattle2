# [S] Retire moq_json shadow port after moq graduation

## Goal

Once `moq-dev/moq` owns `moq_json` (plus `moq_json_doc`, `moq_json_patch`, `moq_json_window`) as native Rattle for both `rs/moq-json` and `js/json` ([moq-dev/moq#14293](https://github.com/moq-dev/moq/issues/14293)), delete `rattle/moq_json*`, `generated/moq_json`, `json/`, `parity/json`, and `moq_json`'s drift pin from `rattle2`.

## Plan

Steps once [moq-dev/moq#14293](https://github.com/moq-dev/moq/issues/14293) lands on `moq-dev/moq` `main`:

- Verify unique regression vectors from [`parity/json`](/parity/json) are covered by `moq-dev/moq`'s permanent Rust and JS JSON tests.
- Delete `rattle/moq_json`, `rattle/moq_json_doc`, `rattle/moq_json_patch`, `rattle/moq_json_window`, `generated/moq_json`, `json/`, `parity/json`, and `[upstream.moq.pins].json` from [`snek.toml`](/snek.toml). No remaining `rattle2` crate depends on `moq_json*`, so no new `[external.*]` entry is needed (if any `moq-dev/moq` `[external.*]` pin in root `snek.toml` is updated, advance all `moq-dev/moq` pins together to one shared landed commit SHA).
- Remove the `json-js` recipe from [`just/parity.just`](/just/parity.just), update [`Cargo.toml`](/Cargo.toml), [`quest.toml`](/quest.toml), `mir2wasmgc` tests, and [`README.md`](/README.md), then verify `just ci` and `just drift` pass.

## Waiting

- moq-dev/moq: [Graduate moq_json from rattle2 as native Rattle (rs/moq-json + js/json via snek js)](https://github.com/moq-dev/moq/issues/14293) lands on `moq-dev/moq` `main`. Check that issue `#14293` is closed on `moq-dev/moq`.

## Hosts

- linux - from fetched MIR, or `x86_64` Linux if dependent proofs rerun
