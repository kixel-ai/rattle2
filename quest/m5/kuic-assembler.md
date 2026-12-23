# [M] Port and prove kuic stream assembler and send_buffer on rattle/slab

## Goal

Port and prove `kuic`'s peer-controlled out-of-order stream reassembly buffer and outgoing stream buffer (`connection/assembler.rs` and `connection/send_buffer.rs` from [`rattle/KUIC_PORTING.md`](/rattle/KUIC_PORTING.md), which currently have zero proofs or models in `moq`) in single-owner native Rattle backed by `rattle/slab`, proving `#![never_panics]`, `#[total]`, gap/offset ordering invariants, and bounded buffer accounting.

## Plan

- Build on [`rattle/slab`](/rattle/slab) (converting to/from `bytes::Bytes` only at the thin Rust wrapper edge) and keep the crate sans-IO, single-owner (`&mut self`), and target-independent.
- Replace `assembler::Buffer`'s handwritten `Ord` (used only by a single `take_while`) with a plain comparison method so no extra `Ord` law proofs are owed, and prove `assembler`'s sortedness, non-overlapping chunk invariants, contiguous-read cursor advancement, and exact buffered-byte accounting.
- Prove `send_buffer`'s acknowledged-range trimming, retransmission range tracking, and offset monotonicity without arithmetic overflow or out-of-bounds slices.
- Plant overlap, off-by-one cursor, and byte-accounting bugs to confirm Rattle refuses them; translate via `mir2rs` (64-bit, `wasm32`, `armv7`), verify interpreter + ASan/Miri (zero leaks) + differential parity against `moq`'s `rs/kuic`, and track upstream files in `rattle/moq.tsv`.

## Required

- [Port and prove kuic varint and range_set in native Rattle](/quest/m5/kuic-wire-base.md)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
