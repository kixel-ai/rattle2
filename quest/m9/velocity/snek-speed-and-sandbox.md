# [M] Optimize snek runtime and fix sandbox concurrency and cache keys

## Goal

Eliminate `snek`'s unoptimized debug overhead and O(N²) scheduler stall, fix the concurrent `ld.so.cache` race in [`rattle/sandbox.sh`](/rattle/sandbox.sh), and stop comments in `sandbox.sh` from invalidating every cached proof step.

Non-goals: weakening sandbox isolation or skipping proof re-runs when executable sandbox policy changes.

## Plan

- **Compile `snek` optimized in dev profile ([`Cargo.toml`](/Cargo.toml)):**
  - Add `[profile.dev.package.snek] opt-level = 2` (matching the existing dev overrides for `sha2`, `zstd-sys`, `mir2rs`, `rattle-ir`, and `snek_*`) so `rattle/snek.sh` stops executing unoptimized `snek` on every `just` command.
- **Event-driven `Session::next` ([`snek/src/session.rs`](/snek/src/session.rs)):**
  - Replace the O(N²) full scan in `Session::next` (which rebuilds `BTreeMap` inputs and re-runs `resolve` for every waiting step on each call) with reverse-dependency tracking (`dependents[step]`) and a ready queue / priority order by `Kind`, caching each step's resolved inputs once all predecessors finish.
  - Benchmark unchanged `rattle/snek.sh status` before and after to confirm the 20s CPU stall in [`#246`](https://github.com/kixel-ai/rattle2/issues/246) drops by an order of magnitude.
- **Fix concurrent `ld.so.cache` race ([`rattle/sandbox.sh`](/rattle/sandbox.sh)):**
  - Guard creation of `$libraries` (`*.ld.so.cache`) with `flock` (mirroring `$link.lock` on line 82) and avoid overwriting an already-present cache file, closing [`#172`](https://github.com/kixel-ai/rattle2/issues/172) and [`#161`](https://github.com/kixel-ai/rattle2/issues/161).
  - Stress-test parallel fresh-root sandbox launches in `rattle/test.sh` (without loading host CPU; run bounded parallel spawns against a clean temp cache dir) to verify zero `bwrap: Can't bind mount ...ld.so.cache` failures.
- **Comment-insensitive sandbox policy digest ([`snek/src/sandbox.rs`](/snek/src/sandbox.rs)):**
  - Normalize `sandbox.sh` before hashing it into `Sandbox::digest` (strip `#` comment lines and blank lines while preserving all executable lines), with a unit test verifying a comment-only edit keeps the same digest while any flag/mount/env edit changes it. Fix the stale "code we don't trust" comment in [`rattle/sandbox.sh`](/rattle/sandbox.sh) once the digest ignores comments.

## Closes

- [snek status spends most of its time in Session::next](https://github.com/kixel-ai/rattle2/issues/246)
- [Sandboxes that start together can lose their ld.so.cache](https://github.com/kixel-ai/rattle2/issues/172)
- [rattle/test.sh failed once in its check of many sandboxes at once](https://github.com/kixel-ai/rattle2/issues/161)

## Related

- [Package snek as a standalone multi-repo toolchain](/quest/m9/graduate/snek-standalone.md) - bundles `sandbox.sh` inside `snek`
- [Move snek's core to a native Rattle binary](/quest/m12/snek-native-rattle.md) - mirror O(1) ready-queue scheduling in `snek_schedule` if needed at cutover

## Hosts

- linux - parallel sandbox stress test and proof cache checks require x86-64 Linux
- x86_64
