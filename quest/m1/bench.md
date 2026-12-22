# [S] Measure what the proofs buy

## Goal

The README has a table comparing the same functions as safe Rust, unchecked Rust, Rattle's own O3 build, and Rattle through C, so any speed claim rests on numbers.

## Plan

- Measure with [swole](https://github.com/kixel-ai/swole).
- Include a loop where rustc already removes the checks and one where it can't, and explain each difference from the machine code. No difference is a fine result to publish.

## Required

- [Spike](/quest/m0/spike.md) - the toolchain and the C build
