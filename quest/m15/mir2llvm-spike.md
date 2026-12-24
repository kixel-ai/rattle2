# [M] Spike mir2llvm on six programs

## Goal

`mir2llvm` writes LLVM IR for `spike`, `boundary`, `varint`, `h264_transform`, `wire_simd` and `moq_wire`, which give what Rattle's interpreter gives on x86-64 and ARM64. We then know whether skipping `rustc` builds 10 times faster, and whether facts from Rattle beat the code of `mir2rs`.

It ships nothing.

## Plan

**The translator**

- A library crate on [`rattle-ir`](/quest/m13/rattle-ir-and-ffi-core.md) that writes `.ll` text, with no binding to LLVM's libraries. The flake pins one LLVM, whose `opt` and `llc` make the objects.
- Take layouts from `rattle-ir`, for 64-bit targets only. Refuse any construct without a rule by name, as `mir2rs` does, and also `boundary`'s stand-ins, which are Rust.
- The runtime is a small C file: allocation, abort and the futex. Exports are plain C functions.
- Vectors become LLVM's vector types. That should need far less than the 1,297 lines of [`simd.rs`](/mir2rs/src/simd.rs).

**Facts for LLVM**

- Start with none, and get every answer right first. Then add one kind at a time, each behind a switch and each with its reason written beside the rule:

| Attribute | Where it comes from |
|---|---|
| `nuw` for unsigned, `nsw` for signed | `strict` addition, subtraction and multiplication |
| `!range`, `llvm.assume` | Values that a type can't have, such as an enum's tag, and divisors that Rattle proved aren't 0 |
| `noalias` | A parameter that was a `&mut` in the source |

- **`strict` promises less elsewhere.** A `div.strict` only has a divisor that isn't 0 and doesn't overflow, so never write `exact`: `varint` divides by 256 to drop a byte. A `strict` shift only stays below the width, so it gets no `nuw` or `nsw`.
- **`noalias` isn't in the MIR.** It has only raw pointers. `interface.txt` names the `&mut` of public functions, so start with those. The reason has to cover LLVM's rule, which holds for the whole call, also where Rattle's borrow ends earlier. If it doesn't, leave `noalias` out and say why.
- If it does hold, and wins there, say what `mirtext` would have to print for private functions.

**Checks**

- Compare every export with the interpreter's recorded answers, at `-O0` and `-O3`, with every attribute off and on. Run ASan and UBSan, and LLVM's own verifier.
- Plant bugs: `<=` for `<`, a wrong offset, a swapped lane, `nsw` on an operation that wraps, `exact` on a division with a remainder, a `!range` that is one too small, and `noalias` on two pointers that are the same. A test sees every one, or the README says that none can.
- Build objects for Linux and macOS on ARM64 and x86-64, iOS, Android and Windows. Run them on Linux and macOS, and say that the others are only compiled.

**Measure**, in a table for each compiler and never one for all:

- `mir2llvm`, `mir2rs` through `rustc`, and Rattle's own `-O3` binary, which exists only on x86-64
- time to compile, from nothing and after one edit, with `rustc`'s share of `mir2rs`'s time
- size, instructions and wall time, on x86-64 and on ARM64
- each attribute alone on `moq_wire`, `h264_transform` and `wire_simd`. Add `moq_track` if it translates, as `noalias` gave the most there
- Report whether to go on, and what it would take to ship.

**Decisions**

- Decided 2026-12-23: ✅ spike a backend of our own to LLVM IR (rejected: only `mir2rs`).
- Decided 2026-12-23: ✅ `mir2llvm` targets FFI for languages other than Rust (the compiled `.a`, `.so`, `.dylib` and `.dll` files of `snek ffi`), and our own builds and benchmarks. The spike itself still ships nothing.
- Decided 2026-12-23: ✅ `snek rs` (`mir2rs`) owns publishing to crates.io (rejected: `.ll` or `.bc` through `build.rs`). crates.io ships source, and `rustc` brings its own LLVM everywhere. IR would need `clang` or `llc` on every user's machine, and would break LTO between Rust and LLVM whenever their LLVM versions differ.

## Required

- [rattle-ir and the core](/quest/m13/rattle-ir-and-ffi-core.md) - has the parser, the types and the layouts

## Related

- [snek bench](/quest/m7/snek-bench-parity.md) - measures Rattle's own binary beside LLVM's

## Hosts

- linux - from committed or fetched MIR. ARM64 runs on `azure-arm`, and x86-64 with Rattle's own binary on `fedora` or `desktop`
- macos - `mini`, for ARM64 there
