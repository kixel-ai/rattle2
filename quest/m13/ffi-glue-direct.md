# [M] Write Python's extension in Rattle

## Goal

`snek ffi CRATE --lang python` writes a CPython extension in Rattle that calls the crate without a C ABI of our own in between, and LLVM builds it. `snek-std`, `snek-python` and `direct.rs` are gone, and with them the last Rust of a binding. It is the pattern for every language whose runtime loads native modules: Kotlin, Node and React Native.

## Plan

- The tables that name the module's functions to CPython hold pointers to them, and Rattle can't make a pointer to a function with a `requires`. So `snek ffi` writes them as data for `mir2llvm`. The two builds, `cp311-abi3` and `abi3t`, differ in these tables. Say if anything else differs, as native Rattle has no `#[cfg]`.
- The extension exports `PyInit_NAME` and imports CPython's stable C API. Each import's contract says only what its documentation does: what it returns, whose reference that is, and whether it needs the GIL. Declare them once for all extensions, [with a model for each](/README.md#a-library-that-c-calls), so `imports.axioms` lists them. Keep them few.
- CPython has those functions only once it loads the extension, and `just c` refuses a name that nothing has. Let `[c]` say which names come from the program, and refuse all others as now.
- **Proven beyond [the C functions](/quest/m13/ffi-glue-c.md):** each reference that we own is given back once, by a linear type for it, and no call that may wait holds the GIL.
- The Python that a caller sees, its stubs and its tests stay as [the extension in Rust](https://github.com/kixel-ai/rattle2/pull/212) has them. Its replay on each CPython, its thread tests and its planted mistakes are the test.
- `snek ffi` shares what doesn't depend on the language, such as how an argument is borrowed or moved, with the C functions.
- Measure the same ten calls, against that extension.

## Required

- [The C functions of snek ffi in Rattle](/quest/m13/ffi-glue-c.md) - has the generator that this extends

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
