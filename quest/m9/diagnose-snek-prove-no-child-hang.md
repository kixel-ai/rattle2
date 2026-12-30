# [M] Diagnose no-child snek prove --check hang, make Cores crash-safe, and add stall diagnostics

## Goal

Identify and fix the root cause of the no-child `snek prove --check` hang reported in [`#780`](https://github.com/kixel-ai/snek/issues/780) by auditing `interpret.rs`, `cores.rs`, `sandbox/process.rs`, `sandbox/worker.rs`, and `runner.rs` / `snek_runner`, replacing the non-crash-safe FIFO core token pool in [`snek/src/cores.rs`](/snek/src/cores.rs) with kernel-released `flock` slots, and adding non-hiding stalled-step progress and wait-state diagnostics so any recurrence immediately reports the stuck step, PIDs, and wait state — without adding speculative timeouts or retries.

Non-goals: adding hard per-step timeouts or automatic retries (which flake on legitimately slow 224s+ steps and mask real deadlocks), loosening fail-closed proof verdicts or cache atomicity, or modifying [`rattle/snek_runner`](/rattle/snek_runner) unless proven necessary by the root-cause audit.

## Plan

Decided 2026-12-30 (`/quest-import` triage for [`#780`](https://github.com/kixel-ai/snek/issues/780)):
- ✅ Audit the interpret/cores/process/runner lifecycle, replace the non-crash-safe FIFO core token pool in `snek/src/cores.rs` with kernel-released `flock` slots, and add non-hiding stall diagnostics without arbitrary step timeouts or retries (rejected: hard per-step timeouts, which flake on legitimately slow 224s+ steps and mask deadlocks; parking `Waiting` immediately with zero diagnostics, which repeats 46-minute silent hangs).

Verified baseline on `main`:
- [`snek/src/sandbox/interpret.rs:3-67`](/snek/src/sandbox/interpret.rs#L3-L67) creates and holds open empty `tmp/kuic_endpoint.cache_cases.txt` until every chunk thread spawned inside `thread::scope` joins; [`rattle/kuic_endpoint/mir/cases.txt`](/rattle/kuic_endpoint/mir/cases.txt) has 33 `cache_cases` lines (out of 146 total), staged as `proofs/cases.txt` by [`snek/src/plan.rs:1782`](/snek/src/plan.rs#L1782), which `split_cases` (`width = 33.div_ceil(32) = 2`) splits into 17 chunk threads.
- [`snek/src/sandbox/process.rs:41-65`](/snek/src/sandbox/process.rs#L41-L65) spawns 1 `signal_hook` thread waiting in `unix_stream_read_generic`; [`snek/src/sandbox/process.rs:18,193-353`](/snek/src/sandbox/process.rs#L193-L353) manages the global `ACTIVE` mutex, `wait_unix` (`waitid` + `mpsc` channel), and stdout/stderr pipe draining.
- [`snek/src/cores.rs:15-74`](/snek/src/cores.rs#L15-L74) implements `Cores` as a named FIFO (`/tmp/.../cores`) holding `count` `.` token bytes. Because it is a named FIFO on disk, `/proc/PID/fd` shows a regular path (no `pipe:[...]`) while a blocked `read()` reports `wchan == anon_pipe_read`. If a worker crashes or is `SIGKILL`ed while holding a token, `Return::drop` never runs and the token leaks permanently, deadlocking `cores == 1`.
- However, the observed `#780` profile (18 `futex` + 1 `unix_stream_read_generic` + 1 `anon_pipe_read` threads, zero children) does not match pure FIFO starvation inside `snek __step` (where all waiting chunk threads would show `anon_pipe_read`). The audit must cover both `snek __step` and the `snek` parent: [`snek/src/store.rs:38-40`](/snek/src/store.rs#L38-L40) (`lookers()` spawns up to 16 threads), [`snek/src/runner.rs:644-829`](/snek/src/runner.rs#L644-L829) (`Runner::talk`), [`snek/src/sandbox/worker.rs:71-90`](/snek/src/sandbox/worker.rs#L71-L90) (fd 5 dup/close), and [`rattle/snek_runner/src/drive.rt:83-191,324-331`](/rattle/snek_runner/src/drive.rt#L83-L191).

Implementation steps:

1. **Audit the full worker and parent lifecycle and attempt bounded reproduction:**
   - Audit every blocking synchronization edge across [`snek/src/sandbox/interpret.rs:3-67`](/snek/src/sandbox/interpret.rs#L3-L67), [`snek/src/cores.rs:15-74`](/snek/src/cores.rs#L15-L74), [`snek/src/sandbox/process.rs:18,41-65,193-353`](/snek/src/sandbox/process.rs#L193-L353), [`snek/src/sandbox/worker.rs:71-90`](/snek/src/sandbox/worker.rs#L71-L90), [`snek/src/runner.rs:644-829`](/snek/src/runner.rs#L644-L829), and [`rattle/snek_runner/src/drive.rt:83-191`](/rattle/snek_runner/src/drive.rt#L83-L191) for lost wakeups, `ACTIVE` mutex contention, child-exit-before-parent races, descriptor leaks, or protocol deadlocks.
   - Run bounded stress tests pinned with `taskset -c 0` and/or synthetic delays (never load host CPU) exercising concurrent `snek prove --check`, `interpret::answers`, child crashes, and cancellation.

2. **Replace the non-crash-safe FIFO token pool in [`snek/src/cores.rs`](/snek/src/cores.rs) with kernel-released `flock` slots:**
   - Use `flock`-backed slot files `0..count` inside `Cores`'s temporary directory so the kernel releases any held slot immediately if a worker dies or is `SIGKILL`ed. Unlike `HeavySlots::acquire` ([`snek/src/heavy.rs:72-95`](/snek/src/heavy.rs#L72-L95)), which polls every 200 ms across processes, avoid 200 ms cross-process latency (which would stall short interpreter chunks across concurrent `snek __step` workers): use a blocking wait (or much shorter wakeup/backoff after a non-blocking scan) and measure `answers` throughput before and after.
   - Preserve wire compatibility with [`rattle/snek_runner/src/drive.rt:324-331`](/rattle/snek_runner/src/drive.rt#L324-L331) (which opens `self.sandbox.cores().path()` with `O_RDWR` and passes fd 5 to `snek __step`) so [`rattle/snek_runner`](/rattle/snek_runner) stays untouched unless step 1 proves a runner-side bug: store a small regular descriptor file at `Cores::path()` naming the slot directory and count, and have `cores::using` read it via offset-independent `FileExt::read_at` at offset `0` on Unix so concurrent workers sharing fd 5 never race on the open file description offset.
   - Add deterministic unit and integration tests covering `SIGKILL` of a worker while holding the sole slot (`count == 1`), concurrent multi-thread/multi-process contention, empty/short `cases.txt`, cancellation, and repeated/resumed runs, verifying no incomplete run writes a passing verdict or cache artifact.

3. **Add non-hiding stalled-step progress and wait-state diagnostics ([`snek/src/runner.rs`](/snek/src/runner.rs), [`snek/src/drive.rs`](/snek/src/drive.rs)):**
   - In `Runner::talk` ([`snek/src/runner.rs:644-829`](/snek/src/runner.rs#L644-L829)) and `drive::run` ([`snek/src/drive.rs:86`](/snek/src/drive.rs#L86)), periodically report on `stderr` when no step finishes for a quiet interval, listing in-flight step names/IDs, elapsed times, runner/worker PIDs, and (on Linux) `/proc/<pid>/task/*/wchan` summaries.
   - Do not abort or kill legitimately slow steps (such as 224s+ proof or replay steps); only make silent stalls immediately visible and actionable.

4. **Resolve or park cleanly based on audit findings:**
   - If step 1 reproduces and isolates the exact 18-`futex`/1-`anon_pipe_read` hang, fix that root cause directly with a deterministic regression test and close [`#780`](https://github.com/kixel-ai/snek/issues/780).
   - If the exact no-child hang does not reproduce in bounded runs, land the crash-safe `Cores` `flock` replacement and stalled-step diagnostics **without closing [`#780`](https://github.com/kixel-ai/snek/issues/780)**: omit `Closes #780` from that PR and rewrite this quest to a slim `Waiting` quest that retains `## Closes` on `#780` until the next captured stall trace resolves it.

5. **Verification (proven vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs and [`rattle/snek_runner`](/rattle/snek_runner) are unchanged unless step 1 proves a runner-side bug (in which case re-prove `snek_runner` and update `mir/` with `just mir --upload snek_runner`).
   - **Tested only:** Unit and integration regressions for `snek/src/cores.rs`, `snek/src/sandbox/interpret.rs`, `snek/src/sandbox/process.rs`, and stall reporting in `snek/src/runner.rs`; `taskset -c 0` stress runs; and `just ci`.

## Closes

- [snek prove --check can hang with no child left to wait for](https://github.com/kixel-ai/snek/issues/780)

## Related

- [Fast stdlib verify on check and warm prove](/quest/m9/fast-stdlib-verify-on-check-and-warm-prove.md) - open PR `#763` edits `snek/src/drive.rs` and `snek/src/runner.rs`

## Hosts

- linux - reproduces on x86-64 Linux `snek prove --check` and uses Linux `/proc` wait-channel diagnostics; keep `flock` slot handling portable across Unix targets
