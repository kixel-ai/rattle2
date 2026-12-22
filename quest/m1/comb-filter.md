# [M] Prove the Opus comb filter and ship it without checks

## Goal

`comb_filter` from `moq-dev/kodecs`'s `kodecs-opus/src/safe/celt/comb.rs` is proven in Rattle, generated as Rust without bounds checks, gives bit-identical output, and has its speed compared with today's version.

## Plan

- This is where the checks cost the most: [removing them](https://github.com/kixel-ai/rust2/issues/2096) made this function take 32% less time, against about 1% fewer instructions in MoQ's transport.
- Its inputs depend on each other (`at`, `n`, both pitch periods and the buffer's length), so the caller builds one checked value that holds the buffer and the filters. `tapset` becomes an enum.
- Use `MaybeNan<f32>`, since the audio may hold any float and Rattle's plain `f32` arithmetic would need a proof that no result is a NaN.
- Leave out `#![targets]`, so that the proof also covers wasm32's `usize`.
- Prove that it stays in bounds and ends. That it filters correctly stays tested, against the current Rust on random and real inputs.
- Measure `kernel/comb_filter` in `kodecs-opus/benches/kernels.rs` with swole, and explain the result from the machine code. LLVM already vectorizes the main loop with its checks in place, so look at the cross-fade loop first.
- If it wins, file an issue on kodecs that offers the generated file.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64

## Required

- [Drop the bounds checks and enforce the crate boundary](/quest/m1/unchecked.md) - the build being measured
