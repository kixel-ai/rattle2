# [L] Port kio's core to native Rattle

## Goal

kio's channels, waiters, task set, queue and locks are native Rattle, proven memory-safe and free of panics.

Non-goals: the clock, the simulator, the deprecated `log`, and the `async fn` wrappers and macros, which stay in Rust around it.

## Plan

- In the Rust dialect the core (2,600 lines) needed six small edits, and about 70 of 255 functions needed a proof that they can't panic. A quick native attempt still had 74 errors:
  - Generic types and functions need a `T: Drop` bound almost everywhere.
  - Rattle's locks can't be poisoned, so `PoisonError` and most `unwrap`s go.
  - A `Future` impl also needs `finish`.
  - Rattle has no `Waker::data`, which `Polling` uses to identify a task. Use `will_wake`, or change what it compares.
  - Thread-locals need a drop that can't panic. My attempt leaked them, so find a better answer.
- [ts-rattle](https://github.com/pingdotgg/ts-rattle/blob/main/docs/native.md) moved 830,000 lines from the dialect to native Rattle in an evening. It patched the compiler to turn off the dialect's 13 rewrites one at a time and print every error, and edited the code from those. Try that here, in a throwaway copy of the compiler. Its tools are in `tools/native` at commit `c0af881d` (MIT).
- Leave out `#![targets]`, so that the proof also covers wasm32's `usize`.
- Give the locks levels where that proves there's no deadlock. It would replace the debug-only lock-order checker, which Rattle doesn't accept as written.
- Keep moq's current `poll_*(&Waiter)` API. The [`WaitToken` redesign](https://github.com/moq-dev/moq/issues/13169) works in plain Rust, so kio decides on it separately.
- `smallvec` and `parking_lot` become small Rattle versions or std types.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
