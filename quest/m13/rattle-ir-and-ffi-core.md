# [M] Factor out rattle-ir, and write C and C++ with snek ffi

## Goal

`snek ffi CRATE --lang c,cpp --out FOLDER` writes a C header, a C++ header and the glue for a proven crate, from its `interface.txt` and MIR alone. `mir2rs`, `snek ffi`, [`mir2js`](/quest/m14/mir2js-core-spike.md) and [`mir2llvm`](/quest/m15/mir2llvm-spike.md) read both with one library.

Not in scope: other languages, and exporting a Rust crate.

## Plan

**`rattle-ir`, a library crate**

- Move `syntax`, `parse`, `interface`, `types` and `layout` out of [`mir2rs/src`](/mir2rs/src), and the half of `surface` that reads a signature.
- Two ties to the emitter have to go first. Half of [`surface.rs`](/mir2rs/src/surface.rs) is an `impl Emitter`, which stays in `mir2rs`. And `Types` in [`types.rs`](/mir2rs/src/types.rs) keeps a set of `emit::Instance`, which belongs in the emitter.
- The Rust that `mir2rs` writes for every crate stays byte-identical. [Moving `mir2rs` into `snek rs`](/quest/m7/snek-manifest.md) touches the same crate, so whichever lands second merges the other.

**The collector**

- Port rust2's `Api` from `ffi/ir/src/ir.rs`, and fill it from `rattle-ir`'s `Interface` in about 800 lines, in place of `nightly/extract`. It has no `rustc_private` and builds on our stable toolchain.
- It takes what [`mir2rs` gives safe Rust](/README.md#what-safe-rust-can-call), and refuses the rest by name. The two share one check of what crosses, so they can't disagree.
- rust2 decides whether a call may keep Python's GIL and the like from two facts, `no_foreign_callback` and `no_block` (`ffi/c/src/abi/class.rs`). Fill them from a walk over the function's MIR and all that it calls:
  - It calls nothing of the host if it reaches no callback and no [stand-in](/README.md#stand-ins).
  - It waits on nothing if it reaches no futex, and is `total` in `interface.txt`. A function pointer or a `dyn` that the walk can't follow counts as both.
  - rust2 also wants no loop, since it can't prove that one ends. Here `#[total]` does. A third fact, `has_loop`, says so for bindings where a long call holds up more than its caller.

**C and C++**

- Port the C ABI (`ffi/c/src/abi.rs`), the glue, the headers, the C++ generator, and the runtime `ffi/std` without its `future.rs`, since Rattle has no futures. Our runtime gets a name of its own, so it can't clash with the published `rust2-std`.
- Port the lock: `api.json` next to a crate records what it exports, and a breaking change fails. Port the outlines in `ffi/*/surface` as snapshots that a review can read.
- `rattle2-moq` in [`ffi`](/ffi) moves its C to `snek ffi`. Python and TypeScript stay on rust2 until their quests.

**Checks**

- Run each exported function of `moq_wire`, `slab` and `boundary` from C and C++ on the recorded inputs, and compare with the answers of Rattle's interpreter. Keep what [`ffi/test.c`](/ffi/test.c) checks.
- Compare with what rust2 writes today for the same crate: calls, copies and bytes across the boundary.
- Run C and C++ under ASan, with leaked and doubly freed handles among the cases.
- Plant in the collector and the glue a swapped argument, a wrong discriminant, a missing free, and a function that waits on a futex but counts as one that doesn't. See a test fail for each.

**Decisions**

- Decided 2026-12-23: ✅ one library, `rattle-ir`, under `mir2rs`, `snek ffi`, `mir2js` and `mir2llvm` (rejected: a parser in each).
- Decided 2026-12-23: ✅ read Rattle's `interface.txt` and MIR (rejected: porting `rust2-extract` and its nightly `rustc`).

## Required

- [Print `#[total]`](/quest/m13/mirtext-total.md) - `interface.txt` doesn't say yet which functions end
- [The gate on ARM64 and macOS](/quest/m13/gate-on-arm-and-macos.md) - this and all that builds on it can't be pushed from those hosts before

## Related

- [snek.toml](/quest/m7/snek-manifest.md) - turns `mir2rs` into a library behind `snek rs`

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
