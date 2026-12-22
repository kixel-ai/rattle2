# [M] Pin a perf/bugfix-only kixel-ai/rattle fork with cached proofs

## Goal

Rattle builds and proves crates substantially faster on Linux and macOS using a perf/bugfix-only `kixel-ai/rattle` fork (zero language extensions), pinned by prebuilt hash in `rattle/pin.sh`, with checked-logic and stdlib proof caches shared via Nix/`mbx`.

## Plan

- Keep the fork strictly perf/bugfix-only (no syntax or semantics changes) so rebasing on upstream or `openrattleorg/rattle` stays trivial.
- Cherry-pick high-impact upstream community PRs into `kixel-ai/rattle`: [PR #1637](https://github.com/anthropics/rattle/pull/1637) (14 prover/O3 perf fixes), [PR #105](https://github.com/anthropics/rattle/pull/105) (`antt/judge` speedup), [PR #83](https://github.com/anthropics/rattle/pull/83) (macOS Mach-O `linker_build_id` so AnTT caching works on macOS), and [PR #388](https://github.com/anthropics/rattle/pull/388) (refuse vacuous `requires`).
- Publish the reproducible prebuilt binary and pin its URL and SHA-256 in `rattle/pin.sh`, keeping `just bootstrap` working inside `rattle/sandbox.sh` against the fork commit.
- Cache Rattle's `--checked-logic` and stdlib `.oantt` proof artifacts in Nix/`mbx` so cold `just mir` avoids the ~10 min stdlib re-prove, and record before/after cold and warm timings in the PR.
- If creating `kixel-ai/rattle` requires org permissions the agent lacks, surface that single step as a `Maintainer (action):` wait.
