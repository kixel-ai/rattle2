# [S] Replace mir2rs rt::futex 64-bucket condvar table with native OS futex

## Goal

Replace the global 64-bucket `std::sync::Mutex + Condvar` table in `mir2rs/src/rt.rs` (which causes global contention and wakes every waiter in a bucket) with native OS futex primitives on Linux (`SYS_futex`), macOS (`__ulock_wait`/`__ulock_wake` or `parking_lot`/`atomic-wait`), Windows (`WaitOnAddress`), and `wasm32` (`memory.atomic.wait32` when atomics are enabled, safe single-threaded trap/fallback otherwise).

## Plan

- Implement targeted `rt::futex_wait` / `rt::futex_wake_one` / `rt::futex_wake_all` in `mir2rs/src/rt.rs` matching Rattle's exact atomic-wait semantics (spurious-wake tolerance, exact wake count, 32-bit word address) with no global bucket table where a native path is used.
- Keep Miri compatibility (using a clean `cfg(miri)` fallback where raw OS syscalls are unsupported) so Miri strict-provenance and concurrency tests keep passing.
- Verify `rattle/wait` (`generated/wait`, `rattle-wait`, `klaw` concurrency stress tests, and `swole sim` wake benchmarks) plus `just ci` on x86-64, `armv7`, and `wasm32-wasip1`, and measure contention/instruction improvement under multi-waiter wakes.
- Decided 2026-12-22 (afk, /quest-afk): a native path lands only for a target whose tests ran there. `just ci` runs Linux, and `wasm32` only without atomics, so `memory.atomic.wait32` needs a run with atomics enabled. Run the `wait` tests by hand on a macOS and a Windows machine for theirs, and otherwise keep the `std` table on that target. moq doesn't use `rattle/wait`, so an untested path would add risk and help nobody.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
