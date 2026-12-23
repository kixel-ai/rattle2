# [S] Speed up today's proof driver

## Goal

Agents wait less for proofs now, before `snek` exists: an edit re-proves only what it can affect, independent proofs run at once, and one function can be checked in seconds. No verdict gets weaker.

## Plan

Change [`rattle/steps.py`](/rattle/steps.py), [`rattle/sandbox.sh`](/rattle/sandbox.sh) and their callers. The times are single runs on a shared 24-core host, so measure them again before and after. They are no gates.

- **Early cutoff**: `once` deletes every later crate's outputs when it makes a crate again. Keep them, and let each crate's key decide. A key must then hash everything that its steps read of the crates below. Today that of a `--tests` crate leaves out their `rtb` and `typing`, which its harness reads. Editing a comment in `moq_coding` proved 4 crates again, though all 3 libraries' outputs were byte-identical.
- **Schedule by contract**: start a crate once the contracts and interfaces below it are there, without waiting for the theorems below it (`moq_wire` cold: 38.6 s → 24.5 s). A verdict still waits for every theorem and typing step below it. If one fails, nothing above it gets a verdict or a key that a later run would trust.
- **A proof folder per job**: `sandbox.sh --proofs` takes one lock for the whole worktree. Give each job its own folder below `.tmp/`, with a lock only for jobs that use the same one (4 mutants of `slab`: 10.9 s → 4.3 s). Delete the folder of a finished throwaway job. Update what reads `.tmp/proofs/NAME` directly.
- **One function**: add `just check CRATE... [--only PREFIX]` over Rattle's `theorem --trial --only PREFIX --no-callees` (`moq_ietf` after an edit: 6.0 s for the full theorem, 3.0 s for a warm trial, 1.9 s with `--only`). Print that the result is a `trial`, never `proven`, and that `--no-callees` leaves the callees unproved.
- Only a trial may keep AnTT's `.cache`, in a folder that no proof reads, deleted whenever the logic changes, as Rattle's `bazel/dev.bzl` does. Every proof still starts without one, since AnTT has accepted false statements from a stale cache.
- Fix our note in [`SKILL.md`](/.agents/skills/rattle/SKILL.md), which says that there is no `--only`, and [Proving a crate](/README.md#proving-a-crate).
- Extend [`rattle/test.sh`](/rattle/test.sh): a comment edit re-proves nothing above it, a changed contract does, a changed body below a `--tests` crate runs its tests with the new body, a library whose theorem fails leaves no verdict above it even if that crate finished first, and a trial leaves no `.mir` and no key. See each fail on a broken driver. The MIR of every program stays byte-identical.
- Decided 2026-12-23: ✅ include immediate steps.py/sandbox.sh speedups ahead of snek (rejected: waiting for full snek rewrite).

## Related

- [snek core](/quest/m7/snek-core.md) - takes over this driver, and what it learned

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
