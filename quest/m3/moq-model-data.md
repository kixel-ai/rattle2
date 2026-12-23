# [M] Port and prove Stage 4c moq-model-data in single-owner native Rattle

## Goal

Port and prove Stage 4c of [`rattle/PORTING.md`](/rattle/PORTING.md) (`util` + `model/{ordered,slots,skipped,skips,delivered,record,expiry,pace,bytes,clock,weak_cache}` + `model/flate` pure `bound`/framing checks, ~282 functions, keeping `flate2`/`zlib-rs` DEFLATE calls at the thin Rust boundary) in single-owner (`&mut self`) native Rattle, compiled via `mir2rs` and differentially tested against `moq-net`.

## Plan

- Build on the native Rattle [`rangemap`](/quest/m3/rangemap.md) and [`moq-slab`](/quest/m3/moq-slab.md) crates, keeping the crate sans-IO, single-owner (`&mut self`), lock-free for `moq-uring` and `wasm32`, and target-independent.
- Replace `hashbrown::Equivalent` / `?Sized` `Borrow<Q>` lookups (`model/ordered.rs`) with Rattle's `HashKey` / `HashQuery`, and construct peer-keyed hash maps with a confined native `SeededState` (`DefaultHasher::new_with_keys`) using random keys injected from Rust to prevent hash-flooding DoS without calling `linux::getrandom`.
- Prove `#![never_panics]`, `#[total]`, ghost byte-budget accounting (`used_bytes <= max_bytes`), synchronized map/arena bijection invariants (`model/ordered`, `model/slots`), and `model/flate` pure `bound`/framing checks (`SYNC_FLUSH_TAIL` and declared-size caps), leaving raw `flate2`/`zlib-rs` `Compress`/`Decompress` at the thin Rust boundary.
- Compile via `mir2rs` for 64-bit and 32-bit (`wasm32`), verify against Rattle's interpreter and differentially against `moq-net` in debug (`ub_checks`), release, and ASan/Miri, confirm planted accounting/bounds bugs fail proofs, and track upstream `moq` files in `rattle/moq.tsv` for `just drift`.

## Required

- [Build and prove a native Rattle rangemap crate](/quest/m3/rangemap.md)
- [Implement and prove single-owner StreamSlab, SliceRef, and model/cache](/quest/m3/moq-slab.md)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
