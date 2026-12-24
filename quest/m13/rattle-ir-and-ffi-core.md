# [M] Factor out rattle-ir, and write C and C++ with snek ffi

## Goal

`snek ffi CRATE --lang c,cpp --out FOLDER` writes a C header, a C++ header and the glue for a proven crate, from its `interface.txt` and MIR alone. `mir2rs`, `snek ffi`, [`mir2js`](/quest/m14/mir2js-core-spike.md) and [`mir2llvm`](/quest/m17/mir2llvm-spike.md) read both with one library.

Not in scope: other languages, and exporting a Rust crate.

## Plan

**`rattle-ir`, a library crate**

- Move `syntax`, `parse`, `interface`, `types` and `layout` out of [`mir2rs/src`](/mir2rs/src), and the half of `surface` that reads a signature.
- Two ties to the emitter have to go first. Half of [`surface.rs`](/mir2rs/src/surface.rs) is an `impl Emitter`, which stays in `mir2rs`. And `Types` in [`types.rs`](/mir2rs/src/types.rs) keeps a set of `emit::Instance`, which belongs in the emitter.
- The Rust that `mir2rs` writes for every crate stays byte-identical. [Moving `mir2rs` into `snek rs`](/quest/m7/snek-manifest.md) touches the same crate, so whichever lands second merges the other.

**The collector**

- Port rust2's `Api` from `ffi/ir/src/ir.rs`, and fill it from `rattle-ir`'s `Interface` in about 800 lines, in place of `nightly/extract`. It has no `rustc_private` and builds on our stable toolchain.
- It takes what [`mir2rs` gives safe Rust](/README.md#what-safe-rust-can-call), and refuses the rest by name. The two share one check of what crosses, so they can't disagree.
- **Leaf calls.** Python's GIL and Kotlin's `@FastNative` make other threads wait for a call. rust2 allows that by two facts, `no_foreign_callback` and `no_block` (`ffi/c/src/abi/class.rs`). Fill them for a function that is `total` in `interface.txt`, from a walk over its MIR and all that it calls:
  - `no_foreign_callback`: it reaches no callback and no [stand-in](/README.md#stand-ins).
  - `no_block`: it reaches no futex and no loop, as in rust2. `#[total]` says that a loop ends, and not how soon.
  - A function pointer or a `dyn` that the walk can't follow loses both.

**C and C++**

- Port the C ABI (`ffi/c/src/abi.rs`), the glue, the headers, the C++ generator, and the runtime `ffi/std` without its `future.rs`, since Rattle has no futures. Our runtime gets a name of its own, so it can't clash with the published `rust2-std`.
- Port the lock: `api.json` next to a crate records what it exports, and a breaking change fails. Port the outlines in `ffi/*/surface` as snapshots that a review can read.

**One package from several crates**

- `rattle2-moq` in [`ffi`](/ffi) is a facade in Rust over `moq_wire` and `slab`, so it has no `interface.txt`. In its place, a package's manifest lists proven crates and what it exports of each. `snek ffi` then writes one library, with a module for each crate. A type that two crates use comes from the one that exports it, and a name that two share in one module is refused.
- Make `ffi` such a package, and move its C there. Its Python and TypeScript stay on rust2 and the facade until their quests.

**Checks**

- Run each exported function of `moq_wire`, `slab` and `boundary` from C and C++ by replaying the recorded calls of Rattle's interpreter. Keep what [`ffi/test.c`](/ffi/test.c) checks.
- Compare with what rust2 writes today for the same crate: calls, copies and bytes across the boundary.
- Run C and C++ under ASan, with leaked and doubly freed handles among the cases.
- Plant in the collector and the glue a swapped argument, a wrong discriminant, a missing free, and a function that waits on a futex but counts as a leaf. See a test fail for each.

**Decisions**

- Decided 2026-12-23: ✅ one library, `rattle-ir`, under `mir2rs`, `snek ffi`, `mir2js` and `mir2llvm` (rejected: a parser in each).
- Decided 2026-12-23: ✅ read Rattle's `interface.txt` and MIR (rejected: porting `rust2-extract` and its nightly `rustc`).

## Required

- [snek.toml](/quest/m7/snek-manifest.md) - defines per-crate and multi-crate package manifests (`snek.toml`) and turns `mir2rs` into a library behind `snek rs`
- [The exports](/quest/m13/exports-and-total.md) - record the calls to compare with, and which functions end
- [The gate on ARM64 and macOS](/quest/m13/gate-on-arm-and-macos.md) - this and all that builds on it can't be pushed from those hosts before

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
