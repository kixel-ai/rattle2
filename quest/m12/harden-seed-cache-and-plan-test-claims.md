# [S] Close SNEK_SEED_CACHE contamination, forged test claims, and GIT_* leaks

## Goal

Close four proof-chain and standing-cache integrity gaps discovered in the read-only bug hunt:

1. Prevent `SNEK_SEED_CACHE` from permanently importing seeded receipts into the primary `~/.cache/snek/steps/` cache or recording 24-hour `checked/` pass markers over seeded runs, and canonicalize `SNEK_SEED_CACHE` before rejecting `unsafe-rust-runner` / `custom-runner` so symlinks cannot bypass isolation.
2. Require [`snek_plan::covers::tests`](/rattle/snek_plan/src/covers.rt#L556-L646) and [`snek::ledger::tested_is_sound`](/snek/src/ledger.rs#L581-L647) to verify that the test harness proof steps actually consume the target library's `interface`/`bodies`/`theorem` and that the test run step receives `(list, Source::Step(listed))` as a declared input.
3. Include `MIR2LLVM_HOSTED_ALLOCATOR` and `MIR2LLVM_HOSTED_CGUS` in [`checked::Tree::of`](/snek/src/checked.rs#L103-L147) so hosted codegen overrides cannot reuse stale whole-repo `snek prove --check` pass markers.
4. Strip `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, and other `GIT_*` environment variables before running `git ls-files` in [`Repo::listed_in`](/snek/src/repo.rs#L480-L496) and [`rattle/snek_runner/src/ask.rt`](/rattle/snek_runner/src/ask.rt#L236-L247) so invocations inside git hooks or worktree scripts never inspect the wrong index.

Non-goals: changing the `snek_runner` wire protocol (tracked in [`/quest/m12/unify-snek-runner-and-retire-rust-decider.md`](/quest/m12/unify-snek-runner-and-retire-rust-decider.md)), fixing `rattle/snek_runner/process.c` (separate quest), or adding new `snek` CLI flags.

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` read-only bug hunt):
- ✅ Isolate `SNEK_SEED_CACHE` reads via a per-run `steps` overlay in scratch (so `snek_runner` still reads seeded receipts from `{run.steps}/{key}` while primary `~/.cache/snek/steps/` and `checked/` remain uncontaminated for subsequent `--write`/`--upload`), canonicalize the seed path before checking `unsafe-rust-runner`/`custom-runner`, tighten `covers::tests` / `tested_is_sound`, and sanitize repo-naming `GIT_*` + `Tree::of` hosted env vars (rejected: keeping `import_seed_entry` promotion into primary `steps/` while relying solely on the `Host::with` publish-time env check, which is bypassed by `SNEK_SEED_CACHE=... snek prove && snek prove --write --upload`; skipping `steps/` population without an overlay, which would cause `snek_runner`'s `fs::read` at `drive.rt:237` to fail with `ENOENT`).

1. **Seed cache isolation ([`snek/src/store.rs`](/snek/src/store.rs#L480-L565), [`snek/src/store.rs`](/snek/src/store.rs#L688-L710), [`snek/src/runner.rs`](/snek/src/runner.rs#L934), [`snek/src/main.rs`](/snek/src/main.rs#L651-L655), [`snek/src/checked.rs`](/snek/src/checked.rs)):**
   - In `seed_from_env`, call `fs::canonicalize(&seed)` first (rejecting non-existent/unresolvable paths), then check whether the canonical path is `root` or any component/suffix matches `unsafe-rust-runner` or `custom-runner`.
   - When `self.seed` is active, give `snek_runner` a per-run `steps` overlay directory inside the run's scratch directory (staging local and verified seed receipts there so [`rattle/snek_runner/src/drive.rt:237`](/rattle/snek_runner/src/drive.rt#L237) reads `{run.steps}/{key}` cleanly without `ENOENT`, saving only newly locally-proved receipts back to primary `store.steps()`). Content-addressed `objects/` remain SHA-256 verified on import, while primary `steps/` never receives seeded receipts, and `Store` tracks `used_seed` so `checked/` pass markers are never written for a seeded run. (Alternative: mark imported seed receipts with a distinct seed tag and have `snek prove --write/--upload` and `checked/` refuse them — prefer the scratch `steps` overlay so primary `steps/` holds only locally proved receipts.)
   - Update [`rattle/test_runner.sh:93-98`](/rattle/test_runner.sh#L93-L98) and [`snek/src/store/test.rs:551-563`](/snek/src/store/test.rs#L551-L563) (which currently assert that seeded runs populate primary `steps/`), and add regression tests in [`snek/src/store/test.rs`](/snek/src/store/test.rs) proving: (a) a symlink pointing to `unsafe-rust-runner` is rejected by `seed_from_env`, (b) a seeded `snek prove` succeeds via the native runner using the scratch `steps` overlay, and (c) primary `steps/` and `checked/` stay uncontaminated so a subsequent `--write`/`--upload` cannot publish seeded receipts.

2. **Test-claim soundness ([`rattle/snek_plan/src/covers.rt`](/rattle/snek_plan/src/covers.rt#L556-L646), [`snek/src/ledger.rs`](/snek/src/ledger.rs#L581-L647)):**
   - Update `covers::tests` and `is_test_run` (plus matching AnTT specs/lemmas in `rattle/snek_plan`) to verify:
     - The harness `interface`, `bodies`, `theorem`, and `verdict` steps consume the target library's own `interface`/`bodies`/`theorem` outputs and are wired in dependency order.
     - `test.inputs` contains `(list, Source::Step(listed))`, and `listed` consumes the target library's `src/` inputs.
   - Mirror the same checks in `snek/src/ledger.rs::tested_is_sound`.
   - Re-prove `rattle/snek_plan` and `rattle/snek_runner`, refresh `mir/` with `just mir --upload`, and add negative-control lying-planner tests for `Action::Tests` in [`snek/src/runner/test.rs`](/snek/src/runner/test.rs) (unconnected harness executable, swapped `test-list` input).

3. **Hosted codegen key & `GIT_*` sanitization ([`snek/src/checked.rs`](/snek/src/checked.rs#L103-L147), [`snek/src/repo.rs`](/snek/src/repo.rs#L480-L496), [`rattle/snek_runner/src/ask.rt`](/rattle/snek_runner/src/ask.rt#L236-L247)):**
   - Include `MIR2LLVM_HOSTED_ALLOCATOR` and `MIR2LLVM_HOSTED_CGUS` in `checked::Tree::of(&host)` and add a unit test exercising `Tree::of` sensitivity to both variables.
   - Strip `GIT_*` environment variables when spawning `git ls-files` in `Repo::listed_in` and `rattle/snek_runner/src/ask.rt::foreign` (plus regression test with `GIT_DIR` pointed at an unrelated repo).

## Related

- [`/quest/m12/harden-snek-runner-process-and-sealing.md`](/quest/m12/harden-snek-runner-process-and-sealing.md) - sibling `snek_runner` C-axiom and sealing hardening
- [`/quest/m12/unify-snek-runner-and-retire-rust-decider.md`](/quest/m12/unify-snek-runner-and-retire-rust-decider.md) - long-term consolidation onto `snek_runner`


## Hosts

- x86_64 - required for the `snek_runner` proof and MIR refresh.
