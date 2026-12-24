# [M] Write C++, and one library of several crates, with snek ffi

## Goal

`snek ffi CRATE --lang cpp --out FOLDER` writes a C++ header over [the C ABI](/README.md#other-languages-without-rust2) of a proven crate, and one library can hold several crates. [`ffi`](/ffi) is then such a library, with no Rust of its own for C.

Not in scope: other languages, and exporting a Rust crate.

## Plan

**C++**

- Port the C++ generator (`ffi/cpp` in rust2) over [`Abi`](/snek-ffi/src/abi.rs), for what that has: a class for each object, its checked borrows, `std::variant` for an enum with fields, and exceptions for a failed status.
- Commit its outline for `boundary`, as [C has one](/snek-ffi/surface).
- Clang 23 refuses to compare a reference's address with null, which rust2's `mut_api_Fetch(Fetch &)` does.

**One library of several crates**

- `rattle2-moq` in [`ffi`](/ffi) is a facade in Rust over `moq_wire`, `slab`, `moq_auth` and `moq_mux_core`, so it has no `interface.txt`. In its place, a library's manifest lists proven crates and what it exports of each. `snek ffi` then writes one library, with a module for each crate. A type that two crates use comes from the one that exports it, and a name that two share in one module is refused.
- Make `ffi` such a library, and move its C there. Its Python and TypeScript stay on rust2 and the facade until their quests.
- Say how large the library is, beside the 399 kB that `rattle2-moq`'s `.wasm` has now and the 99 kB it had before `moq_auth` and `moq_mux_core`.

**Checks**

- Have [the writer of the C replay](/snek-ffi/examples/replay) write C++ too, so that it makes each recorded call of `moq_wire`, `slab` and `boundary`. Keep what [`ffi/test.c`](/ffi/test.c) checks.
- Compare calls, copies and bytes across the boundary with rust2's C++.
- Run C++ under ASan, with leaked and doubly freed handles among the cases, and see it fail for a swapped argument, a wrong discriminant and a missing free, as [`planted.sh`](/snek-ffi/planted.sh) does for C.

**Decisions**

- Decided 2026-12-23: ✅ one library, `rattle-ir`, under `mir2rs`, `snek ffi`, [`mir2js`](/quest/m14/mir2js-core-spike.md) and [`mir2llvm`](/quest/m17/mir2llvm-spike.md) (rejected: a parser in each).
- Decided 2026-12-23: ✅ read Rattle's `interface.txt` and MIR (rejected: porting `rust2-extract` and its nightly `rustc`).

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
