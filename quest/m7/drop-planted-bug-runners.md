# [S] Drop planted-bug and mutant runners

## Goal

Delete the Rattle proof-contract mutant runners (`rattle/mutants.py`, `rattle/bugs.py`, `rattle/crate_bugs.py`, `rattle/kodecs_bugs.py`, `rattle/rounds.py`, all per-crate `rattle/*/bugs.py` proof-mutant suites, and their `just *-bugs` recipes) so CI and development rely on Rattle's proofs and differential parity tests instead of spending ~16 gate hours per week copying crates to plant mutants.

Keep the two unproved-translator negative checks — [`mir2rs/tests/planted.py`](/mir2rs/tests/planted.py) and the six translator `UNSEEN` cases in [`rattle/mir2wasm/bugs.py`](/rattle/mir2wasm/bugs.py) (`just mir2wasm-bugs`, used by [`m17/mir2wasm-soundness-spike.md`](/quest/m17/mir2wasm-soundness-spike.md)) — plus fast non-copying negative unit tests inside `snek`.

## Plan

- Remove `rattle/mutants.py`, `rattle/bugs.py`, `rattle/crate_bugs.py`, `rattle/kodecs_bugs.py`, `rattle/rounds.py`, and every proof-contract `rattle/*/bugs.py` (including `rattle/kuic_base/bugs.py`, `rattle/kuic_wire/bugs.py`, `rattle/native_relay/bugs.py`).
- Keep `rattle/mir2wasm/bugs.py` (`just mir2wasm-bugs`) alongside `mir2rs/tests/planted.py`, since `mir2wasm` has no semantic-preservation proof yet and `AGENTS.md` requires translator checks to fail on a deliberately broken translator: drop its twelve existing `REFUSED` proof-mutant rows, keep its six `UNSEEN` translator cases and `refusals()` check (so `m17/mir2wasm-soundness-spike.md` can move cases from `UNSEEN` to `REFUSED`), and inline the three helpers (`scratch`, `prove`, `build`) it currently imports from `rattle/mutants.py`.
- Remove the deleted `*-bugs` recipes from [`justfile`](/justfile) and any CI/gate references to them, keeping `mir2rs/tests/planted.py` (`[tests.planted]` in [`quest.toml`](/quest.toml)), `just mir2wasm-bugs`, and `snek`'s own unit tests.
- Update [`README.md`](/README.md) to drop stale links to removed `bugs.py` files while keeping the exact proven-vs-tested boundaries intact.

**Decisions**

- Decided 2026-12-23: ✅ delete `rattle/mutants.py` and proof-contract `rattle/*/bugs.py`, supersede [#67](https://github.com/kixel-ai/rattle2/issues/67), and drop `snek bugs`/`snek mutate` from [snek test](/quest/m7/snek-test.md), keeping only translator negative tests (`mir2rs/tests/planted.py` and `rattle/mir2wasm/bugs.py`'s six `UNSEEN` cases) and fast `snek` unit tests (rejected: keeping proof-mutant `bugs.py` runners or keeping `#67` / `snek mutate`).

## Closes

- [Drop planted-bug / mutant runner (rattle/mutants.py and rattle/*/bugs.py)](https://github.com/kixel-ai/rattle2/issues/124)
- [Run kuic's planted bugs with the shared rattle/bugs.py](https://github.com/kixel-ai/rattle2/issues/67)

## Related

- [snek test across targets](/quest/m7/snek-test.md) - already trimmed to `snek test` only
- [Spike a proof that mir2wasm keeps a program's meaning](/quest/m17/mir2wasm-soundness-spike.md) - relies on the six `UNSEEN` translator cases kept in `rattle/mir2wasm/bugs.py`
