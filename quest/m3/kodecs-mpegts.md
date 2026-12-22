# [M] Prove kodecs-mpegts sans-IO packet parser and clock recovery in Rattle

## Goal

A self-contained Rattle port of `kodecs-mpegts`'s sans-IO 188-byte TS packet/PAT/PMT/PES parser, packetizer, and 33-bit PCR/PTS/DTS wrap clock recovery is proved `#[total]` (zero panics, zero OOB reads, guaranteed termination on hostile bitstreams) with exact wire round-trip invariants, compiled to a Rust crate and differentially tested against `kodecs-mpegts`.

## Plan

- Build on `rattle-std`'s `BitReader`/`BitWriter` and `StreamSlab` (`m2`) without touching `kodecs` yet.
- Prove 188-byte sync/header framing, adaptation-field and PES length bounds, and 33-bit PCR/PTS wrap arithmetic never overflow, panic, or loop infinitely on malformed inputs.
- Compile via both `mir2rs` and `body2rs`, verify bit-for-bit agreement against Rattle's interpreter and `kodecs-mpegts`'s conformance/property vectors, and benchmark packet throughput in `swole` against `kodecs-mpegts`.

## Required

- [mir2rs](/quest/m1/mir2rs.md) - zero-bounds-check MIR-to-Rust backend
- [body2rs](/quest/m1/body2rs.md) - idiomatic Rust crate export
- [collections](/quest/m2/collections.md) - `BitReader`/`BitWriter` contracts
- [stream-slab](/quest/m2/stream-slab.md) - zero-copy packet buffers
