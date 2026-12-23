# [M] Port and prove moq-mux pure bitstream, fMP4, and timebase cores in native Rattle

## Goal

Port and prove the pure sans-IO media framing and timing cores of `moq-mux` (`codec/annexb`, `codec/av1` OBU parser, `container/fmp4` box/fragment parser, and `catalog/timebase` exact PTS/timescale rescaling) in native Rattle, proving `#![never_panics]`, `#[total]` termination (no infinite MP4 box or AV1 OBU loops), and overflow-free timescale arithmetic, compiled via `mir2rs` for Rust and Web TypeScript.

## Plan

- Extract the pure sans-IO parsing and timebase logic from `moq-mux/src/{codec/annexb,codec/av1,container/fmp4,catalog/timebase}` into a target-independent native Rattle crate (`rattle/moq_mux_core`), keeping async I/O and `serde` JSON serialization in thin Rust.
- Prove `#![never_panics]`, `#[total]` termination (strict remaining-byte decrease on every MP4 box, Annex-B NAL unit, and AV1 OBU so zero-size or nested boxes cannot spin), and overflow-free 64/128-bit timescale conversion invariants in `timebase`.
- Plant zero-size-box infinite-loop, OBU truncation, and timescale-overflow bugs and confirm Rattle refuses each.
- Translate via `mir2rs` (64-bit, `wasm32-wasip1`, `armv7`), verify interpreter parity and differential equivalence against `moq-mux` in debug (`ub_checks`), release, ASan, and Miri, and track upstream files in `rattle/moq.tsv`.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
