# [M] Export data-carrying enums, CopyWrapper slices, and zero-copy Vec buffers across mir2rs

## Goal

Extend [`rattle/mirtext`](/rattle/mirtext) and [`mir2rs`](/mir2rs) to safely export public data-carrying `enum`s (without ghost invariants), `&[CopyWrapper]` / `&mut [CopyWrapper]` slices (for APIs like `&[Acked]` and `&[Property]`), and zero-copy `Vec<u8>` / `&mut Vec<u8>` boundary crossings (reusing Rust's `std::alloc` already wired in [`mir2rs/src/rt.rs`](/mir2rs/src/rt.rs)), verified on `rattle/boundary` and `generated/boundary` under debug `ub_checks`, release, ASan, Miri, `wasm32`, and planted bugs.

## Plan

- Extend `rattle/mirtext` to emit the metadata needed for public data-carrying `enum`s (refusing any enum carrying a ghost invariant or unsupported field type), slice parameters/returns of `Copy` wrapper newtypes (`&[CopyWrapper]`, `&mut [CopyWrapper]`), and `Vec<u8>` / `&mut Vec<u8>` arguments and returns.
- Update [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs) and [`mir2rs/src/surface.rs`](/mir2rs/src/surface.rs) to generate safe Rust wrappers for all three forms while continuing to refuse any unsupported variant, layout mismatch, or invariant-bearing type with a clear error naming the construct.
- Reuse Rust's `std::alloc` allocator already wired in `mir2rs/src/rt.rs` for zero-copy `Vec<u8>` / `&mut Vec<u8>` ownership and capacity transfer across the MIR↔Rust boundary, ensuring layout/alignment and drop semantics match Rattle's `alloc::vec::Vec<u8>` on both 64-bit and 32-bit targets.
- Add representative exercises and refusal cases to `rattle/boundary`, `generated/boundary`, and [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs).
- Verify with Rattle's interpreter differential suite in debug (`ub_checks`), release, ASan (with leak check), Miri (strict provenance, stacked borrows, and leak check), `wasm32`, and planted translator bugs.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
