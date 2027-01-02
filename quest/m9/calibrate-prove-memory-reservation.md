# [S] Measure and calibrate prove, docs-status, and crates memory reservations across host sizes

## Goal

Measure complete cold `[tests.prove]` and `[tests.docs-status]` peak RSS and CPU utilization across 24–32 CPU x86-64 hosts (39.5 GB gated pool) and 128-CPU `azure-arm`, correlate peak memory with per-run worker concurrency (`SNEK_JOBS` / `proof_budget`) and `snek/src/heavy.rs` heavy-slot concurrency, and calibrate `[tests.prove]` and `[tests.docs-status]` in [`quest.toml`](/quest.toml) (currently both `cpus = 16`, `memory = "45G"`) — bounding per-run concurrency via `SNEK_JOBS` inside the gate task if needed (never shrinking the host-wide `SNEK_HEAVY_SLOTS` pool) so declared memory is a proven upper bound (+10% headroom per [`quest.toml:37-40`](/quest.toml#L37-L40)) that stops locking smaller hosts while remaining fail-closed against oversubscription. Also check sibling `[tests.crates]` (`cpus = 15`, `memory = "41G"` at [`quest.toml:2111-2114`](/quest.toml#L2111-L2114)), calibrating it if measured on the same hosts or filing a follow-up issue if out of scope.

Non-goals: guessing a lower static `memory` value from the cancelled 12.7 GB run in [`#1010`](https://github.com/kixel-ai/snek/issues/1010), silently oversubscribing hosts below the proven peak, changing Rattle prover thread scaling inside the 6 proven kernel crates (tracked in [`scale-prover-threads-from-host-budget.md`](/quest/m23/scale-prover-threads-from-host-budget.md)), or folding [`#1012`](https://github.com/kixel-ai/snek/issues/1012)'s FFI driver / Swift / `slab` scope work here.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-import` for [`#1010`](https://github.com/kixel-ai/snek/issues/1010)):
- ✅ Plan as a `[S]` `m9` measurement-and-calibration quest covering both `[tests.prove]` and its missed `"45G"` sibling `[tests.docs-status]` (and auditing `[tests.crates]`'s `"41G"`), keeping it separate from `m23`'s prover-kernel rewrite and from `#1012`'s macOS/FFI reservation cleanup (rejected: immediate fix PR lowering `"45G"` to `"15G"`–`"20G"` from a cancelled run's lower bound; deferring behind `m23` while shared 24–32 CPU hosts stay serialized; bundling `#1012`).

Verified baseline on `main`:
- [`quest.toml:37-40`](/quest.toml#L37-L40) documents the reservation rule: highest CPU/wall and peak GiB from successful `azure-arm` or `#882` fleet peaks, rounded up with Quest's 10% memory headroom.
- [`quest.toml:399-403`](/quest.toml#L399-L403) declares `[tests.prove]` with `cpus = 16`, `memory = "45G"`.
- [`quest.toml:488-491`](/quest.toml#L488-L491) declares `[tests.docs-status]` with `cpus = 16`, `memory = "45G"` (added/updated in PR `#909` because a cold docs-only run invokes `rattle/snek.sh prove --check`). Fixing only `[tests.prove]` would leave `[tests.docs-status]` locking the same 39.5 GB hosts.
- [`quest.toml:2111-2114`](/quest.toml#L2111-L2114) declares `[tests.crates]` with `cpus = 15`, `memory = "41G"`, which also exceeds the 39.5 GB gated pool on 24–32 CPU hosts.
- Why memory scales across host sizes:
  - [`snek/src/heavy.rs:17-22`](/snek/src/heavy.rs#L17-L22) sets `STEP_GIB = 9` (peak `moq_wire_py` theorem 8.09 GiB, `snek_moq_py` 6.6 GiB, `moq_session` 3.8 GiB) and `STEP_CORES = 7`.
  - [`snek/src/heavy.rs:177-180`](/snek/src/heavy.rs#L177-L180) and [`snek/src/heavy.rs:225-229`](/snek/src/heavy.rs#L225-L229) compute `slots_for(cpus, gib) = min(gib / 9, cpus / 7).max(1)`: `3` heavy slots on a 24-CPU host, `4` on a 32-CPU host, vs `18` on 128-CPU `azure-arm` (further bounded per-run by `drive::JOBS = 5` / `BUDGET = 20` at [`snek/src/drive.rs:39-57`](/snek/src/drive.rs#L39-L57) and `QUEST_WORKERS = 16` via `proof_budget` at [`snek/src/jobs.rs:53-75`](/snek/src/jobs.rs#L53-L75), giving at most `4` concurrent heavy steps).
  - [`snek/src/runner.rs:671`](/snek/src/runner.rs#L671) instantiates `HeavySlots::new(self.store.cache_root(), drive::JOBS)`, which sizes a **host-wide** lockfile pool shared across all `snek` processes ([`snek/src/heavy.rs:41-52`](/snek/src/heavy.rs#L41-L52), [`docs/proving.md:98`](/docs/proving.md)). Setting `SNEK_HEAVY_SLOTS` inside `[tests.prove]` would restrict all concurrent gates on a 128-CPU host to the first `N` lockfiles instead of bounding just one gate run; per-run concurrency must instead be capped with `SNEK_JOBS` ([`snek/src/jobs.rs:53-75`](/snek/src/jobs.rs#L53-L75)), which scales only that single run's `proof_budget` while leaving the host-wide slot pool intact.
- Note overlap: open PR `#919` ([`tier-heavy-gate-checks-to-nightly-and-release.md`](/quest/m9/tier-heavy-gate-checks-to-nightly-and-release.md)) edits `[tests.prove]` in `quest.toml` (`after = ["proof-tools"]`); coordinate cleanly on rebase.

Implementation steps:

1. **Measure complete cold `prove` and `docs-status` runs across host classes (and audit `crates`):**
   - Run complete cold sweeps (clearing only a private/isolated cache so every proof step actually executes) of `[tests.prove]` and `[tests.docs-status]` on:
     - a 24–32 CPU `x86_64-linux` host (39.5 GB gated pool), and
     - 128-CPU `aarch64-linux` (`azure-arm`).
   - Record peak cgroup/RSS memory, peak/average CPU usage, wall time, active `HeavySlots` count, and the peak phase (`theorem`, `verdict`, `prove --tests`, `test_runner.sh`) for each run.
   - Sweep bounded per-run concurrency settings (`SNEK_JOBS` = 2, 3, 4) to measure the exact peak-RSS vs wall-time curve without modifying the host-wide `SNEK_HEAVY_SLOTS` pool.
   - Check `[tests.crates]`'s actual peak RSS on the same 24–32 CPU `x86_64-linux` host (`memory = "41G"` at [`quest.toml:2111-2114`](/quest.toml#L2111-L2114)) to determine whether it also locks those hosts needlessly.
2. **Calibrate reservations and enforce a proven upper bound (fail-closed):**
   - Check whether `kixel-ai/quest` supports host-scaled/CPU-derived memory reservations in `quest.toml` or only static strings.
   - If static reservations apply, choose the highest per-run `SNEK_JOBS` / `cpus` setting in `[tests.prove]` and `[tests.docs-status]` whose measured complete cold peak RSS + 10% headroom fits comfortably below 39.5 GB on 24–32 CPU hosts without unacceptable wall-time regression — **or**, if even `SNEK_JOBS=1`–`2` genuinely exceeds 39.5 GB, document the proof and escalate host-placement policy rather than silently oversubscribing.
   - Measure **two concurrent `[tests.prove]` gates running at once** on `azure-arm` under the chosen `SNEK_JOBS` setting to verify both run in parallel on distinct host-wide heavy slots rather than contending on a shrunk global pool.
   - Update `[tests.prove]` and `[tests.docs-status]` (and `[tests.crates]` if measured and clearly over-reserved; otherwise file a focused follow-up issue with the measurement) plus the comment at [`quest.toml:37-40`](/quest.toml#L37-L40) citing the measured date, hosts, peak RSS, CPU, and headroom calculation.
   - Keep `SNEK_JOBS` / `HeavySlots` fail-closed on invalid values and verify cancellation/cleanup leaves no leaked slot locks.
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged.
   - **Tested only:**
     - Complete cold-run peak RSS + CPU + wall-time measurements (plus the two-concurrent-gates run on `azure-arm`) recorded in PR `## Validation` across both 24–32 CPU `x86_64` and `azure-arm`, confirming measured peak * 1.10 <= declared `memory` on every tested host.
     - Verify on a 24–32 CPU host that running `[tests.prove]` no longer saturates the entire 39.5 GB `quest gate` pool and allows concurrent jobs to start, and verify clean cancellation/restart without stuck slots.
     - Run `just fix`, `scripts/quest_paths.py --check`, and `nix develop --command just ci`.

## Closes

- [tests.prove reserves 45 GB, so one CI run locks smaller hosts](https://github.com/kixel-ai/snek/issues/1010)

## Related

- [Scale prover threads and memory budget from host limits](/quest/m23/scale-prover-threads-from-host-budget.md) - longer-term prover-kernel thread/memory scaling across Rattle crates
- [Fix just/miri.sh double quest gate budget collapse](/quest/m9/fix-miri-budget-double-gate.md) - sibling `quest gate` reservation/budget calibration
- [Tier heavy gate checks to nightly and release gates with exact-SHA release verification](/quest/m9/tier-heavy-gate-checks-to-nightly-and-release.md) - open PR `#919` also edits `[tests.prove]` in `quest.toml`

## Hosts

- linux - measures full cold `prove`, `docs-status`, and `crates` cgroup RSS under `quest gate`
- x86_64 - reproduces and verifies non-locking reservations on 24–32 CPU (39.5 GB pool) hosts
- aarch64 - verifies peak RSS upper bound on 128-CPU `azure-arm` so `memory` never undershoots large hosts
