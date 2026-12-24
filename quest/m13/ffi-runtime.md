# [L] Prove the runtime of snek ffi

## Goal

A Rattle crate decides who may use a handle, a buffer or a borrow that crosses the C ABI, and when its value is dropped, in place of [`snek-std`](/snek-std). The C ABI, the generated glue and every binding stay as they are.

## Plan

- **`rattle/ffi_runtime`**, native Rattle and `#![never_panics]`, holds the borrow state of a handle, its shared, exclusive and moved-out uses, and borrows of one handle. A string, a list and bytes are handles as any other, so there is no buffer. `mir2llvm` builds it. Nothing uses it before [the C functions](/quest/m13/ffi-glue-c.md) are in Rattle too, so the Rust glue needs no bridge to it.
- **Prove**, for any number of threads:
  - A value has one exclusive user or any number of shared ones, and none once it moved out. One that isn't `Sync` only has exclusive ones, but for a call that copies it.
  - Each value is dropped exactly once, and not while a call uses it. A handle whose value moved out stays, as an empty shell that its owner still frees.
  - A borrow whose handle was since dropped, moved or used exclusively fails with its `Status`, and reads nothing of it. The epoch has 52 bits, so say what holds when it wraps, or prove that it can't.
  - Any other use fails with the `Status` that it has today, before code of the crate runs, and leaves the handles that it was to take with their values.
  - What C has to keep is in the `requires` alone: a handle that wasn't freed, a view of its own memory as long as it says, and a call from no signal handler.
- Start with one count for each handle, without the table that keeps readers on many threads apart ([BRAVO](/snek-std/src/borrow.rs)). Measure one handle that 1, 8 and 32 threads read. Bring the table back, proven, only if `moq` has a handle that so many threads share.
- **What crosses has a type, and never is a bare address where there is a rule about it**, [as with CPython](/README.md#cpythons-rules-as-types): a handle that C gives back is a linear value, one that it lends is a reference, and what a use can fail with is a `Result`.
- **Nothing is shared between two libraries.** Each has types of its own, so none frees what another made, and one lends the other a view of its bytes. That needs no function pointer.
- **A caller holds a borrow** with `LIB_hold(node, epoch, is_mut, &status)` and ends that with `LIB_release`, to read what it leads to in place: a shared use, or the only one of a `&mut`. Go's `Read` and Python's `memoryview`s stand on it. Prove that no call ends the borrow in between.
- **Test** it from a C program, with what [`handles.c`](/snek-ffi/replay/handles.c) and `snek-std`'s `tests/runtime` do, under AddressSanitizer. List for each model in `tests/models` which claim of the proof takes its place, and keep any that none does.
- Count instructions of a call, a borrow and a hold against today's runtime.

## Required

- [Types of Rattle's own in each binding](/quest/m13/ffi-own-types.md) - settles what crosses, and so what has to be proven

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
