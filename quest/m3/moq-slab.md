# [M] Implement and prove single-owner StreamSlab, SliceRef, and model/cache

## Goal

Implement and prove Stage 4b of [`rattle/PORTING.md`](/rattle/PORTING.md) — a single-owner (`&mut self`) native Rattle `StreamSlab`, 12-byte `SliceRef { slab: u32, offset: u32, len: u32 }`, and `model/cache` (per [moq-dev/moq#13170](https://github.com/moq-dev/moq/issues/13170)) with zero `unsafe` and zero internal locks (compatible with `moq-uring` and `wasm32`) — compiled via `mir2rs` and benchmarked with `swole` against `moq-net`'s `frame/segment.rs` and `frame/safe.rs`.

## Plan

- Implement `StreamSlab` and 12-byte `SliceRef { slab: u32, offset: u32, len: u32 }` plus `model/cache` in single-owner (`&mut self`) native Rattle using Rattle's `std::slot::Slots` / `chunks`-style `split_at_mut`, eliminating `bytes::Bytes` and internal mutexes from Rattle.
- Prove `#![never_panics]`, `#[total]`, ghost prefix monotonicity (`take published_old slab_new == take published_old slab_old`, ensuring published bytes `[0..published)` are immutable while `[published..cap)` appends), and linear/ghost active-reader reclamation accounting (no slab is reclaimed while active readers hold references).
- Verify planted slab-reclamation, prefix-mutation, and bounds bugs fail Rattle proofs and interpreter checks; keep `SliceRef` ↔ `bytes::Bytes` conversion at the thin Rust boundary only.
- Compile via `mir2rs` for 64-bit and 32-bit (`wasm32`), test in debug (`ub_checks`), release, ASan, and Miri, and benchmark with `swole` against `moq-net`'s `model/frame/segment.rs` (`unsafe`) and `model/frame/safe.rs` (copy fallback), explaining the instruction-count and memory-traffic results.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
