# [M] Translate calls to and from C in mir2rs

## Goal

`mir2rs` translates an `extern "C" fn` that Rattle code defines, one that it imports, and a call through a pointer to one. Then a library that C calls can be written in Rattle.

## Plan

- **Exports:** a function with `#[unsafe(no_mangle)]` or `#[unsafe(export_name = "..")]` keeps its name and gets Rust's `extern "C"`, whether or not `snek.toml` lists it.
- **Imports:** an `unsafe extern "C"` block becomes the same block in Rust, with each `link_name`. Today `mir2rs` refuses these with "no translation for a call of foreign code".
- **Pointers:** a `*const` or `*mut`, an `extern "C" fn` type, and an `Option` of one, as parameters, results and fields of `#[repr(C)]` structs. Take [the list of types](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/compiler/backend/abi/ffi/README.md#c) that Rattle allows, and refuse any other by name.
- A slice as a parameter is an address and a length, for which Rust has no single parameter. Write two.
- **Rattle's interpreter runs no foreign code,** so record cases of functions that call each other through these signatures and pointers, and call the exports from a C program as well.
- Plant a swapped pair of address and length, a wrong `repr` and a wrong symbol, and see each caught.

**What a proof says here:** Rattle proves the body of an export like any other. That C keeps the `requires` isn't checked, and an import's contract is an axiom. [A verdict refuses](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/compiler/backend/abi/ffi/README.md#what-is-proved) a program with an export, so the proof is that of the crate.

## Related

- [The handles and buffers of snek ffi in Rattle](/quest/m13/ffi-runtime-handles.md) - the first library that needs it

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
