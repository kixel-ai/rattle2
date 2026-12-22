# [M] Prove the Opus comb filter and ship it via mir2rs

## Goal

`comb_filter` from `moq-dev/kodecs`'s `kodecs-opus/src/safe/celt/comb.rs` is proven in native Rattle, generated as unchecked Rust via `mir2rs`, produces bit-identical output, and has its speed compared with today's version in `swole`.

## Plan

- This is where dropping bounds checks pays off most: [removing them](https://github.com/kixel-ai/rust2/issues/2096) cut runtime by 32%, vs ~1% in MoQ's transport.
- Its inputs depend on each other (`at`, `n`, both pitch periods, and buffer length), so the caller constructs one Rattle-proved checked value holding the buffer and filter parameters; `tapset` becomes an enum.
- Use `MaybeNan<f32>`, since audio buffers can hold any float and plain `f32` would need a proof that no result is NaN.
- Omit `#![targets("x86_64-linux")]` so the function proof covers 32-bit `wasm32` `usize` too.
- Prove in-bounds indexing and termination (`#[total]`); keep filtering accuracy differentially tested against Rattle's interpreter and `kodecs-opus` on random and real audio clips in debug (`ub_checks`), release, and ASan/Miri.
- Measure `kernel/comb_filter` in `kodecs-opus/benches/kernels.rs` with `swole`, inspect the generated assembly (especially the cross-fade loop and `noalias` recovery via the inlined wrapper), and if it wins, file an issue on `kodecs` offering the generated file.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64

## Required

- [Translate Rattle MIR to unsafe Rust](/quest/m1/mir2rs.md) - the MIR-to-Rust backend being measured
