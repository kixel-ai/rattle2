# [XS] Declare explicit cpus on [tests.prove] in quest.toml

## Goal

Prevent `snek prove` inside `just ci` and `Queue build / Build` from being stranded at `QUEST_WORKERS=1` for its entire run (which caused PR [#709](https://github.com/kixel-ai/snek/pull/709)'s queue build to time out at 55 minutes running one theorem at a time after all 33 sibling tasks had already finished) by declaring an explicit `cpus` reservation on `[tests.prove]` in [`quest.toml`](/quest.toml), consuming [`kixel-ai/quest#2985`](https://github.com/kixel-ai/quest/pull/2985)'s CPU-lease-aligned `QUEST_WORKERS` contract while keeping proven [`rattle/snek_schedule`](/rattle/snek_schedule), [`rattle/snek_runner`](/rattle/snek_runner), and host-wide [`HeavySlots`](/snek/src/heavy.rs) untouched.

Non-goals: adding a dynamic `QUEST_WORKERS_FILE` polling protocol in `snek` (rejected upstream by [`kixel-ai/quest#2972`](https://github.com/kixel-ai/quest/issues/2972) / [`kixel-ai/quest#2974`](https://github.com/kixel-ai/quest/pull/2974) / [`kixel-ai/quest#2985`](https://github.com/kixel-ai/quest/pull/2985) in favor of explicit `cpus` leases), mutating proven `rattle/snek_schedule` or `rattle/snek_runner`, hardcoding a host-size-blind `SNEK_JOBS` override in `quest.toml`, or weakening `HeavySlots`.

## Plan

Decided 2026-12-31 (maintainer, `/quest-back` for [`#773`](https://github.com/kixel-ai/snek/issues/773), revising the 2026-12-30 `QUEST_WORKERS_FILE` plan after [`kixel-ai/quest#2972`](https://github.com/kixel-ai/quest/issues/2972) closed via [`kixel-ai/quest#2974`](https://github.com/kixel-ai/quest/pull/2974) and shipped in [`kixel-ai/quest#2985`](https://github.com/kixel-ai/quest/pull/2985)):
- ✅ Pivot `#773` to declare an explicit `cpus` reservation on `[tests.prove]` in [`quest.toml`](/quest.toml) (consuming `kixel-ai/quest#2985`'s CPU-lease-aligned `QUEST_WORKERS` contract, which gives declared `cpus` tasks their reserved workers and scales down proportionally on smaller or overcommitted hosts) (rejected: building a custom `QUEST_WORKERS_FILE` poller in `snek` without upstream support; dropping `#773` while cold `prove` runs still time out at 1 worker).

Verified baseline on `main`:
- [`kixel-ai/quest#2985`](https://github.com/kixel-ai/quest/pull/2985) shipped on 2026-12-30: a task declaring `cpus = N` in `quest.toml` reserves `N` CPUs and receives its granted CPU lease in `QUEST_WORKERS` (respecting the host budget and scaling down proportionally under overcommit or on smaller hosts, with a floor of 1).
- [`snek/src/jobs.rs:54-75`](/snek/src/jobs.rs#L54-L75) (`proof_budget_for`) clamps ambient `QUEST_WORKERS` to `drive::BUDGET` (`20`, where `drive::HEAVY = 4` and `drive::JOBS = 5` in [`snek/src/drive.rs:34-48`](/snek/src/drive.rs#L34-L48)), and `interpreter_cores_for` caps interpreter cores to `QUEST_WORKERS.min(available)`.
- [`quest.toml`](/quest.toml) `[tests.prove]` currently declares no `cpus` (or `memory`), so `quest test` defaults it to a 4-CPU undeclared batch and drops `QUEST_WORKERS` to `1` whenever many sibling tasks launch together (`Queue build / Build` run `52937341904` hit `exit 124` at 3,304 s running one theorem at a time).

Implementation steps:

1. **Declare explicit `cpus` (and check `memory`) on `[tests.prove]` in [`quest.toml`](/quest.toml):**
   - Set `cpus = 16` (or `20`, matching `drive::BUDGET = 20` / `4–5` heavy proof steps of weight `4` while letting `quest`'s lease allocator scale down proportionally on 8/24/32-core or overcommitted hosts and letting [`HeavySlots`](/snek/src/heavy.rs) enforce host-wide memory/CPU ceilings). Check whether [`scripts/quest_paths.py`](/scripts/quest_paths.py) or [`scripts/quest_paths.toml`](/scripts/quest_paths.toml) preserves/generates `cpus` on `[tests.prove]` so `just quest-paths` stays idempotent.
   - Verify `[tests.prove]` does not set a hardcoded `SNEK_JOBS` override so explicit caller `--env prove:SNEK_JOBS=...` and smaller-host scaling still work.
2. **Verification (proven vs SMT-validated vs tested):**
   - **Proven / SMT-validated:** unchanged (`rattle/snek_schedule`, `rattle/snek_runner`, and all Rattle MIR proofs are untouched).
   - **Tested only:** verify `scripts/quest_paths.py --check`, run `quest test --tier gate --filter prove` (and full `just ci`) on a multi-core host confirming `QUEST_WORKERS` receives the granted CPU lease (> 1) when sibling gate tasks launch alongside `prove`, check behavior under a smaller host budget / overcommit simulation (no deadlock or oversubscription), and verify `just docs` and `just ci` pass.

## Closes

- [just ci: prove keeps one worker for its whole run on a busy host](https://github.com/kixel-ai/snek/issues/773)

## Related

- [Scale rattle theorem --threads from QUEST_WORKERS / host budget instead of hardcoded 12](/quest/m9/scale-prover-threads-from-host-budget.md) - `#791`, coordinates per-step `--threads` with the granted `QUEST_WORKERS` budget
- [Move queue-build.yml to public-linux-arm64 and add scheduled x86-64 nightly](/quest/m9/queue-build-arm64-and-x64-nightly.md) - relies on `[tests.prove]` finishing within `queue-build.yml`'s timeout on `azure-arm`

## Hosts

- linux - verifies `quest test` CPU lease allocation, `just quest-paths`, and `just ci`
