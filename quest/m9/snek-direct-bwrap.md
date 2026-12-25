# [M] Direct bwrap sandbox launcher and decoupled sealed-spec cache key

## Goal

`snek` launches sealed proof sandboxes directly via `bwrap` with atomic, race-free `ld.so.cache` publication, and hashes the canonical sealed sandbox specification (including the generated `ld.so.cache` digest, `step.sh`, Nix `root`, mounts, and env) into proof cache keys so every file read inside the sandbox stays covered while host-launcher fixes never trigger full cache wipes.

Non-goals: weakening sandbox isolation (network, home, or unkeyed file access), changing step concurrency scheduling (handled in [snek-scale-status.md](/quest/m9/snek-scale-status.md) and [snek-rattle-scale.md](/quest/m12/snek-rattle-scale.md)), changing interactive developer modes of `rattle/sandbox.sh`, or changing Rattle's compiler/stdlib pin.

## Plan

Decided 2026-12-25: ✅ exec `bwrap` directly from `snek` for `--sealed` steps with atomic `ln -T`/`linkat` `ld.so.cache` publication and a decoupled canonical sealed-spec cache key now, absorbing the one-time ~6,300 CPU-s re-prove per x86-64 host before crate count grows to 500+ (rejected: keeping `sandbox.sh` and deferring [#172](https://github.com/kixel-ai/rattle2/issues/172) to the next Rattle pin; gating cache-key cutover on the next pin).

- **Direct host-side `bwrap` launcher ([`snek/src/sandbox.rs`](/snek/src/sandbox.rs)):**
  - Build the exact `bwrap` invocation (`--unshare-user --unshare-ipc --unshare-pid --unshare-uts --unshare-cgroup-try --unshare-net --die-with-parent --new-session --clearenv ...`) directly in `snek` (selecting `/usr/bin/bwrap` when AppArmor restricts unprivileged userns, matching `rattle/sandbox.sh`), eliminating two `bash` process startups per sealed step.
  - Prepare `$roots/<root>.ld.so.cache` atomically before spawning sealed steps: serialize cold initialization with `flock`, write to a temp file, and publish with `link`/`ln -T` (`linkat` / `hard_link` ignoring `AlreadyExists`), never replacing an existing file with `mv -T` (fixing [#172](https://github.com/kixel-ai/rattle2/issues/172)).
  - Keep `rattle/sandbox.sh` solely for interactive non-sealed developer commands (`--build`, `--proofs`, `--offline`), applying the same immutable `ln -T` fix there too so interactive scripts share zero races.
- **Canonical sealed-spec cache key (aligned with [`snek-standalone.md`](/quest/m9/graduate/snek-standalone.md) and [`AGENTS.md`](/AGENTS.md)):**
  - Compute `Sandbox::digest` strictly from everything a sealed step can actually see or execute: the runner script `step.sh`, resolved Nix `root` path/hash, the SHA-256 digest of the bind-mounted `ld.so.cache` bytes, canonical mount topology, and fixed environment variables.
  - Exclude host-side bootstrap mechanics (`bwrap` discovery, `flock`/`linkat` lock logic, interactive `sandbox.sh` helpers) so host-launcher edits never wipe the proof cache, while any change to `ldconfig` output, `ld.so.cache` bytes, `step.sh`, `root`, or sealed mounts/env invalidates the key (satisfying [`AGENTS.md`](/AGENTS.md)'s rule that no proof step may read an unkeyed file).
  - Document the one-time cache-key bump explicitly in the PR; [standalone `snek`](/quest/m9/graduate/snek-standalone.md) uses this exact same sealed-spec key rule so the one-time re-prove is not paid twice.
- **Verification (tested, not proven):**
  - Test concurrent cold/warm `ld.so.cache` startup across parallel isolated fixtures without overloading host CPUs, confirming zero `No such file or directory` bind failures.
  - Verify a host-launcher-only edit (or an edit to interactive `rattle/sandbox.sh`) does not change `Sandbox::digest`, while changing `step.sh`, `root`, `ld.so.cache` bytes, or any sealed mount/env entry invalidates the key (with unit/integration tests in `snek`; `snek/planted.py` is deleted by [`delete-mutants`](/quest/m9/test-purge/delete-mutants.md)).
  - Run `rattle/test.sh` and measure per-step sandbox startup latency before vs after.

## Closes

- [Sandboxes that start together can lose their ld.so.cache](https://github.com/kixel-ai/rattle2/issues/172)

## Related

- [rattle/test.sh failed once in its check of many sandboxes at once](https://github.com/kixel-ai/rattle2/issues/161) - earlier symptom of concurrent sandbox startup
- [Package snek as a standalone multi-repo toolchain](/quest/m9/graduate/snek-standalone.md) - shares the same canonical sealed-spec key rule and bundles `step.sh` + `rattle-root`
- [Sub-second snek status, O(V+E) weighted Rust scheduler, and multi-crate check](/quest/m9/snek-scale-status.md) - companion scaling for `status`, `Session::next`, and weighted concurrency
- [Move snek's core to a native Rattle binary](/quest/m12/snek-native-rattle.md) - native shell adopts this exact direct `bwrap` launcher and sealed-spec digest

## Hosts

- linux - `bwrap` and Rattle proof sandboxes require Linux
- x86_64 - Rattle proofs run only on x86-64 Linux
