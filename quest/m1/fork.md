# [M] Pin a perf/bugfix-only kixel-ai/rattle fork with cached proofs

## Goal

Rattle builds and proves crates substantially faster on Linux using a perf/bugfix-only `kixel-ai/rattle` fork (zero language extensions), pinned by prebuilt hash in `rattle/pin.sh`, with checked-logic and stdlib proof caches shared via Nix/`mbx` for iteration and an uncached upstream-judge recheck for published verdicts.

## Plan

- Keep the fork strictly perf/bugfix-only (no syntax or semantics changes) so rebasing on upstream or `openrattleorg/rattle` stays trivial.
- Scope builds and proofs to Linux (matching `flake.nix`, `rattle/sandbox.sh`, and `rattle/pin.sh`'s single Linux binary); leave macOS sandboxing out of scope.
- Cherry-pick high-impact upstream community PRs into `kixel-ai/rattle`: [PR #1637](https://github.com/anthropics/rattle/pull/1637) (14 prover/O3 perf fixes), [PR #105](https://github.com/anthropics/rattle/pull/105) (`antt/judge` speedup), and [PR #388](https://github.com/anthropics/rattle/pull/388) (refuse vacuous `requires`).
- Publish the reproducible Linux prebuilt binary and pin its URL and SHA-256 in `rattle/pin.sh`, keeping `just bootstrap` working inside `rattle/sandbox.sh` against the fork commit.
- Cache Rattle's `--checked-logic` and stdlib `.oantt` proof artifacts in Nix/`mbx` so cold `just mir` avoids the ~10 min stdlib re-prove during iteration, and record before/after cold and warm timings in the PR.
- Keep the trust base explicit per `AGENTS.md`: re-check published verdicts with the unpatched upstream `antt/judge` and a fresh empty cache (preventing judge-patch or stale-cache soundness bugs), and name the fork in README's trust table.
- If creating `kixel-ai/rattle` requires org permissions the agent lacks, surface that single step as a `Maintainer (action):` wait.
