# [M] Tier snek test targets between blocking gate and nightly/release sweeps

## Goal

Cut `[tests.crates]` (`snek test --strict-targets`, measured up to 1,033s / ~4.3 CPU-h per single run on `15 CPUs, 41 GiB`) cold-rebuild CPU burn by ~45–55% (~150–280 CPU-h/7d) by removing duplicate 32-bit build-only sweeps (`web` 55 build-only + `armv7-gnu` 55 build-only = 110 redundant cross-compiles) and scoping blocking `release` (`-O3`, `debug_assertions` off) to `mir2rs-rt` runtime tests + SIMD/core non-shadow crates while keeping full 32-bit `wasm32` layout coverage (11 tested + 41 build-only + `no spike`) in the blocking gate and running full 58-crate `release` + `web` + `armv7-gnu` on both x86-64 and ARM64 nightlies (enforced before release).

Non-goals: dropping any `snek test` target permanently, dropping 32-bit layout checks (`docs/testing.md:57`) for non-`test-32bit` crates in the gate, dropping `debug_assertions`-off (`release`) testing of `mir2rs-rt` (`rt.rs:242`, `simd.rs:1666`) in the gate, weakening Miri concurrency controls (tracked in [`/quest/m9/bound-miri-concurrency-and-budget.md`](/quest/m9/bound-miri-concurrency-and-budget.md)), or changing `~/.cache/snek/tests` pass-key format across tiers.

## Plan

Decided 2027-01-01 (orchestrator, `/quest-plan` CPU/CI audit):
- ✅ Add a host-filtered `--profile gate` flag to `snek test` (filtering foreign-arch targets cleanly under `--strict-targets`, unlike explicit `--target <group>`) that runs `debug`, `asan` (`-O2`, all 58 crates), `tsan`, host/wasm SIMD (`scalar`, `simd128`, `neon`/`avx2`, `no-avx2`/`no-fma`), full `wasm32` (11 tested + 41 build-only + `no spike`, preserving 32-bit layout/constant checks for every crate), and `release` (`-O3`, `debug_assertions` off) for `mir2rs-rt` runtime tests + SIMD + core non-shadow crates (`boundary`, `h264_transform`, `kodecs_h264`, `mir2rs_portability`, `moq_mux_core`, `moq_wire`, `slab`, `spike`, `varint`, `views`, `wire_simd`); run full 58-crate `release` + `web` (55 build-only) + `armv7-gnu` (55 build-only) in `tier = "nightly"` `[tests.crates-nightly]` on both x86-64 and ARM64 nightlies with identical `~/.cache/snek/tests` pass keys (rejected: dropping all 41 `wasm32` build-only crates from the gate, which loses 32-bit layout checks on PRs; dropping `release` completely from the gate, which leaves `cfg(not(debug_assertions))` branches in `mir2rs-rt/src/rt.rs:242` and `simd.rs:1666` untested on PRs; using `--target gate`, which `cli.rs:63-69` refuses under `--strict-targets` when a host skips foreign-arch SIMD targets).

Verified baseline on `main`:
- [`snek/src/testing/targets.rs:286-411`](/snek/src/testing/targets.rs#L286-L411) runs 10 targets by default on ARM64 Linux (`debug`, `release`, `scalar`, `simd128`, `neon`, `asan`, `tsan`, `wasm32`, `web`, `armv7-gnu`).
- [`snek/src/tester/cli.rs:63-69`](/snek/src/tester/cli.rs#L63-L69) refuses any explicitly named `--target <GROUP>` under `--strict-targets` if `choose()` places a foreign-arch target (like `avx2` on ARM64 or `neon` on x86-64) in `chosen.skipped`; only default-style profile selection skips foreign-arch targets cleanly while still requiring runnable targets (`wasmtime`, `linux32`, etc.).
- [`mir2rs-rt/src/rt.rs:242`](/mir2rs-rt/src/rt.rs#L242) and [`mir2rs-rt/src/simd.rs:1666`](/mir2rs-rt/src/simd.rs#L1666) branch on `cfg(debug_assertions)`: `asan` and the SIMD targets keep debug assertions enabled, so `release` is the only target exercising unchecked 64-bit release code paths.
- [`docs/testing.md`](/docs/testing.md#which-tests-run-on-32-bits) relies on 32-bit build-only sweeps to prove layouts and constants fit for crates without `test-32bit = true`; keeping `wasm32`'s 41 build-only crates in the gate preserves that invariant on every PR while retiring the 110 duplicate 32-bit build-only compiles (`web` 55 + `armv7-gnu` 55) to nightly.
- In live ARM64 Queue run `53085739199` (PR `#885`), `[tests.crates]` took **1,032.7s** (17.2m, ~4.3 CPU-h), of which `web` (74s), `armv7-gnu` (58s), and full 58-crate `release` (~300s+) accounted for ~45–55% of total build/test work.

Implementation steps:

1. **Add `--profile gate` selection to [`snek/src/testing/targets.rs`](/snek/src/testing/targets.rs), [`snek/src/tester/cli.rs`](/snek/src/tester/cli.rs), and [`snek/src/tester.rs`](/snek/src/tester.rs):**
   - Add a `--profile <full|gate>` option (default `full`, conflicting with explicit `--target` if desired) that filters targets by host architecture exactly like default selection (so `--strict-targets --profile gate` never fails on `avx2` on ARM64 or `neon` on x86-64, while still requiring runnable host targets like `wasmtime`).
   - Under `--profile gate`:
     - Include `debug`, `asan`, `tsan`, runnable SIMD targets (`scalar`, `simd128`, `neon` on ARM64, `avx2`/`no-avx2`/`no-fma` on x86-64), and full `wasm32` (11 tested + 41 build-only + `refuses: &["spike"]`).
     - Include `release` scoped to `mir2rs-rt` runtime tests (`runtime: Some("")`) plus SIMD and core non-shadow crates (`boundary`, `h264_transform`, `kodecs_h264`, `mir2rs_portability`, `moq_mux_core`, `moq_wire`, `slab`, `spike`, `varint`, `views`, `wire_simd`) so `cfg(not(debug_assertions))` paths in `rt.rs:242` and `simd.rs:1666` remain gate-tested on every PR without compiling 45+ frozen shadow ports at `-O3`.
     - Omit `web` (55 build-only) and `armv7-gnu` (55 build-only).
   - Keep `Target::settings()` ([`snek/src/testing/targets.rs:148-174`](/snek/src/testing/targets.rs#L148-L174)) and `~/.cache/snek/tests` pass keys completely unchanged so every crate passing in `--profile gate` is reused with zero recompile by `--profile full` and `crates-nightly`.

2. **Split `[tests.crates]` in [`quest.toml`](/quest.toml#L2079-L2125) into gate and nightly tasks:**
   - Update `[tests.crates]` (`tier = "gate"`) to invoke `rattle/snek.sh test --strict-targets --profile gate`.
   - Add `[tests.crates-nightly]` (`tier = "nightly"`, reusing the same `paths` and `after = ["snek", "mir"]`) running `rattle/snek.sh test --strict-targets --target release,web,armv7-gnu`, executed on both `x86-nightly.yml` and `arm64-nightly.yml` (and enforced before release per [`/quest/m9/tier-heavy-gate-checks-to-nightly-and-release.md`](/quest/m9/tier-heavy-gate-checks-to-nightly-and-release.md), so ARM64 `-O3` NEON `release` coverage across all 58 crates is never lost).
   - Regenerate `quest.toml` via `just quest-paths` and verify `scripts/quest_paths.py --check`.

3. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:** unit tests in [`snek/src/testing/targets/test.rs`](/snek/src/testing/targets/test.rs) and [`snek/src/tester/test.rs`](/snek/src/tester/test.rs) verifying `--strict-targets --profile gate` succeeds on both `x86_64-linux` and `aarch64-linux` host structs (skipping foreign-arch targets without error while still failing when a runnable target is missing), verifying `mir2rs-rt` + SIMD crates run in `release` and all 52 crates build/test on `wasm32` in `gate`, verifying `~/.cache/snek/tests` pass-key identity between `gate` and `full`, `just quest-paths`, and `nix develop --command just ci`.

## Required

- [Move heavy non-PR-blocking validation suites to Quest nightly and release-gate tiers](/quest/m9/tier-heavy-gate-checks-to-nightly-and-release.md) - adds `arm64-nightly.yml`, wires `tier = "nightly"` on both x86-64 and ARM64, and enforces green nightlies in `release.yml` so `crates-nightly` runs on both architectures before demoting targets from the gate

## Related

- [Bound Miri concurrency to one CPU- and memory-aware budget](/quest/m9/bound-miri-concurrency-and-budget.md) - sibling `snek/src/tester.rs` resource-bounding work

## Hosts

- linux - runs `cargo test -p snek testing:: tester::`, `just quest-paths`, and `just ci`
- aarch64 - verifies `--strict-targets --profile gate` and measures `[tests.crates]` speedup on ARM64 Linux
- x86_64 - verifies `--strict-targets --profile gate` on x86-64 Linux
