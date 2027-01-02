# [M] Move heavy non-PR-blocking validation suites to Quest nightly and release-gate tiers

## Goal

Use Quest's built-in `nightly` and `release-gate` tiers to move heavy, non-PR-essential validation sweeps out of blocking `tier = "gate"` into scheduled nightly CI on both x86-64 ([`.github/workflows/x86-nightly.yml`](/.github/workflows/x86-nightly.yml)) and ARM64 (`.github/workflows/arm64-nightly.yml`), and enforce green nightly/release-gate verification on the exact release commit inside [`.github/workflows/release.yml`](/.github/workflows/release.yml) before publishing, saving ~250–400 CPU-h/7d while preserving every proof, SMT-validation, ARM64/x86-64 FFI, and release verification claim before release.

Non-goals: weakening or skipping 64-bit Rattle MIR proofs (`[tests.prove]`), removing fast representative SMT validation (`[tests.mir2llvm-tv]`) or coverage completeness (`--check-coverage`), removing fast deterministic fuzzing (`[tests.mir2llvm-fuzz]`), or demoting ARM64-host-dependent suites before `.github/workflows/arm64-nightly.yml` is allowlisted and running on `public-linux-arm64`.

## Plan

Decided 2027-01-01 (orchestrator, `/quest-plan` CPU/CI audit):
- ✅ Move heavy all-target / full-packaging / stress suites (`mir2llvm-tv-heavy` `--all-targets`, `ffi-release-reproduce`, full 7-language `ffi-release-consume`, live `snek-ffi-fuzz`, and `rattle/test.sh` slow stress loops) from `tier = "gate"` to `tier = "nightly"` (also covered by `tier = "release-gate"`), enforce a fail-closed check in `release.yml` requiring green x86-64 and ARM64 nightly runs for the exact `GITHUB_SHA` before publishing, and split rollout cleanly so target-independent sweeps (`mir2llvm-tv-heavy`, `ffi-release-reproduce`) run immediately on `x86-nightly.yml` while ARM64-host-dependent sweeps (`ffi-release-consume`, `snek-ffi-fuzz-live`, `prove-end-to-end-stress`) move off the ARM64 queue only once `.github/workflows/arm64-nightly.yml` is allowlisted on `public-linux-arm64` (rejected: demoting ARM64-dependent suites with only an x86-64 nightly; relying on a manual `just ci-release` recipe without a `release.yml` gate; keeping multi-minute all-target/packaging/stress sweeps blocking every PR).

Verified baseline on `main`:
- 7-day gate burn: `just ci` ran 946 times (**1,490.8 CPU-h**, avg 999s / p90 2,911s); `prove-end-to-end` ran 135 times (**50.1 CPU-h**, avg 354s, running 250–310s serially `after = ["prove"]` in every Queue run); `ffi-release-consume` ran 184 times (**12.2h wall**, avg 239s, 4 CPUs / 10 GiB RAM).
- `quest test` natively supports `--tier gate`, `--tier nightly`, and `--tier release-gate` (where each tier includes earlier tiers).
- [`.github/workflows/x86-nightly.yml`](/.github/workflows/x86-nightly.yml) completes in ~15.5m out of its 90m timeout on `public-async`; [`.github/workflows/queue-build.yml`](/.github/workflows/queue-build.yml) is currently the only scheduled/automated ARM64 runner (`public-linux-arm64`), and [`.github/workflows/release.yml`](/.github/workflows/release.yml) publishes on `workflow_dispatch` without verifying that nightly checks passed for `GITHUB_SHA`.

Blocking (`tier = "gate"`) vs async (`tier = "nightly"` / `release-gate`) split:
- **Stays blocking in `tier = "gate"`:**
  - Fast lint/integrity: `format`, `lint`, `docs`, `quest-check`, `quest-paths` (`--check`), `quest-schema`, `uploaded`, `packaging`, `install`, `site`, `repos`, `remote-sync`.
  - Proofs & kernel: `prove`, `docs-status`, `runner-regressions`, `standalone`, `plans`, `plans-standing`, `prove-end-to-end` core smoke (~30–45s: sound/unsound contracts, MIR hash/check, fetch/upload, `--affected`).
  - Compilers & SMT: `clippy`, `tools`, `emit`, `crates` (full target matrix stays blocking in `tier = "gate"`), `native`, `mir2llvm`, `mir2llvm-web`, `mir2llvm-tv` (`--fast` + `--check-coverage` + `cargo test -p mir2llvm-tv` unit & negative controls), `snek-tv`, `mir2llvm-fuzz` (Tier 1, ~22s), `mir2llvm-fuzz-rt` (~26s).
  - FFI & drivers: `snek-ffi` (unit + ABI lock), narrowed per-language `snek-ffi-{c,libraries,python,kotlin,javascript}`, `ffi`, `[tests.snek-ffi-drivers]` (`snek-ffi/drivers/test.sh` ~30s negative controls, deriving all 8 `courier` + `courier_raw` + `courier_{c,kt,node,node_raw,py,pyraw}` crate paths via `quest_paths.py`), and `cargo test -q -p snek-ffi-fuzz` unit tests (~3s).
- **Moves to `tier = "nightly"` (and enforced before publish in `release.yml`):**
  - **Target-independent / cross-target (covered on `x86-nightly.yml` immediately):**
    - `[tests.mir2llvm-tv-heavy]` (`10 CPUs, 31 GiB`): `--all-targets` full-matrix SMT validation across all targets/features/CGU configs (including `linux-arm64` and `mac-arm64` pre-`opt` IR) and the 3 largest crates (`moq_model`, `moq_route`, `kuic_connection`).
    - `[tests.ffi-release-reproduce]`: 2× fresh-checkout byte-reproducibility across all 8 languages and all targets.
  - **Host-arch-dependent (runs on both `x86-nightly.yml` and `arm64-nightly.yml`):**
    - `[tests.ffi-release-consume]`: full 7-language `moq_wire` external package install/venv/CMake/Go/Kotlin/Node/Bun replay matrix for host architecture (`linux-x64` on x86-64 nightly, `linux-arm64` on ARM64 nightly).
    - `[tests.snek-ffi-fuzz-live]`: live 7-language Rattle compiler fuzzing (`snek-ffi-fuzz/run.sh --test` + `--start 1 --seeds 2`, 83–123s; deeper nightly fuzzing is separately planned in [`scheduled-deep-differential-fuzzing.md`](/quest/m12/scheduled-deep-differential-fuzzing.md), which is not yet active and is not relied on here).
    - `[tests.prove-end-to-end-stress]`: slow stress scenarios split from [`rattle/test.sh`](/rattle/test.sh) (10×4 concurrent `ldconfig` sandbox loop, `snek cache prune --cache-gb 0` cold-reprove cycles, 32-seed unreliable interpreter loop, external-git `lookup` matrix, multi-crate FFI proof matrix).

Implementation steps:

1. **Split [`rattle/test.sh`](/rattle/test.sh) into `--smoke` core vs `--stress` full mode:**
   - Support `--smoke` / `--stress` selectors in `rattle/test.sh` so `[tests.prove-end-to-end]` runs the fail-closed core contract/hash/fetch/upload/tampered-cache smoke (~30–45s) in `tier = "gate"`, and `[tests.prove-end-to-end-stress]` runs the slow stress scenarios in `tier = "nightly"`.
   - Decouple `[tests.prove-end-to-end]` from `after = ["prove"]` on non-x86-64 hosts (initializing `snek toolchain` once in a lightweight setup step) so it does not sit idle behind a full repo `prove`; on x86-64 Linux, keep its dependency on the bootstrapped `snek_runner`.

2. **Re-tier heavy suites in [`quest.toml`](/quest.toml) and [`scripts/quest_paths.toml`](/scripts/quest_paths.toml):**
   - Move `cargo test -p mir2llvm-tv` and `--check-coverage` into `[tests.mir2llvm-tv]` (`tier = "gate"`), and set `[tests.mir2llvm-tv-heavy]` (`--all-targets`) to `tier = "nightly"`.
   - Ensure `snek-ffi/drivers/test.sh` is extracted into `[tests.snek-ffi-drivers]` (`tier = "gate"`, `cache = false`, deriving all eight courier crates via `glue = ["c", "kt", "node", "py"]`—if not already landed by [`split-quest-paths-tests-and-narrow-ffi-scoping.md`](/quest/m9/split-quest-paths-tests-and-narrow-ffi-scoping.md)); set `[tests.ffi-release-consume]` and `[tests.ffi-release-reproduce]` to `tier = "nightly"`.
   - Split `[tests.snek-ffi-fuzz]` into fast `cargo test -q -p snek-ffi-fuzz` (`tier = "gate"`) and `[tests.snek-ffi-fuzz-live]` (`tier = "nightly"`).
   - Regenerate `quest.toml` via `just quest-paths` and verify `scripts/quest_paths.py --check`.

3. **Add scheduled ARM64 nightly + enforce pre-release gate in [`.github/workflows/release.yml`](/.github/workflows/release.yml):**
   - Extend [`.github/workflows/x86-nightly.yml`](/.github/workflows/x86-nightly.yml) to run the `nightly` tier tasks alongside its existing x86-64 proving, SIMD, and `rs-bench` checks (splitting into parallel jobs on `public-async` if total runtime approaches 60m).
   - Add `.github/workflows/arm64-nightly.yml` (scheduled daily + `workflow_dispatch` on `[self-hosted, public-linux-arm64]`, guarded on `github.repository == 'kixel-ai/snek' && github.ref == 'refs/heads/main'`) running `quest test --tier nightly --all` for ARM64 host-dependent suites (`ffi-release-consume`, `snek-ffi-fuzz-live`, and `prove-end-to-end-stress`; full `crates` stays blocking in `tier = "gate"`). Do not demote ARM64-host-dependent suites out of `tier = "gate"` until `arm64-nightly.yml` is allowlisted on `public-linux-arm64` in `kixel-ai/dotfiles` (file/track the allowlist PR or issue before cutting over those suites).
   - Add a `require-nightly` job before `publish` in [`.github/workflows/release.yml`](/.github/workflows/release.yml) (on `main`) that queries GitHub Actions via `gh api` and **fails closed** unless `x86-nightly.yml` has a `conclusion == "success"` run on the exact `GITHUB_SHA` being released; add the matching `arm64-nightly.yml` check to `require-nightly` in the exact same cutover PR that activates `arm64-nightly.yml` and moves ARM64-host-dependent suites out of `tier = "gate"` (so releases are neither unguarded nor deadlocked while `arm64-nightly.yml` waits for its runner allowlist).
   - Add `just ci-release` (`quest test --tier release-gate --all`) in [`justfile`](/justfile) and document the exact gate vs nightly vs pre-release matrix in [`docs/development.md`](/docs/development.md) and [`docs/testing.md`](/docs/testing.md).

4. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged (`[tests.prove]` stays blocking in `tier = "gate"`).
   - **SMT-validated (`mir2llvm-tv`):** representative native + `wasm32` targets + `--check-coverage` + negative controls stay blocking in `tier = "gate"`; `--all-targets` runs nightly and is enforced by `release.yml` before publish.
   - **Tested only:** `just quest-paths`, `scripts/quest_paths.py --check` (including the live scope invariant proving editing `rattle/courier_raw` or `rattle/courier_node` triggers `[tests.snek-ffi-drivers]`), `python3 scripts/quest_paths_test.py`, `quest test --tier gate --json`, `quest test --tier nightly --json`, `rattle/test.sh --smoke`, `release.yml` SHA-gate negative control (untested SHA fails before publish), and `nix develop --command just ci`.

## Related

- [Restore x86-64 nightly coverage, fix quest_paths bugs, and replace duplicated [frozen] allowlists](/quest/m9/fix-x86-nightly-coverage-and-quest-paths-hygiene.md) - coordinates `x86-nightly.yml` updates
- [Add scheduled deep differential fuzzing across MIR, Rattle, ThinLTO, and allocators](/quest/m12/scheduled-deep-differential-fuzzing.md) - separately planned deep nightly fuzzing workflow (currently waiting on `kixel-ai/dotfiles#2035`)
- [Fast rattle-ir package loading, mir2rs build pipeline, and parallel C/FFI builds](/quest/m9/fast-rattle-ir-loading-and-build-pipeline.md) - supersedes unstarted `tier-snek-test-targets` with root-cause speedups and re-promotes `ffi-release-consume`/`reproduce` once fast
- [Scale mir2llvm-tv solvers, memoize goal extraction, and deduplicate package loads](/quest/m9/scale-mir2llvm-tv-solvers-and-dedup-loads.md) - re-promotes `mir2llvm-tv-heavy` back to `tier = "gate"` once fast

## Hosts

- linux - verifies `quest.toml` tiers, `rattle/test.sh --smoke`, `scripts/quest_paths_test.py`, and `just ci`
- x86_64 - verifies `x86-nightly.yml` nightly tier runtime fits within timeout
- aarch64 - verifies `arm64-nightly.yml` nightly tier execution on ARM64 Linux
