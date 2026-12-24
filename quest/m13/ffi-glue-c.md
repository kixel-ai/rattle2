# [L] Write the C functions of snek ffi in Rattle

## Goal

`snek ffi CRATE --lang c` writes the crate's C functions as Rattle, which is proven with the crate and built by LLVM. A C, C++ or Go program then links a library with no Rust in it.

## Plan

- `snek ffi` writes a crate of `extern "C" fn`s over the proven crate and [the runtime](/quest/m13/ffi-runtime-handles.md), instead of [`glue.rs`](/snek-ffi/src/glue.rs)'s Rust. `just mir` proves it, and its MIR is uploaded like that of any crate. So a build for ARM64, a Mac or Android still needs no Rattle.
- **Proven of each function:** the `requires` of the crate's function holds when it is called, each argument that the function takes is dropped once, a result is C's to free, and nothing panics. An export whose `requires` doesn't follow from its types then fails its proof, and `snek ffi` no longer refuses it by a rule.
- **Not proven:** that C keeps its side, what a callback in another language does, and all that is written in that language.
- A callback is a pointer with a contract that says no more than that it returns.
- The header, `api.json` and the C++ and Go code stay byte for byte, but for what the change needs. The replays of C, C++ and Go are the test, and so are their planted mistakes.
- Then delete `glue.rs`, and what only it used of `snek-std`.
- Measure a scalar call, a record and lent bytes against the Rust glue, the size of each library, the CPU time to build one, and what the proof of `moq_wire`'s glue costs.

## Required

- [The borrows that C keeps, and threads](/quest/m13/ffi-runtime-borrows.md) - the last of the runtime that the glue calls

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
