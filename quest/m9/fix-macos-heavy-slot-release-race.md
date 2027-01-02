# [S] Diagnose and fix macOS heavy-slot still-held race immediately after child.wait()

## Goal

Reproduce and instrument `heavy::test::a_program_has_its_slot_until_it_ends` ([`snek/src/heavy.rs:413-446`](/snek/src/heavy.rs#L413-L446)) on ARM64 macOS to identify the exact descriptor/process still holding the `flock` lock immediately after `child.wait()` returns (normal exit vs `SIGKILL`, leaked inherited fd in a descendant/sibling thread vs XNU/APFS `flock` release ordering), and fix the root cause deterministically in `snek` — preserving the live-child and legitimate-descendant slot-ownership guarantee with zero timing-based retries, sleeps, or weakened assertions.

Non-goals: adding retry loops, `sleep`s, or backoff around `try_acquire()`; weakening the assertion that a live child or inheriting descendant holds the slot until exit; or replacing the entire `cores.rs`/`heavy.rs` polling architecture here (that broader rewrite lives in [`eliminate-snek-prover-io-polling-and-hashing-crutches.md`](/quest/m9/eliminate-snek-prover-io-polling-and-hashing-crutches.md) and will consume the root-cause findings from this quest).

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-import` for [`#1008`](https://github.com/kixel-ai/snek/issues/1008)):
- ✅ Plan as a dedicated `[S]` quest requiring ARM64 macOS instrumentation before choosing a fix, kept separate from `[M]` [`eliminate-snek-prover-io-polling-and-hashing-crutches.md`](/quest/m9/eliminate-snek-prover-io-polling-and-hashing-crutches.md) so the Darwin race is diagnosed directly rather than masked by swapping primitives blindly (rejected: immediate fix PR guessing at the cause without macOS reproduction; folding an undiagnosed Darwin race into the 5-subsystem `eliminate-snek-prover-io-polling-and-hashing-crutches.md` quest; closing as an un-reproducing flake).

Verified baseline on `main`:
- [`snek/src/heavy.rs:158-175`](/snek/src/heavy.rs#L158-L175) defines `ENTER = "__slot"` and `enter()`, which acquires a slot via `HeavySlots::from_folder(...).acquire()?` (`flock(LOCK_EX | LOCK_NB)` at [`snek/src/heavy.rs:259-277`](/snek/src/heavy.rs#L259-L277)), clears `FD_CLOEXEC` via `crate::unix::keep_after_exec(&guard.file)?` (`fcntl(fd, F_SETFD, 0)` at [`snek/src/unix.rs:42-46`](/snek/src/unix.rs#L42-L46)), calls `std::mem::forget(guard)`, and `exec()`s the target program.
- [`snek/src/tester/miri.rs:47-51`](/snek/src/tester/miri.rs#L47-L51) uses `heavy::ENTER` (`snek __slot`) in production as nextest's `list-wrapper` and `run-wrapper`.
- [`snek/src/heavy.rs:413-446`](/snek/src/heavy.rs#L413-L446) runs `heavy::test::a_program_has_its_slot_until_it_ends`, spawning the test binary with `SNEK_TEST_ENTERED_SLOTS`, which calls `enter()` to `exec` `sh -c "echo; echo held; read -r line; exit 7"` for both `is_killed = false` and `is_killed = true`. After `child.wait()` returns the expected exit status, [`snek/src/heavy.rs:443`](/snek/src/heavy.rs#L443) (`drop(own.try_acquire().unwrap().unwrap())`) panicked on `None` in 1/128 parallel runs on ARM64 macOS on unmodified `main`.
- Note a concrete hypothesis to test first during instrumentation: inside the child test binary running under Rust `libtest`, `enter()` is invoked inside a multi-threaded test runner (before `exec()`) and spawns `sh`; check whether `libtest`/parent threads inherit a non-`FD_CLOEXEC` fd across concurrent `fork`/`posix_spawn`, whether `sh` leaves a brief subshell/descendant open, or whether XNU/APFS defers `flock` vnode lock release slightly relative to `waitpid` wakeup on `SIGKILL` or normal `_exit`.

Implementation steps:

1. **Reproduce and instrument on ARM64 macOS:**
   - Build the test binary under `nix develop --command quest gate` and stress-run with the exact reproducer from [`#1008`](https://github.com/kixel-ai/snek/issues/1008):
     ```bash
     cargo test -p snek --bin snek --no-run --message-format=json > .tmp/base-build.json
     exe=$(jq -r 'select(.reason == "compiler-artifact" and .target.name == "snek" and .profile.test and .executable != null) | .executable' .tmp/base-build.json | tail -1)
     export exe
     seq 1 128 | xargs -n1 -P "$(sysctl -n hw.ncpu)" bash -c '"$exe" --exact heavy::test::a_program_has_its_slot_until_it_ends --nocapture'
     ```
   - On failure at [`snek/src/heavy.rs:443`](/snek/src/heavy.rs#L443), capture:
     - Which iteration failed (`is_killed = false` vs `true`) and exact `ExitStatus` / signal.
     - Exact lock holder via `lsof` / `F_GETLK` / `proc_pidinfo` on the slot file (PID, parent PID, command, fd flags) before the tempdir drops.
     - Whether the fd is held by a live descendant, a leaked non-`CLOEXEC` fd in another process/thread, or no live process at all (kernel/APFS `flock` teardown ordering).
2. **Fix the root cause deterministically (zero retries/sleeps):**
   - Apply the exact fix dictated by instrumentation:
     - If an fd leak across `keep_after_exec` / `exec` / parent-spawned processes (e.g., clearing `FD_CLOEXEC` before `exec` while other threads fork, or `sh` descendant inheritance) is responsible: fix descriptor lifetime / `CLOEXEC` handling in [`snek/src/heavy.rs`](/snek/src/heavy.rs) / [`snek/src/unix.rs`](/snek/src/unix.rs) (e.g., single-threaded `pre_exec` `F_SETFD` or dedicated `snek __slot` invocation without `libtest` sibling threads) so no unrelated process can inherit the lock fd.
     - If XNU/APFS `flock` release can lag behind `waitpid` return even with zero open fds: switch the slot-ownership mechanism on Unix (or Darwin) to a kernel primitive whose release is strictly synchronous with process/descendant fd teardown (and verify whether `eliminate-snek-prover-io-polling-and-hashing-crutches.md` should share the exact same primitive).
   - Keep `heavy::test::a_program_has_its_slot_until_it_ends` asserting immediate slot release after `child.wait()` (and explicitly keep live-child + inheriting-descendant slot retention tested, e.g., a child that spawns a background descendant holding the inherited fd must keep the slot locked until the descendant exits).
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged.
   - **Tested only:**
     - Run ≥512 parallel invocations of `heavy::test::a_program_has_its_slot_until_it_ends` (and any new descendant-inheritance regression test) on ARM64 macOS with 0 failures, plus Linux verification.
     - Verify `snek/src/tester/miri.rs`'s `snek __slot` path still bounds concurrency cleanly.
     - Run `just fix` and `nix develop --command just ci` on both macOS and Linux.

## Closes

- [macOS sometimes finds the heavy slot still held immediately after child.wait()](https://github.com/kixel-ai/snek/issues/1008)

## Related

- [Eliminate snek prover zero-fill churn, flock polling, and per-object curl spawns](/quest/m9/eliminate-snek-prover-io-polling-and-hashing-crutches.md) - rewrites `snek/src/heavy.rs` polling loop; root-cause findings here inform the crash-safe Darwin/Linux primitive chosen there

## Hosts

- macos - reproduces, instruments, and stress-verifies the ARM64 macOS `flock` release race
- linux - verifies zero regression on Linux `snek __slot` and `heavy.rs` tests
