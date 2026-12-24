# [L] Write the C functions of snek ffi in Rattle

## Goal

`snek ffi CRATE --lang c` writes the crate's C functions as Rattle, which is proven with the crate and built by LLVM. A C, C++ or Go program then links a library with no Rust in it.

## Plan

- `snek ffi` writes a crate of functions with a `requires` over the proven crate and [the runtime](/quest/m13/ffi-runtime.md), instead of [`glue.rs`](/snek-ffi/src/glue.rs)'s Rust, and [the `[c]`](/README.md#a-library-that-c-calls) that gives each its C name. A program over that library calls each function once. `just mir` proves it, and its MIR is uploaded like that of any crate. So a build for ARM64, a Mac or Android still needs no Rattle.
- One such crate for each proven crate, and `just c` links them into one library. `mir2llvm_call`, and all else that the runtime calls in C, is declared in one crate below with the types that it takes, and has its model in one more: a crate that calls a function of C's can't have a type that is in its signature. No glue declares its own. Each program brings its own copy of the runtime, statics included, so the state of a handle has to be in the handle. A crate of 3,000 functions takes over half of Rattle's step limit, and the bindings of four crates already have 721.
- **Proven of each function:** the `requires` of the crate's function holds when it is called, each argument that the function takes is dropped once, a result is C's to free, and nothing panics. `snek ffi` still refuses an export with a `requires` at once, by its rule, and the proof shows that the rule let none through.
- **Not proven:** that C keeps its side, what a callback in another language does, and all that is written in that language.
- A callback is an address, called by `mir2llvm_call`, whose contract says no more than that it returns. That passes the context alone. A callback that takes or gives more gets it through memory that the context leads to, or its own function in the runtime.
- An enum with data is a `union` in the header. Give it the `repr` of a number of 32 bits: `mir2llvm` passes it as C does its `union`, and `clang` agrees on its layout. With 64 bits, [`clang` can lose a float](/README.md#a-library-that-c-calls), so that is refused.
- The header, `api.json` and the C++ and Go code stay byte for byte, but for what the change needs. The replays of C, C++ and Go are the test, and so are their planted mistakes.
- Then delete `glue.rs`, and what only it used of `snek-std`.
- Measure a scalar call, a record and lent bytes against the Rust glue, the size of each library, the CPU time to build one, and what the proof of `moq_wire`'s glue costs.

## Required

- [The runtime of snek ffi in Rattle](/quest/m13/ffi-runtime.md) - is what the glue calls

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
