# [XS] Include rattle/snek_ledger/src/command.rt in tools cache inputs

## Goal

`tests.tools.paths` in [`quest.toml`](/quest.toml) includes `rattle/snek_ledger/src/command.rt` (which `snek/src/ledger/test.rs` embeds via `include_str!`), and a regression test fails if any `include_str!`-embedded path under `rattle/` is omitted from `tests.tools.paths`, closing [#442](https://github.com/kixel-ai/rattle2/issues/442).

## Plan

- Add `"rattle/snek_ledger/src/command.rt"` to `tests.tools.paths` in [`quest.toml`](/quest.toml) without broadening to the full `snek_ledger` source tree.
- Add a unit test in `snek` verifying that `tests.tools.paths` covers `rattle/snek_ledger/src/command.rt` (and any similar `include_str!` files read by `tests.tools` crates) so future edits cannot silently reopen stale-pass reuse.
- Verify cache invalidation directly by checking the `tools` task cache key changes across a temporary edit to `rattle/snek_ledger/src/command.rt` and returns to the original key when reverted, then run `just ci`.

## Closes

- [Include rattle/snek_ledger/src/command.rt in snek flag-parity test cache inputs](https://github.com/kixel-ai/rattle2/issues/442)

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
