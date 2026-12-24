# [M] Write Python's extension in Rattle

## Goal

`snek ffi CRATE --lang python` writes a CPython extension in Rattle that calls the crate without a C ABI of our own in between, and LLVM builds it. `snek-std`, `snek-python` and `direct.rs` are gone, and with them the last Rust of a binding. It is the pattern for every language whose runtime loads native modules: Kotlin, Node and React Native.

## Plan

- The extension exports `PyInit_NAME` and imports CPython's stable C API. Each import's contract says only what its documentation does: what it returns, whose reference that is, and whether it needs the GIL. These are axioms, so keep them few and in one file.
- **Proven beyond [the C functions](/quest/m13/ffi-glue-c.md):** each reference that we own is given back once, by a linear type for it, and no call that may wait holds the GIL.
- The Python that a caller sees, its stubs and its tests stay as [the extension in Rust](https://github.com/kixel-ai/rattle2/pull/212) has them. Its replay on each CPython, its thread tests and its planted mistakes are the test.
- `snek ffi` shares what doesn't depend on the language, such as how an argument is borrowed or moved, with the C functions.
- Measure the same ten calls, against that extension.

## Required

- [The C functions of snek ffi in Rattle](/quest/m13/ffi-glue-c.md) - has the generator that this extends

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
