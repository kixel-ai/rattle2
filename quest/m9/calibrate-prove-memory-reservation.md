# [S] Complete x86-64 cold prove, concurrency, and crates memory calibration

## Goal

Finish the remaining memory-reservation verification and calibration for [`#1010`](https://github.com/kixel-ai/snek/issues/1010) after [PR `#1026`](https://github.com/kixel-ai/snek/pull/1026) lowered `[tests.prove]` and `[tests.docs-status]` from `memory = "45G"` to `memory = "18G"` (with `cpus = 16` unchanged):

1. Confirm `[tests.prove]` and `[tests.docs-status]` (`18G`, +10% headroom) with complete cold runs on `x86_64-linux` (24–32 CPU host class and/or `azure-x64` at 32-CPU concurrency).
2. Run two concurrent `[tests.prove]` gates on `azure-arm` to verify parallel execution on distinct host-wide heavy slots without contention.
3. Measure the `SNEK_JOBS` (2, 3, 4) peak-RSS vs wall-time curve if x86-64 cold runs or smaller hosts show `18G` needs further tightening (never shrinking the host-wide `SNEK_HEAVY_SLOTS` pool).
4. Measure a complete cold `[tests.crates]` run (currently `cpus = 15`, `memory = "41G"` in [`quest.toml`](/quest.toml)) and calibrate its reservation with +10% headroom (or file a focused follow-up if out of scope).

Non-goals: guessing a lower static `memory` value without a complete cold measurement, silently oversubscribing hosts below the proven peak, changing Rattle prover thread scaling inside the 6 proven kernel crates (tracked in [`scale-prover-threads-from-host-budget.md`](/quest/m23/scale-prover-threads-from-host-budget.md)), or folding [`#1012`](https://github.com/kixel-ai/snek/issues/1012)'s FFI driver / Swift / `slab` scope work here.

## Plan

Completed in [PR `#1026`](https://github.com/kixel-ai/snek/pull/1026) (2027-01-02, orchestrator decision):
- ✅ Complete cold `[tests.prove]` on 128-CPU `azure-arm` (`QUEST_WORKERS=16`, unset `SNEK_JOBS`, private empty `XDG_CACHE_HOME`, 3,404 cold steps executed, 0 cached, 1,296 s wall, 12.56 avg CPUs, 34.67 peak 1 s CPUs):
  - Non-reclaimable working set (`memory.current - active_file - inactive_file + swap`, matching Quest's Linux sampler): **15.53 GiB** (`anon` 15.26 GiB, `swap` 0.04 GiB; `+10% = 17.08 GiB` -> `18G`), occurring during `prove-check`.
  - Kernel cgroup `memory.peak` (including 20.50 GiB of reclaimable `inactive_file` page cache): **35.99 GiB**.
- ✅ Fleet gate profiles (`task:prove`, last 20 runs per host in `~/.local/state/quest/gate/profiles-v1-<host>.sqlite`): maxima **13.99 GiB** on `azure-x64`, **12.99 GiB** on `fedora`, **10.66 GiB** on `desktop`, and **9.39 GiB** on `azure-arm`.
- ✅ Verified `[tests.docs-status]` runs a strict subset of `[tests.prove]` (`toolchain` + `prove --check` at `cpus = 16`, followed sequentially by `status --json` and `docs/catalog.py --check`, which peaked at 1.22–1.46 GiB warm across hosts), and verified `quest test` never grants more than declared `cpus = 16` (`QUEST_WORKERS <= 16`).
- ✅ Lowered `[tests.prove]` and `[tests.docs-status]` in [`quest.toml`](/quest.toml) from `45G` to `18G` (`cpus = 16` unchanged), unblocking 24–32 CPU hosts (`fedora` 36.23 GiB gated pool, `desktop`).
- ✅ Left `[tests.crates]` at `41G`; Quest gate profiles over the last 20 runs per host peaked at **18.01 GiB** on `azure-arm`, **17.12 GiB** on `azure-x64`, and **15.40 GiB** on `fedora`, without a complete cold run yet.

Remaining implementation steps:

1. **Complete cold x86-64 verification (`prove` and `docs-status`):**
   - Run complete cold `[tests.prove]` and `[tests.docs-status]` in a private empty `XDG_CACHE_HOME` on a 24–32 CPU `x86_64-linux` host (`fedora` / `desktop`) and/or `azure-x64` at `QUEST_WORKERS=16`.
   - Confirm non-reclaimable peak RSS + 10% headroom <= `18G` (adjusting `memory` or bounding per-run `SNEK_JOBS` if x86-64 peaks higher).
2. **Concurrency and `SNEK_JOBS` verification:**
   - Measure two concurrent `[tests.prove]` gates on `azure-arm` sharing a private `heavy-slots` directory to verify parallel execution on distinct host-wide slots without contention.
   - If tighter per-run memory is needed on smaller hosts, sweep `SNEK_JOBS` = 2, 3, 4 (never setting `SNEK_HEAVY_SLOTS`) and verify fail-closed parsing and clean slot release on cancellation.
3. **Cold `[tests.crates]` measurement and calibration:**
   - Run a complete cold `[tests.crates]` (`rattle/snek.sh test --strict-targets` with empty private `~/.cache/snek/tests` and `target`) on `x86_64-linux` and `azure-arm`.
   - Calibrate `[tests.crates]` from `41G` to measured peak + 10% headroom and update the [`quest.toml`](/quest.toml) header comment.
4. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged.
   - **Tested only:** record all measurements in PR `## Validation`, confirm measured peak * 1.10 <= declared `memory` on every tested host, and run `just fix`, `scripts/quest_paths.py --check`, `quest check`, and `nix develop --command just ci`.

## Closes

- [tests.prove reserves 45 GB, so one CI run locks smaller hosts](https://github.com/kixel-ai/snek/issues/1010)

## Related

- [Scale prover threads and memory budget from host limits](/quest/m23/scale-prover-threads-from-host-budget.md) - longer-term prover-kernel thread/memory scaling across Rattle crates
- [Fix just/miri.sh double quest gate budget collapse](/quest/m9/fix-miri-budget-double-gate.md) - sibling `quest gate` reservation/budget calibration
- [Tier heavy gate checks to nightly and release gates with exact-SHA release verification](/quest/m9/tier-heavy-gate-checks-to-nightly-and-release.md) - open PR `#919` also edits `[tests.prove]` in `quest.toml`

## Hosts

- linux - measures full cold `prove`, `docs-status`, and `crates` cgroup RSS under `quest gate`
- x86_64 - verifies `18G` on 24–32 CPU hosts and measures cold `crates`
- aarch64 - verifies two concurrent `prove` gates and cold `crates` on 128-CPU `azure-arm`
