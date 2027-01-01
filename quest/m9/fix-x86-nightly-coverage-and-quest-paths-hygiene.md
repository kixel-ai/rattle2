# [M] Restore x86-64 nightly coverage, fix quest_paths bugs, and replace duplicated [frozen] allowlists

## Goal

Close the x86-64 CI coverage blind spots introduced when `queue-build.yml` moved to ARM64 ([#833](https://github.com/kixel-ai/snek/pull/833)), fix concrete caching/concurrency bugs in [`scripts/quest_paths.py`](/scripts/quest_paths.py) and [`quest.toml`](/quest.toml) ([#862](https://github.com/kixel-ai/snek/pull/862), [#871](https://github.com/kixel-ai/snek/pull/871), [#893](https://github.com/kixel-ai/snek/pull/893)), decouple and replace the 360-line duplicated `[frozen]` allowlist in [`scripts/quest_paths.toml`](/scripts/quest_paths.toml#L327-L686) with single-source-of-truth derivation, and remove redundant `quest gate just ci` double-gating from [`AGENTS.md`](/AGENTS.md) (line 25).

Non-goals: moving `queue-build.yml` back to saturated `azure-x64`, retiring `scripts/quest_paths.py` entirely ahead of [`kixel-ai/quest#3007`](https://github.com/kixel-ai/quest/issues/3007), or changing `.agents/skills/` rules beyond approved repo instructions.

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` 35h audit):
- ✅ Restore full x86-64 nightly coverage in [`.github/workflows/x86-nightly.yml`](/.github/workflows/x86-nightly.yml), fix `quest_paths.py` (`of_flake()`, `HOST_STATE`, docstring stripping) and `quest.toml` (missing heavy resource reservations on `docs-status` and `snek-ffi-*` / target-dir isolation), decouple and replace `#871`'s 360-line duplicated `[frozen]` allowlists in `scripts/quest_paths.toml` (`#L327-L686`) with single-source-of-truth derivation, fix `.github/workflows/armv7.yml` `push.paths`, and fix [`AGENTS.md`](/AGENTS.md) (line 25) double-gating (`quest gate just ci` -> `just ci`) (rejected: leaving verified x86-64 `snek_runner` regressions, x86-64 `[foreign]` axiom status, x86-64 `mir2llvm`/fuzzing, and x86-64 SysV FFI ABI tests unrun in CI; keeping 360 lines of duplicated allowlists colliding on every graduation PR inside `scripts/quest_paths.toml`).

Verified baseline on `main`:
- [`.github/workflows/x86-nightly.yml`](/.github/workflows/x86-nightly.yml#L29) runs only `--only prove --only prove-end-to-end --only tools` plus SIMD targets and `rs-bench`: `runner-regressions` (verified x86-64 ELF `snek_runner`), `docs-status` (x86-64 `[foreign]` verdict axioms), `mir2llvm`, `mir2llvm-fuzz`, `mir2llvm-fuzz-rt`, `snek-ffi-{c,libraries,python,kotlin,javascript}`, and `standalone` now never run on x86-64 in CI.
- [`.github/workflows/armv7.yml`](/.github/workflows/armv7.yml#L8-L34) omits `snek-ffi/**`, `snek-ts/**`, `snek-semver/**`, `snek-release/**`, and `mir2llvm/**`, which `rattle/snek.sh fetch` compiles on `armv7`.
- [`scripts/quest_paths.py:524-561`](/scripts/quest_paths.py#L524-L561) (`of_flake`) pulls all 14 Nix files (including `android.nix`, `packaging.nix`, `go.nix`, `kotlin.nix`, `tv.nix`) into `[tests.snek-ffi-javascript]` and `[tests.snek-ffi-fuzz]`, over-invalidating their caches.
- [`scripts/quest_paths.py:678-693`](/scripts/quest_paths.py#L678-L693) (`HOST_STATE`) matches `toolchain|fetch|upload` only after `rattle/snek.sh`, missing `$SNEK_BIN` and bare `snek`, and `uncommented()` does not strip Python triple-quoted docstrings.
- [`scripts/quest_paths.toml:327-686`](/scripts/quest_paths.toml#L327-L686) duplicates 360 lines of `[frozen]` allowlists (159 `ports`, 112 `oracle`, 34 `parity`, 26 `pins`, 17 `rust-dialect`, 2 `upstream`) paired with a fragile `PORT` prefix regex (`scripts/quest_paths.py:39-44`) inside the path-derivation script (while lines `275-326` hold live task settings and `[cached-wrappers]` and must stay intact).
- [`quest.toml:456-487`](/quest.toml#L456-L487) (`[tests.docs-status]`) invokes `rattle/snek.sh prove --check` (needed on docs-only edits where `[tests.prove]` is skipped) with no `cpus`/`memory` reservation, and `[tests.snek-ffi-{c,libraries,python,kotlin,javascript}]` lack resource reservations.
- [`AGENTS.md`](/AGENTS.md) (line 25) runs `quest gate just ci` even though `just ci` already calls `quest test --tier gate`.

Implementation steps:

1. **Restore x86-64 nightly coverage and fix `armv7.yml` trigger paths:**
   - Extend [`.github/workflows/x86-nightly.yml`](/.github/workflows/x86-nightly.yml) to cover `runner-regressions`, `docs-status`, `mir2llvm`, `mir2llvm-fuzz`, `mir2llvm-fuzz-rt`, `standalone`, and `snek-ffi-{c,libraries,python,kotlin,javascript}` (or run the full gate excluding pure-portable fast lints already covered on ARM64, verifying runner timeout budget). Remove the temporary `rattle/bit_loops` `--allow-new` bootstrap shim once `main` has a green nightly baseline.
   - Add the missing workspace crates (`snek-ffi/**`, `snek-ts/**`, `snek-semver/**`, `snek-release/**`, `mir2llvm/**`) to [`.github/workflows/armv7.yml`](/.github/workflows/armv7.yml)'s `push.paths`.

2. **Fix `scripts/quest_paths.py` and `quest.toml` bugs:**
   - Fix `of_flake()` (`scripts/quest_paths.py:524-561`) so `#deno` / `#pythons` shells pull only the Nix files that actually define those shells (not every `import ./nix/...` in `flake.nix`), with a negative-control test in `scripts/quest_paths_test.py` proving `android.nix` / `packaging.nix` stay out of `snek-ffi-javascript` and `snek-ffi-fuzz`.
   - Fix `HOST_STATE` (`scripts/quest_paths.py:678-693`) to catch `snek` and `$SNEK_BIN` invocations (not only `rattle/snek.sh`), and make `uncommented()` ignore Python triple-quoted docstrings. Add unit tests for both.
   - Keep the warm `prove --check` inside `[tests.docs-status]` (required on docs-only edits where `[tests.prove]` does not run) and give `[tests.docs-status]` and `[tests.snek-ffi-{c,libraries,python,kotlin,javascript}]` explicit measured `cpus`/`memory` reservations; ensure no two parallel tasks share a `CARGO_TARGET_DIR` (note `[tests.callers]` is removed by [`revert-audit-callers-and-lookup-goal.md`](/quest/m9/revert-audit-callers-and-lookup-goal.md); isolate its target dir if still present).

3. **Decouple and simplify repo-hygiene `[frozen]` checks out of `scripts/quest_paths.py` / `scripts/quest_paths.toml`:**
   - Move repo-hygiene policy checks (no new shadow ports, no new `parity/` workspaces, no new `rust-dialect` or `oracle` shadow entries) out of `scripts/quest_paths.py` so `just quest-paths` / `just fix` stays purely about `quest.toml` path derivation.
   - Replace only the 360-line `[frozen]` table (`scripts/quest_paths.toml:327-686`, preserving lines `1-326`'s live task settings and `[cached-wrappers]`) and fragile `PORT` prefix regex with a compact standalone fast gate check (or `docs/catalog.py` / dedicated script) that derives its known set from existing single sources of truth (e.g. `mir2llvm-tv/coverage.toml` `shadow-exempt`, `snek.toml`, and `rattle/*/snek.toml`) and enforces only monotonic non-growth / explicit role tagging without colliding on duplicated lists in every graduation PR. Include negative-control tests showing a newly added shadow port or `parity/` crate is still rejected loudly.

4. **Fix `AGENTS.md` double-gating and stale guide note:**
   - Update [`AGENTS.md`](/AGENTS.md) (line 25) from `nix develop --command quest gate just ci` to `nix develop --command just ci` (matching `README.md:21`, `docs/development.md:16`, and `justfile:12-13`).
   - Update [`rattle/GUIDE.md`](/rattle/GUIDE.md) (line 54) so it does not claim `zeroize_bytes` is already shipped in the currently pinned compiler (noting it is planned under `m21` / `kixel-ai/rattle#39`).

5. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:** `just quest-paths`, `python3 scripts/quest_paths_test.py`, `just docs`, `just fix`, and `nix develop --command just ci --all`.

## Related

- [Revert snek audit callers (#896) and snek lookup --goal/--conclusion (#852)](/quest/m9/revert-audit-callers-and-lookup-goal.md) - removes `[tests.callers]` which otherwise collides with `[tests.tools]` on `.tmp/targets/tools`
- [`kixel-ai/quest#3007`](https://github.com/kixel-ai/quest/issues/3007) - upstream tracking issue to eventually retire committed `quest.toml` path globs

## Hosts

- linux - verifies `scripts/quest_paths.py`, `quest.toml`, `docs/catalog.py`, and `just ci --all`
