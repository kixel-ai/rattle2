# [L] Write the C functions of snek ffi in Rattle

## Goal

`snek ffi CRATE --lang c` writes the crate's C functions as Rattle, which is proven with the crate and built by LLVM. A C, C++ or Go program then links a library with no Rust in it.

## Plan

- `snek ffi` writes a crate of functions with a `requires` over the proven crate and [the runtime](/quest/m13/ffi-runtime.md), instead of [`glue.rs`](/snek-ffi/src/glue.rs)'s Rust, and [the list](/quest/m13/llvm-c-functions.md) that gives each its C name. `just mir` proves it, and its MIR is uploaded like that of any crate. So a build for ARM64, a Mac or Android still needs no Rattle.
- One such crate for each proven crate, and their objects are linked into one library. A crate of 3,000 functions takes over half of Rattle's step limit, and the bindings of four crates already have 721.
- **Proven of each function:** the `requires` of the crate's function holds when it is called, each argument that the function takes is dropped once, a result is C's to free, and nothing panics. `snek ffi` still refuses an export with a `requires` at once, by its rule, and the proof shows that the rule let none through.
- **Not proven:** that C keeps its side, what a callback in another language does, and all that is written in that language.
- A callback is an address, called by the imported function for that, whose contract says no more than that it returns.
- An enum with data is a `union` in the header. MIR may have none, so pass it as a struct of the same layout, and check that layout against `clang`'s.
- The header, `api.json` and the C++ and Go code stay byte for byte, but for what the change needs. The replays of C, C++ and Go are the test, and so are their planted mistakes.
- Then delete `glue.rs`, and what only it used of `snek-std`.
- Measure a scalar call, a record and lent bytes against the Rust glue, the size of each library, the CPU time to build one, and what the proof of `moq_wire`'s glue costs.

## Required

- [The runtime of snek ffi in Rattle](/quest/m13/ffi-runtime.md) - is what the glue calls

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
