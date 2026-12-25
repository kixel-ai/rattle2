# Eliminate CI lock convoys, warm-check overhead, and test harness stalls

## Goal

Cut `rattle2`'s warm `just ci`, cold rebuild, and local dev-loop wall and CPU time by 4x–8x across self-hosted hosts by breaking Cargo and FFI lock contention, speeding up warm `snek prove --check` / `fetch` / `test`, parallelizing the `mir2js` / `mir2wasmgc` / `mir2llvm` test harnesses, tightening `quest.toml` invalidations and task splits, and protecting the `rattle-root` proof cache — without weakening Rattle's 64-bit MIR proof trust boundary, duplicating open PRs or sibling epics, or blocking on cross-repo `quest` changes.

Non-goals: duplicating `flake.nix` `.follows` or Cargo dependency trims (owned by [`dep-trim`](/quest/m9/dep-trim/README.md)), `snek status` / `O(V+E)` scheduler scaling (owned by [`snek-scale-status`](/quest/m9/snek-scale-status.md)), Cartesian recorded fixture minimization (owned by [`tagged-minimal-fixtures`](/quest/m9/test-purge/tagged-minimal-fixtures.md)), replacing Rust FFI glue or deleting `snek-std` (owned by [`ffi-glue-direct`](/quest/m13/ffi-glue-direct.md)), or deleting `rust2` and legacy `ffi/` (owned by [`delete-rust2`](/quest/m14/delete-rust2.md)).

## Plan

All six child quests are independently landable in parallel with zero cross-child blockers. Shared verification rules:

- Run before/after local timings through `quest gate` on the target host and report exact wall and CPU deltas (naming the profiled limiter) in each PR body.
- Run `just ci` before pushing.
- **Proven vs tested:** Rattle proves 64-bit MIR (`core`/`alloc`) inside the sandbox. All CI orchestration, task/object caches, `snek test`, `mir2rs-rt`, and translator test harnesses are **tested** only, never claimed proved.

## Related

- [Sub-second snek status, O(V+E) weighted Rust scheduler, and multi-crate check](/quest/m9/snek-scale-status.md) - complementary `snek status` and scheduler scaling
- [Replace Cartesian recorded fixtures with single target-tagged minimal files](/quest/m9/test-purge/tagged-minimal-fixtures.md) - complementary fixture volume reduction
- [Trim bloated, duplicate, and replaceable dependencies](/quest/m9/dep-trim/README.md) - complementary Cargo and Nix dependency trims
- [moq_session's range tests take two minutes of CPU in debug](https://github.com/kixel-ai/rattle2/issues/323) - separate tracked `moq_session` debug test slowdown
- [moq_session's release model tests pass snek's CPU limit on a busy host](https://github.com/kixel-ai/rattle2/issues/339) - separate tracked `moq_session` release test slowdown
