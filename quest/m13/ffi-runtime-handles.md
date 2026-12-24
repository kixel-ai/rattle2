# [L] Prove the handles and buffers of snek ffi

## Goal

A Rattle crate decides who may use a handle or a buffer that crosses the C ABI, and when its value is dropped, in place of [`snek-std`](/snek-std)'s `lib.rs` and `borrow.rs`. The C ABI, the generated glue and every binding stay as they are.

## Plan

- **`rattle/ffi_runtime`**, native Rattle and `#![never_panics]`, holds the borrow state of a handle, its shared, exclusive and moved-out uses, and the buffers with their owners. `snek-std` calls the Rust that `mir2rs` writes of it, until [the glue](/quest/m13/ffi-glue-in-rattle.md) is in Rattle too.
- **Prove**, for any number of threads:
  - A value has one exclusive user or any number of shared ones, and none once it moved out.
  - Each value and each buffer is dropped exactly once, and not while a call uses it.
  - Any other use fails with the `Status` that it has today, before code of the crate runs.
  - What C has to keep is in the `requires` alone: a handle that wasn't freed, a buffer as long as it says, and a call from no signal handler.
- Start with one count for each handle, without the table that keeps readers on many threads apart ([BRAVO](/snek-std/src/borrow.rs)). Measure one handle that 1, 8 and 32 threads read. Bring the table back, proven, only if `moq` has a handle that so many threads share.
- A buffer of another library in the process is freed through a function pointer from it. No proof covers such a call, so keep it in one function, and name it in the README.
- **Keep the tests:** the recorded calls of `moq_wire`, `slab` and `boundary` in each language, `tests/runtime`, and the planted bugs. A model in `tests/models` goes once the proof says what it checked, with a list of which claim took its place.
- Count instructions of a call, a borrow and a buffer against today's runtime.

## Required

- [Calls to and from C in mir2rs](/quest/m13/c-functions-in-mir2rs.md) - the crate frees buffers through C pointers
- [C++ and one library of several crates](/quest/m13/rattle-ir-and-ffi-core.md) - changes the runtime that this replaces
- [Python and Kotlin](/quest/m13/ffi-python-and-kotlin.md) - adds to it, and tests it from two more languages
- [Swift and Go](/quest/m13/ffi-swift-and-go.md) - the same
- [Node and React Native](/quest/m13/ffi-node-and-react-native.md) - the same

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
