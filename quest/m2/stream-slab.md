# [L] Prove a zero-copy StreamSlab and SliceRef buffer design in Rattle

## Goal

A Rattle-native alternative to `Arc`-based `Bytes` — split append-only `StreamSlab`, compact 12-byte `SliceRef { slab, offset, len }`, and a `Lender`-backed disjoint mutable packet builder — is formally proven memory-safe, leak-free, and exact-accounting with zero `Mutex` and zero per-frame atomic refcounts, compiled to Rust via `rattle2`.

## Plan

- Lean on Rattle's separation logic (`impl Owns`, fractional permissions `points`, `Lender<'a, T>` disjoint sub-slices, linear handles without `Drop`, and `Acquire`/`Release` atomics over `UnsafeCell` as in `core/src/sync/set_once.rt`) instead of porting `bytes::Bytes`'s `Arc` + vtable design.
- Extend `mir2rs` (and `body2rs` where used) with translation support for Rattle's `Acquire`/`Release`/`SeqCst` atomic intrinsics and `UnsafeCell` loads/stores, cross-checked against Rattle's interpreter.
- Prove: (1) `StreamSlab` splits cleanly at monotonic `published` into shared read-only `[0..published)` for readers and exclusive mutable `[published..cap)` for the writer with zero `Mutex`; (2) `SliceRef` bounds (`offset + len <= published <= cap`) and ghost memory-budget accounting (`total_bytes <= quota`, eliminating hidden 64 KiB backing pinning); (3) `Lender`-backed disjoint mutable ranges for zero-copy header/payload/AEAD-tag packet assembly.
- Cross-check compiled Rust output against Rattle's interpreter (and see a deliberately broken invariant fail), and benchmark 1-to-N fanout and small-frame allocation counts in `swole` against `bytes::Bytes`.
- Complements [moq-dev/moq#13170](https://github.com/moq-dev/moq/issues/13170) without modifying `moq`.

## Required

- [mir2rs](/quest/m1/mir2rs.md) - compiles the MIR-verified slab core to Rust

## Related

- [body2rs](/quest/m1/body2rs.md) - compiles readable Rust and `rust2` bindings
- [bench](/quest/m1/bench.md) - `swole` benchmarking harness
