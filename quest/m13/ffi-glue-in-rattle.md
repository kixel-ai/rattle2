# [L] Write the glue of snek ffi in Rattle

## Goal

`snek ffi` writes the C functions of a crate as Rattle, which is proven with the crate, and `snek-std` is gone. The only Rust of a library is then what `mir2rs` writes, and `mir2rs`'s own runtime.

## Plan

- `snek ffi CRATE` writes a crate of `extern "C" fn`s over the proven crate and the runtime, instead of [`glue.rs`](/snek-ffi/src/glue.rs)'s Rust. `just mir` proves it, and its MIR is uploaded like that of any crate. So a build for ARM64, a Mac or Android still needs no Rattle.
- **Proven of each function:** the `requires` of the crate's function holds when it is called, each argument that the function takes is dropped once, a result is C's to free, and nothing panics. An export whose `requires` doesn't follow from its types then fails its proof, and `snek ffi` no longer refuses it by a rule.
- **Not proven:** that C keeps its side, what a callback in another language does, and all that is written in that language.
- A callback and each function of a host, such as Node's or the JVM's, is an import with a contract that says no more than that it returns. Let a binding that calls Rust directly go through the C ABI where that costs under 10% of a call, and otherwise import what it needs.
- The header, `api.json` and each language's code stay byte for byte, but for what the change needs. The recorded calls in each language are the test.
- Measure a scalar call, a record and lent bytes against the Rust glue, the size of each library, and what a proof of the glue of `moq_wire` costs in CPU time.

What is left after this is to compile for other platforms without `rustc`. LLVM and a backend in Rattle are the candidates, and this quest's measurements of what `mir2rs` still does are what that choice needs.

## Required

- [The borrows that C keeps, and threads](/quest/m13/ffi-runtime-borrows.md) - the last of the runtime that the glue calls
- [The packager](/quest/m13/ffi-release.md) - its packages are built from the MIR, which now holds the glue too

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
