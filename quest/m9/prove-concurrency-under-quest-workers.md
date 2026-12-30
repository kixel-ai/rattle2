# [M] Dynamically follow live quest worker share in snek prove without changing proven snek_schedule

## Goal

Prevent `snek prove` inside `just ci` from remaining pinned to 1 worker for hours after a momentarily busy launch by dynamically consuming [`kixel-ai/quest#2972`](https://github.com/kixel-ai/quest/issues/2972)'s authoritative live worker share (or per-task weight budget) inside `snek`'s Rust driver at step-dispatch and interpreter-acquisition time — keeping proven [`rattle/snek_schedule`](/rattle/snek_schedule/src/schedule.rt)'s immutable `Schedule.budget` and `rattle/snek_runner`'s wire protocol untouched, preserving [`#644`](https://github.com/kixel-ai/snek/issues/644)'s cross-process CPU and memory bounds on both small and 128-core hosts, and keeping the existing static `QUEST_WORKERS` cap as a safe fallback outside `quest` or against older `quest`.

Non-goals: mutating `Schedule.budget` inside proven [`rattle/snek_schedule`](/rattle/snek_schedule/src/schedule.rt) or altering [`rattle/snek_runner`](/rattle/snek_runner)'s wire protocol, adding a host-size-blind static `SNEK_JOBS` override in [`quest.toml`](/quest.toml), polling host idle CPU directly (which races with `quest gate` admission control across concurrent agents), or weakening [`HeavySlots`](/snek/src/heavy.rs) memory/CPU caps.

## Plan

Decided 2026-12-30 (maintainer, `/quest-import` for [`#773`](https://github.com/kixel-ai/snek/issues/773)):
- ✅ Plan `quest/m9/prove-concurrency-under-quest-workers.md` (`[M]`) for dynamic driver-side worker throttling in `snek` paired with cross-repo live host-share / task-weight support in [`kixel-ai/quest#2972`](https://github.com/kixel-ai/quest/issues/2972) while keeping proven `rattle/snek_schedule` immutable (rejected: static host-size-blind environment pin in `quest.toml`; keeping manual `--env prove:SNEK_JOBS=8` workaround).

Verified baseline on `main`:
- [`snek/src/jobs.rs:54-75`](/snek/src/jobs.rs#L54-L75) (`proof_budget` / `proof_budget_for`) and [`snek/src/jobs.rs:96-114`](/snek/src/jobs.rs#L96-L114) (`interpreter_cores` / `interpreter_cores_for`) snapshot `QUEST_WORKERS` once at startup in [`snek/src/main.rs:607-609`](/snek/src/main.rs#L607-L609). When `just ci` launches under heavy transient host contention, `QUEST_WORKERS=1` caps `proof_budget` and `interpreter_cores` to `1` for the entire 2,954-step run (`6,384 s` / `6,413 s` vs `543 s` / `509 s` with `SNEK_JOBS=8` on `azure-arm`).
- [`rattle/snek_schedule/src/schedule.rt:106-114,134-166,281-300`](/rattle/snek_schedule/src/schedule.rt#L106-L114) proves an **immutable** `Schedule.budget` carried through `specs.IsSame`. Changing `Schedule.budget` in Rattle is unnecessary and would churn proven scheduler specs and `snek_runner`'s wire protocol ([`snek/src/runner.rs:910`](/snek/src/runner.rs#L910)).
- Both execution drivers already gate step execution in Rust on the host side before spawning the worker:
  - [`snek/src/runner.rs:667,723-772`](/snek/src/runner.rs#L723-L772) (`Runner::talk`) acquires `HeavySlots` (`heavy.acquire()`) inside each `WANT` thread before replying to `snek_runner`, and releases the guard when `MADE` arrives.
  - [`snek/src/drive.rs:38-55,113,176-195`](/snek/src/drive.rs#L176-L195) (`drive::execute`) acquires `context.heavy` before `try_execute`.
- [`snek/src/heavy.rs:35-107`](/snek/src/heavy.rs#L35-L107) bounds host-wide concurrent heavy steps via kernel-released `flock` slots sized by `slots_for(cpus, gib)` (`STEP_GIB = 9`, `STEP_CORES = 7`), ensuring crash-safe cross-process memory/CPU bounds.
- [`snek/src/cores.rs:15-74`](/snek/src/cores.rs#L15-L74) currently caps interpreter workers via a fixed-size FIFO; [`/quest/m9/diagnose-snek-prove-no-child-hang.md`](/quest/m9/diagnose-snek-prove-no-child-hang.md) replaces that FIFO with crash-safe `flock` slot files behind a descriptor file at `Cores::path()` while preserving `rattle/snek_runner`'s fd 5 contract.

Implementation steps once `Waiting` clears:

1. **Consume [`kixel-ai/quest#2972`](https://github.com/kixel-ai/quest/issues/2972)'s live share / weight contract in [`snek/src/jobs.rs`](/snek/src/jobs.rs):**
   - Implement a `LiveShare` reader in `snek/src/jobs.rs` consuming the exact protocol shipped by `kixel-ai/quest#2972` (e.g., live worker-share file or query, plus any `quest.toml` weight declaration for `[tests.prove]` if `quest` adds weights).
   - Keep precedence fail-closed and explicit: explicit `--jobs` / `SNEK_JOBS` still overrides ambient `quest` share; malformed values fail loudly at startup (and malformed live updates fall back safely or fail loudly per the `quest#2972` contract without unbounded fan-out); when no live share mechanism is configured, fall back cleanly to launch-time `QUEST_WORKERS` (clamped to host CPUs) or `drive::BUDGET`.

2. **Decouple `Schedule.budget` upper bound from dynamic Rust dispatch throttling ([`snek/src/main.rs`](/snek/src/main.rs), [`snek/src/runner.rs`](/snek/src/runner.rs), [`snek/src/drive.rs`](/snek/src/drive.rs)):**
   - Pass the static upper bound (`drive::BUDGET`, or the explicit `SNEK_JOBS * drive::HEAVY` override) into `Session::weighted` ([`snek/src/main.rs:1248`](/snek/src/main.rs#L1248)) and `snek_runner` ([`snek/src/runner.rs:910`](/snek/src/runner.rs#L910)) so proven [`rattle/snek_schedule`](/rattle/snek_schedule/src/schedule.rt) stays untouched and can surface ready `WANT`s up to the upper bound whenever the live share grows.
   - Add a weighted driver-side dispatch gate (`WorkerGate`) shared by [`snek/src/runner.rs:723-772`](/snek/src/runner.rs#L723-L772) (`WANT` → `MADE`) and [`snek/src/drive.rs:176-195`](/snek/src/drive.rs#L176-L195) (`execute`), ordered consistently with [`HeavySlots::acquire`](/snek/src/heavy.rs#L72-L95) (acquire live worker-share permit before `HeavySlots` so blocked low-share steps never pin host-wide heavy slots while idle, and release both on completion or cancellation/drop):
     - Enforce first-come (FIFO) head-of-line admission in `WorkerGate` (preserving [`rattle/snek_schedule/src/schedule.rt:169`](/rattle/snek_schedule/src/schedule.rt#L169)'s guarantee that no light step overtakes a waiting heavy step): re-read `LiveShare` whenever a step finishes or on a bounded wakeup interval while waiting, admitting only the head waiter of weight `w` when `in_flight_weight + w <= live_budget` — or when `in_flight_weight == 0` so a single heavy step (`w = 4`) never deadlocks when `live_budget == 1` and is never starved by ready weight-1 steps when `live_budget < 4`.
     - Start each step's elapsed timer AFTER `WorkerGate` (and `HeavySlots`) admits it — rather than when `WANT` arrives ([`snek/src/runner.rs:726`](/snek/src/runner.rs#L726)) or at the top of `execute` ([`snek/src/drive.rs:181`](/snek/src/drive.rs#L181)) — or report queue wait separately from execution time so printed `passed X.Xs` durations stay accurate under low live shares.
     - When `LiveShare` drops because new sibling gates started, admit no new steps above the lower budget while letting already running steps finish cleanly (no preemption/killing of running proof steps).
     - Keep `HeavySlots` intact as the hard host-wide memory/core ceiling across concurrent `snek` processes.

3. **Dynamic interpreter core scaling ([`snek/src/sandbox.rs`](/snek/src/sandbox.rs), [`snek/src/cores.rs`](/snek/src/cores.rs)):**
   - Ensure `Sandbox::new_with_images` ([`snek/src/main.rs:608-609`](/snek/src/main.rs#L608-L609)) / [`snek/src/cores.rs`](/snek/src/cores.rs) does not permanently pin interpreter workers to 1 core when `QUEST_WORKERS` started at `1` and later rises: size the slot pool to the host upper bound (`available()`) while gating acquisition by the current `LiveShare` (composing cleanly with [`/quest/m9/diagnose-snek-prove-no-child-hang.md`](/quest/m9/diagnose-snek-prove-no-child-hang.md)'s `flock` slot directory without changing `rattle/snek_runner`'s fd 5 protocol).

4. **Update [`quest.toml`](/quest.toml) (if `quest#2972` adds per-task weights):**
   - If `kixel-ai/quest#2972` introduces proportional per-task worker weights in `quest.toml`, configure `[tests.prove]` with an appropriate relative weight rather than a hardcoded `SNEK_JOBS` count.

5. **Verification (proven vs tested):**
   - **Proven:** [`rattle/snek_schedule`](/rattle/snek_schedule) and [`rattle/snek_runner`](/rattle/snek_runner) are unchanged; existing 64-bit MIR proofs are unaffected.
   - **Tested only:**
     - Deterministic unit and replay tests for `LiveShare` and `WorkerGate`: scaling up from `1 -> N` as sibling tasks finish, scaling down from `N -> 1` without deadlock or oversubscription, first-come non-overtaking admission (a waiting weight-4 step is not starved by weight-1 steps at `live_budget == 2`), accurate post-admission step timing, out-of-order completions, concurrent admissions, cancellation/drop cleanup, stale/missing live-share fallback to `QUEST_WORKERS`, and `HeavySlots` non-inversion (a step blocked on `WorkerGate` never holds a `HeavySlots` guard).
     - Constrained-core test (e.g., simulating an 8-core host and `QUEST_WORKERS=1`) verifying zero oversubscription, plus exact-head wall-time and CPU comparison of `just ci` on `azure-arm` (`128` cores) under transient launch contention vs idle (without synthetically loading host CPU per host rules), and full `just ci`.

## Waiting

- kixel-ai/quest: [kixel-ai/quest#2972](https://github.com/kixel-ai/quest/issues/2972) must ship a live worker share or per-task weight contract in `quest`; verify `gh issue view 2972 --repo kixel-ai/quest --json state,stateReason` reports `CLOSED` / `COMPLETED` and the installed `quest` binary exposes the shipped contract.

## Closes

- [just ci: prove keeps one worker for its whole run on a busy host](https://github.com/kixel-ai/snek/issues/773)

## Related

- [Diagnose no-child snek prove --check hang, make Cores crash-safe, and add stall diagnostics](/quest/m9/diagnose-snek-prove-no-child-hang.md) - replaces `snek/src/cores.rs`'s FIFO with `flock` slots and edits `snek/src/runner.rs` / `snek/src/drive.rs`
- [Restore fast stamp-cached stdlib verification on snek check and warm prove no-ops](/quest/m9/fast-stdlib-verify-on-check-and-warm-prove.md) - open PR `#763` edits `snek/src/drive.rs` and `snek/src/runner.rs`
- [Auto-derive and verify quest.toml gate paths mechanically](/quest/m9/generate-quest-toml-paths.md) - open PR `#746` edits `quest.toml`
