# [M] Let C calls that lend, and that make a handle, cost what Rust's did

## Goal

A C call that borrows the bytes of a value, and a handle that is made and freed, each cost about what they did through Rust's `snek-std`: 12 ns / 104 instructions and 26 ns / 304, against 33 / 205 and 62 / 385 in [`rattle/ffi_runtime`](/rattle/ffi_runtime) as [#342](https://github.com/kixel-ai/rattle2/issues/342) measured them.

Calls that only read a handle's own value are done: they take [the lane](/rattle/ffi_runtime/src/lane.rt) past the lock, at a third of the time. A read through a borrow that a call lent, and bytes or text as an argument, still lock twice. Also done are getters under one lock, and holds in C's own room.

Non-goals: a table of readers for many threads on one handle, until a crate has such a handle, or changing what a free during a use does.

## Plan

- **Lend from the lane.** A call that lends needs the node's epoch and `Seen`, which only the lock gives now. Have the lane keep the `Shared` that stands, in a place of the handle's block, so that a call in the lane reads the epoch there and lends for the value's own lifetime. Whoever opens the lane needs that place alone first, which takes one more state of the lane's word: from 0 to "opening", fill the place, then 1. `shut` goes back the same way.
- **Make a handle with less.** Each is about 430 instructions with its free, in the pool of nodes, two `KeyedMutex`es and moves of the whole `Object`. The lane added 54. Profile it before a change (`swole inspect`).
- Prove both, run `snek-ffi/test.sh`, `snek-ffi/libraries.sh` and `rattle/ffi_cases/test.c`, and measure with `swole` against the numbers in the README's table.

## Closes

- [ffi_runtime: a use of a handle takes its lock twice, about 20 ns of each call](https://github.com/kixel-ai/rattle2/issues/342)

## Hosts

- linux - proving `rattle/ffi_runtime` and C glue crates, uploading MIR, and running `swole` benchmarks requires x86-64 Linux
- x86_64
