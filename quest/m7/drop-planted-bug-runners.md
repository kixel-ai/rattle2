# [S] Drop planted-bug and mutant runners

## Goal

Delete the Rattle proof-contract mutant runners (`rattle/mutants.py`, `rattle/bugs.py`, `rattle/crate_bugs.py`, `rattle/kodecs_bugs.py`, `rattle/rounds.py`, all 27 `rattle/*/bugs.py`, and `just *-bugs` recipes) so CI and development rely on Rattle's proofs and deterministic differential/parity tests instead of spending ~16 gate hours per week copying crates to plant mutants.

Keep [`mir2rs/tests/planted.py`](/mir2rs/tests/planted.py) (which checks the unproved Rust translator against the interpreter) and fast non-copying negative unit tests inside `snek`.

## Plan

- Remove `rattle/mutants.py`, `rattle/bugs.py`, `rattle/crate_bugs.py`, `rattle/kodecs_bugs.py`, `rattle/rounds.py`, and every `rattle/*/bugs.py` (including `rattle/kuic_base/bugs.py`, `rattle/kuic_wire/bugs.py`, `rattle/mir2wasm/bugs.py`, `rattle/native_relay/bugs.py`).
- Remove the corresponding `*-bugs` recipes from [`justfile`](/justfile) and any CI/gate references to them, keeping `mir2rs/tests/planted.py` (`[tests.planted]` in [`quest.toml`](/quest.toml)) and `snek`'s own unit tests.
- Update [`README.md`](/README.md) to drop stale links to removed `bugs.py` files while keeping the exact proven-vs-tested boundaries intact.

**Decisions**

- Decided 2026-12-23: ✅ delete `rattle/mutants.py` and `rattle/*/bugs.py`, supersede [#67](https://github.com/kixel-ai/rattle2/issues/67), and drop `snek bugs`/`snek mutate` from [snek test](/quest/m7/snek-test.md), keeping only `mir2rs/tests/planted.py` and fast unit tests (rejected: keeping opt-in `bugs.py` runners or keeping `#67` / `snek mutate`).

## Closes

- [Drop planted-bug / mutant runner (rattle/mutants.py and rattle/*/bugs.py)](https://github.com/kixel-ai/rattle2/issues/124)
- [Run kuic's planted bugs with the shared rattle/bugs.py](https://github.com/kixel-ai/rattle2/issues/67)

## Related

- [snek test across targets](/quest/m7/snek-test.md) - already trimmed to `snek test` only
