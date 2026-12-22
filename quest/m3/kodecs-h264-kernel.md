# [L] Prove a kodecs-h264 bitstream parser and pixel transform kernel in Rattle

## Goal

Two hot, CVE-prone `kodecs-h264` components — the NAL/SPS/PPS/Exp-Golomb bitstream parser and the 4x4/8x8 IDCT + deblocking filter kernel (using Rattle's portable `Simd<T, N>`) — are proved `#[total]` with zero runtime bounds checks, compiled via `mir2rs`, differentially checked against `kodecs-h264`, and benchmarked with `swole`.

## Plan

- Port the Exp-Golomb/NAL/SPS/PPS parser and 4x4/8x8 IDCT + deblocking filter into a self-contained Rattle crate inside `rattle2` (without modifying `kodecs` yet).
- Prove Exp-Golomb parsing terminates and stays in bit bounds on arbitrary hostile NAL units, and prove macroblock/stride indexing stays in bounds so `mir2rs` emits unchecked loads/stores and portable `Simd<T, N>` vector ops with zero runtime bounds checks.
- Cross-check all outputs against Rattle's interpreter and `kodecs-h264`'s conformance vectors (confirming planted bounds/parse bugs fail proof and diff tests), and publish a `swole` instruction-count table comparing safe Rust `kodecs-h264`, hand-written unchecked Rust, and `mir2rs`.

## Related

- [mir2rs](/quest/m1/mir2rs.md) - MIR-to-unsafe-Rust backend for zero-bounds-check inner loops
- [bench](/quest/m1/bench.md) - `swole` benchmark methodology
- [collections](/quest/m2/collections.md) - `BitReader` and proof helpers
