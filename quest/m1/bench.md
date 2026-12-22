# [S] Measure what the proofs buy

## Goal

The README has a table comparing the same functions as safe Rust, unchecked Rust, Rattle's own O3 build, `mir2c`, and `mir2rs`, so any speed claim rests on numbers.

## Plan

- Measure with [swole](https://github.com/kixel-ai/swole).
- Include a loop where `rustc` already removes bounds/overflow checks and one where it cannot, and explain each difference from the generated machine code (including whether `mir2rs`'s `unchecked_*` and `assert_unchecked` hints close the gap with hand-written unchecked Rust). No difference is a fine result to publish.

## Required

- [mir2rs](/quest/m1/mir2rs.md) - provides the MIR-to-Rust backend to benchmark alongside mir2c
