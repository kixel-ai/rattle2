# [M] Translate calls to and from C in mir2llvm

## Goal

`mir2llvm` translates an `extern "C" fn` that Rattle code defines, one that it imports, and a call through a pointer to one. Then a library that C calls can be written in Rattle and built by LLVM, with no Rust and no C source in between.

## Plan

- **Exports:** a function with `#[unsafe(no_mangle)]` or `#[unsafe(export_name = "..")]` keeps its name and C's calling convention. All else in the library is hidden.
- **Imports:** an `unsafe extern "C"` block becomes declarations, with each `link_name`.
- **Pointers:** a `*const` or `*mut`, an `extern "C" fn` type and an `Option` of one, as parameters, results and fields of `#[repr(C)]` structs. Take [the list of types](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/compiler/backend/abi/ffi/README.md#c) that Rattle allows, and refuse any other by name.
- **How a struct is passed differs** between x86-64 Linux, Windows, ARM64 and Apple's ARM64, and LLVM leaves that to its caller. Write a rule for each, for structs up to 16 bytes, and pass larger ones as each of them does. Compare each signature with what `clang` makes of the same C declaration, on every target.
- A slice as a parameter is an address and a length, so two parameters.
- **Rattle's interpreter runs no foreign code,** so record functions that call each other through these signatures and pointers, and call the exports from a C program as well.
- Plant a swapped address and length, a struct passed by the rule of another platform, and a wrong symbol, and see each caught.

**What a proof says here:** Rattle proves the body of an export like any other. That C keeps the `requires` isn't checked, and an import's contract is an axiom. [A verdict refuses](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/compiler/backend/abi/ffi/README.md#what-is-proved) a program with an export, so the proof is that of the crate.

`mir2rs` goes on refusing all of this, as it is for Rust callers.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
