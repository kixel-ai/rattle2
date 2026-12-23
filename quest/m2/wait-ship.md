# [S] Decide whether MoQ adopts the Wait crate

## Goal

`moq` has the design of [`rattle-wait`](/wait/src/lib.rs), its generated engine, or neither, as the maintainer chooses, and [moq-dev/moq#13169](https://github.com/moq-dev/moq/issues/13169) says which.

## Plan

- The crate, its checks and its cost are in the [README](/README.md). [An example](/wait/examples/track.rs) shows it for tracks and groups.
- Comment the choice on moq-dev/moq#13169. The work in `moq` is planned there.

## Waiting

- Maintainer: Should `moq` adopt the Rattle-proven `Wait` for `moq-net`'s notifications and queue wakeups (moq-dev/moq#13169)? Waking 1 to 128 readers, the bare engine takes 0.78 to 1.0 times `kio`'s time on x86-64 and 0.87 to 1.02 times on ARM64. With a value and a `Waker` per reader, as `moq-net` needs, it takes 1.6 to 1.7 times on x86-64 and 1.5 to 1.7 times on ARM64, and 3.4 to 3.5 times to poll again while still waiting. The bare queue takes 1.06 times on x86-64 and 1.39 times on ARM64. If only 1 of 128 waiters waits for a change, the bare engine takes 1/42 on x86-64 and 1/46 on ARM64, as `kio` wakes all. Our `Channel` wakes all too, so that shows what the design can gain. Rattle's memory order costs 0.5% to 4.2% of the engine on ARM64. The proof covers its MIR, and the Rust is only tested
  - Take the design, not the engine (Recommended) - `kio` returns a `Wait` with a key and wakes only whose key is met, which is where the gain is. It keeps its own locks and wakers, and its tests can compare it with this engine. The Rust in `moq` stays unproven
  - Adopt the generated engine - the proof reaches `moq`, but notifications get slower until tasks are numbers instead of wakers, a callback that panics aborts, and a contended lock sleeps by our own futex
  - Neither - `kio` stays as it is, and this crate stays an experiment
