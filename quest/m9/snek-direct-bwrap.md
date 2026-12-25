# [M] Direct bwrap sandbox launcher, decoupled cache key, and weighted parallelism

## Goal

`snek` launches sealed proof sandboxes directly via `bwrap` with atomic, race-free `ld.so.cache` publication, hashes only the canonical sealed sandbox specification into proof cache keys (so host-launcher fixes never trigger full cache wipes), and schedules heavy `theorem` steps separately from light steps to utilize multi-core hosts without OOMing.

Non-goals: weakening sandbox isolation (network, home, or unkeyed file access), changing interactive developer modes of `rattle/sandbox.sh`, or changing Rattle's compiler/stdlib pin.

## Plan

Decided 2026-12-25: ✅ exec `bwrap` directly from `snek` for `--sealed` steps with atomic `ln -T`/`linkat` `ld.so.cache` publication and a decoupled canonical sealed-spec cache key now, absorbing the one-time ~6,300 CPU-s re-prove per x86-64 host before crate count grows to 500+ (rejected: keeping `sandbox.sh` and deferring [#172](https://github.com/kixel-ai/rattle2/issues/172) to the next Rattle pin; gating cache-key cutover on the next pin).

- **Direct host-side `bwrap` launcher ([`snek/src/sandbox.rs`](/snek/src/sandbox.rs)):**
  - Build the exact `bwrap` invocation (`--unshare-user --unshare-ipc --unshare-pid --unshare-uts --unshare-cgroup-try --unshare-net --die-with-parent --new-session --clearenv ...`) directly in `snek` (selecting `/usr/bin/bwrap` when AppArmor restricts unprivileged userns, matching `rattle/sandbox.sh`), eliminating two `bash` process startups per sealed step.
  - Prepare `$roots/<root>.ld.so.cache` atomically before spawning sealed steps: serialize cold initialization with `flock`, write to a temp file, and publish with `link`/`ln -T` (`linkat` / `hard_link` ignoring `AlreadyExists`), never replacing an existing file with `mv -T` (fixing [#172](https://github.com/kixel-ai/rattle2/issues/172)).
  - Keep `rattle/sandbox.sh` solely for interactive non-sealed developer commands (`--build`, `--proofs`, `--offline`), applying the same immutable `ln -T` fix there too so interactive scripts share zero races.
- **Decoupled sealed-spec cache key:**
  - Compute `Sandbox::digest` strictly from the canonical sealed environment specification (runner script `step.sh`, resolved Nix `root` path/hash, canonical mount topology, and fixed environment variables), excluding host-side bootstrap mechanics (`bwrap` discovery, `ld.so.cache` creation, interactive shell helpers).
  - Document the one-time cache-key bump explicitly in the PR and coordinate cleanly with [standalone `snek`](/quest/m9/graduate/snek-standalone.md) (which bundles the runner and `rattle-root` pointer).
- **Resource-weighted parallel sandbox scheduling ([`snek/src/drive.rs`](/snek/src/drive.rs)):**
  - Replace the flat `JOBS = 5` cap (sized for peak 8 GB / 12-thread `theorem` steps) with weighted permits: cap heavy steps (`Kind::Theorem`, `Kind::Trial`) by RAM/thread budget while letting light steps (`Interface`, `Bodies`, `Contracts`, `Typing`, `Print`, `Answers`, `Verdict`) fan out across available cores.
- **Verification (tested, not proven):**
  - Test concurrent cold/warm `ld.so.cache` startup across parallel isolated fixtures without overloading host CPUs, confirming zero `No such file or directory` bind failures.
  - Verify a host-launcher-only edit does not change `Sandbox::digest`, while changing `step.sh`, `root`, or any sealed mount/env entry invalidates the key (with a planted test in `snek/planted.py --rattle`).
  - Run `rattle/test.sh` and measure cold multi-crate proof wall-time and per-step sandbox startup latency before vs after.

## Closes

- [Sandboxes that start together can lose their ld.so.cache](https://github.com/kixel-ai/rattle2/issues/172)

## Related

- [rattle/test.sh failed once in its check of many sandboxes at once](https://github.com/kixel-ai/rattle2/issues/161) - earlier symptom of concurrent sandbox startup
- [Package snek as a standalone multi-repo toolchain](/quest/m9/graduate/snek-standalone.md) - bundles sandbox runner and `rattle-root` for external repos
- [Sub-second snek status, O(V+E) Rust scheduler, and multi-crate check](/quest/m9/snek-scale-status.md) - companion fast-path scaling for `status` and `Session::next`
- [Move snek's core to a native Rattle binary](/quest/m12/snek-native-rattle.md) - native shell adopts the same direct `bwrap` execution model settled in [PR 276](https://github.com/kixel-ai/rattle2/pull/276)

## Hosts

- linux - `bwrap` and Rattle proof sandboxes require Linux
- x86_64 - Rattle proofs run only on x86-64 Linux
