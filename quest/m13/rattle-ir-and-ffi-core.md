# [M] One library of several crates, with snek ffi

## Goal

`snek ffi` can write one library that holds several proven crates, in [C and C++](/README.md#other-languages-without-rust2). [`ffi`](/ffi) is then such a library, with no Rust of its own for C.

Not in scope: other languages, and exporting a Rust crate.

## Plan

**The library**

- `rattle2-moq` in [`ffi`](/ffi) is a facade in Rust over `moq_wire`, `slab`, `moq_auth` and `moq_mux_core`, so it has no `interface.txt`. In its place, a library's manifest lists proven crates and what it exports of each. `snek ffi` then writes one library, with a module for each crate. A type that two crates use comes from the one that exports it, and a name that two share in one module is refused.
- Make `ffi` such a library, and move its C there. Its Python and TypeScript stay on rust2 and the facade until their quests.
- Say how large the library is, beside the 399 kB that `rattle2-moq`'s `.wasm` has now and the 99 kB it had before `moq_auth` and `moq_mux_core`.

**Checks**

- Have [the writer of the replays](/snek-ffi/examples/replay) make the recorded calls through that library too, from C and C++. Keep what [`ffi/test.c`](/ffi/test.c) checks.
- Plant a type that two crates each define, and a name that two share, and see both refused.

**Decisions**

- Decided 2026-12-23, by `quest advise`: ✅ this quest lands as three PRs, [as ruled on the first](https://github.com/kixel-ai/rattle2/pull/183#issuecomment-8029267918): the C ABI, then C++, then this library of several crates (rejected: one PR, which would hold three languages behind C++).
- Decided 2026-12-23: ✅ one library, `rattle-ir`, under `mir2rs`, `snek ffi`, [`mir2js`](/quest/m14/README.md) and [`mir2llvm`](/README.md#straight-to-llvm) (rejected: a parser in each).
- Decided 2026-12-23 (container updated 2026-12-25 to `.rpkg.zst` in [rpkg-artifact-format.md](/quest/m9/graduate/rpkg-artifact-format.md)): ✅ read Rattle's own interface and MIR directly (rejected: porting `rust2-extract` and its nightly `rustc`).

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
