# [XS] Verify antt/lib/solver in snek stdlib bundle and update AnTT skills

## Goal

Once [`/quest/m12/authenticated-proved-mir-handoff.md`](/quest/m12/authenticated-proved-mir-handoff.md) lands the coordinated `[rattle].commit` pin bump (wiring `"antt:solver": "antt/lib/solver"` in [`rattle/steps.py`](/rattle/steps.py) and rebuilding the 3-platform `stdlib` bundles with [`kixel-ai/rattle#99`](https://github.com/kixel-ai/rattle/pull/99)'s `//antt:solver`), verify `snek lookup` indexes `solver.*`, add a proof smoke test using zero-axiom `solver.Ring` / `solver.Linarith`, and update [`.agents/skills/antt/SKILL.md`](/.agents/skills/antt/SKILL.md) and [`.agents/skills/rattle/references/lemmas.md`](/.agents/skills/rattle/references/lemmas.md) to document `solver` as live.

Non-goals: performing a separate `[rattle].commit` bump or duplicate 3-platform `stdlib` rebuild (owned by [`/quest/m12/authenticated-proved-mir-handoff.md`](/quest/m12/authenticated-proved-mir-handoff.md)), mounting `//antt:reals_classical` (classical axioms stay out of `snek`'s default logic), modifying `stated_logic` or `compiler_hashes`, or rewriting existing crate proofs to use `solver`.

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` vision backlog audit):
- ✅ Move this quest from `m19` into `m12` and sequence it behind [`/quest/m12/authenticated-proved-mir-handoff.md`](/quest/m12/authenticated-proved-mir-handoff.md) (which owns the single coordinated `[rattle].commit` bump, `rattle/steps.py` `"antt:solver"` wiring, and 3-platform `stdlib` bundle rebuild) so `snek` avoids two separate 3-platform rebuilds and doesn't break `mirtext`/`snek_ledger` on `kixel-ai/rattle#124` (rejected: bumping `[rattle].commit` independently in `m19`).

Decided 2026-12-28 (maintainer, `/quest-plan`):
- ✅ Keep `//antt:solver` wiring in `kixel-ai/rattle`'s `//bazel:logic` first ([`kixel-ai/rattle#89`](https://github.com/kixel-ai/rattle/issues/89)) rather than diverging `snek`'s `rattle/steps.py` from upstream Bazel logic, then consume it here (rejected: mounting `solver` only in `rattle/steps.py` outside `kixel-ai/rattle`'s `bazel/BUILD.bazel`).

1. **Verify `solver` end-to-end and update skills:**
   - Confirm `checked_logic` includes `solver` with zero axioms and `snek lookup ring` / `snek lookup linarith` returns `from solver.Ring use ...` and `from solver.Linarith use ...` automatically via `logic.hashes`.
   - Add a small regression proof test (e.g. in `rattle/test.sh` or a tiny test fixture) proving a polynomial/linear arithmetic goal with zero-axiom `solver.Ring` / `solver.Linarith`, confirming `just prove` succeeds with zero axioms.
   - Update [`.agents/skills/antt/SKILL.md`](/.agents/skills/antt/SKILL.md) and [`.agents/skills/rattle/references/lemmas.md`](/.agents/skills/rattle/references/lemmas.md) to remove the "not yet mounted" caveat and provide copyable `solver` import examples.
   - Run `just ci` on `x86_64-linux` and `aarch64-linux`.
   - **Proven vs tested:** `solver` proofs checked inside `checked_logic` and the smoke-test crate are **proven** by Rattle/AnTT with zero axioms on 64-bit MIR; `snek lookup` and `just ci` are **tested only**.

## Required

- [Consume authenticated MirFile header and conditional verdict --mir from kixel-ai/rattle](/quest/m12/authenticated-proved-mir-handoff.md) - lands the coordinated `[rattle].commit` bump, `rattle/steps.py` `"antt:solver"` wiring, and 3-platform `stdlib` bundles

## Related

- [`kixel-ai/rattle#89`](https://github.com/kixel-ai/rattle/issues/89) - upstream issue mounting `//antt:solver` in `//bazel:logic`

## Hosts

- linux
- x86_64 - runs `solver` regression proof test and `just ci`
- aarch64 - verifies ARM64 `solver` parity and `just ci`
