# [M] Perf/bugfix-only kixel-ai/rattle fork and released binary

## Goal

A perf/bugfix-only `kixel-ai/rattle` fork on Linux (zero language extensions) cherry-picks the clean upstream performance PRs, builds and publishes a reproducible Linux binary + pre-checked stdlib bundle, and re-checks published verdicts with the unpatched upstream judge and a fresh empty cache.

## Plan

- Fork `anthropics/rattle` at `3237c1496bb7566637d2bacf51c67d8c984d4e56` into `kixel-ai/rattle` strictly for perf/bugfix cherry-picks (skip `openrattleorg/rattle`, which is 3,059 commits diverged with none of the perf PRs).
- Cherry-pick the clean perf PRs indexed in [anthropics/rattle#1637](https://github.com/anthropics/rattle/pull/1637) (`#219`, `#226`, `#220`, `#1547`, `#1628`, `#382`, `#249` + `#392` resolving the single shared import in `interpreter/src/machine/statics.rt`, `#1165`, `#259`, `#1548`, `#1629`, `#1635`; `#388` is docs-only). Audit [PR #105](https://github.com/anthropics/rattle/pull/105) (`antt/judge` 243× speedup) separately because it edits the trusted judge.
- Build reproducibly on `azure-x64` inside `rattle/sandbox.sh`, publish the Linux binary + pre-checked stdlib bundle (matching [toolchain](/quest/m1/toolchain.md)'s format), and pin its SHA-256 in `rattle/pin.sh`.
- Keep the trust base explicit per `AGENTS.md`: use the fork for fast iteration, add a `just verify-upstream` command that re-checks published verdicts with the unpatched upstream `3237c149` judge and a fresh empty cache, and name the fork in README's trust table.
- Record before/after cold and warm timings on `rattle/spike` and `kongest`. If creating `kixel-ai/rattle` needs org permissions the agent lacks, raise a single `Maintainer (action):` wait.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64

## Required

- [Non-Bazel driver and pre-checked stdlib bundle](/quest/m1/toolchain.md) - defines the bundle layout, pin format, and driver that the fork release plugs into
