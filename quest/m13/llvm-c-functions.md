# [L] Let C call what Rattle proved, with only LLVM in between

## Goal

`mir2llvm` gives a proven function a C name and C's calling convention, translates a call to a C function, and links the result into a library. Then a library that C calls can be written in Rattle, with no Rust and no C source in between.

## Plan

- **Exports are ordinary functions.** Rattle proves an `extern "C" fn`, but [certifies no program](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/abi/ffi/README.md#what-is-proved) that has one or a pointer to one. So what C calls stays a `pub unsafe fn` with a `requires`, which the crate's `main` calls once, and `just mir` proves the program as it does now. A list in the crate's `snek.toml` gives each its C name, and `mir2llvm` its calling convention. That step is tested, as all of `mir2llvm` is.
- **Imports:** an `unsafe extern "C"` block becomes declarations. Its contracts are axioms, listed as for [`native_ffi`](/rattle/native_ffi/snek.toml). [`mirtext`](/rattle/mirtext) prints only that such a function is missing, so have it print the `link_name` and the signature too, and `rattle-ir` read them. Take [the types](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/abi/ffi/README.md#c) that Rattle allows there, and refuse any other by name.
- **Pointers to functions:** Rattle holds one as an address and never calls it, since no proof covers that call. One imported function in the runtime's C does, and its contract says only that it returns.
- **How a struct is passed differs** between x86-64 Linux, Windows, ARM64 and Apple's ARM64, and LLVM leaves that to its caller. Write a rule for each, for structs up to 16 bytes, and pass larger ones as each of them does. Compare each signature with what `clang` makes of the same C declaration, on every target.
- A slice as a parameter is an address and a length, so two parameters. Now [an export takes only numbers and pointers by value](/README.md#what-it-lacks-for-a-binding).
- **The library:** a shared and a static one on Linux and macOS, which hold [the runtime in C](/README.md#straight-to-llvm) and export only the list. One command builds them from MIR, in place of Cargo. Say its CPU time and the library's size.
- **Rattle's interpreter runs no foreign code,** so replay its recorded calls from a C program, through these signatures and pointers.
- Plant a swapped address and length, a struct passed by the rule of another platform, a wrong symbol and one that should be hidden, and see each caught.

`mir2rs` goes on refusing all of this, as it is for Rust callers.

Decided 2026-12-24: ✅ ordinary functions that `mir2llvm` gives to C (rejected: `extern "C" fn` in Rattle, whose MIR would have a weaker claim than any that we have).

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
