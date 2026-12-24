# [L] Prove the handles and buffers of snek ffi

## Goal

A Rattle crate decides who may use a handle or a buffer that crosses the C ABI, and when its value is dropped, in place of [`snek-std`](/snek-std)'s `lib.rs` and `borrow.rs`. The C ABI, the generated glue and every binding stay as they are.

## Plan

- **`rattle/ffi_runtime`**, native Rattle and `#![never_panics]`, holds the borrow state of a handle, its shared, exclusive and moved-out uses, and the buffers with their owners. `mir2llvm` builds it. Nothing uses it before [the C functions](/quest/m13/ffi-glue-c.md) are in Rattle too, so the Rust glue needs no bridge to it.
- **Prove**, for any number of threads:
  - A value has one exclusive user or any number of shared ones, and none once it moved out.
  - Each value and each buffer is dropped exactly once, and not while a call uses it.
  - Any other use fails with the `Status` that it has today, before code of the crate runs.
  - What C has to keep is in the `requires` alone: a handle that wasn't freed, a buffer as long as it says, and a call from no signal handler.
- Start with one count for each handle, without the table that keeps readers on many threads apart ([BRAVO](/snek-std/src/borrow.rs)). Measure one handle that 1, 8 and 32 threads read. Bring the table back, proven, only if `moq` has a handle that so many threads share.
- A buffer of another library in the process is freed through a function pointer from it. No proof covers such a call, so keep it in one function, and name it in the README.
- **Test** it from a C program, with what [`handles.c`](/snek-ffi/replay/handles.c) and `snek-std`'s `tests/runtime` do, under AddressSanitizer. List for each model in `tests/models` which claim of the proof takes its place, and keep any that none does.
- Count instructions of a call, a borrow and a buffer against today's runtime.

## Required

- [Calls to and from C in mir2llvm](/quest/m13/llvm-c-functions.md) - the crate exports functions to C, and frees buffers through C pointers

## Related

- [Go](https://github.com/kixel-ai/rattle2/pull/210) and [Python](https://github.com/kixel-ai/rattle2/pull/212) - change `snek-std` until they land

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
