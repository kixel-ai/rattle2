# [M] Optimize rattle/kongest, strengthen proofs, and re-evaluate moq adoption

## Goal

Optimize [`rattle/kongest`](/rattle/kongest) with Rattle-native idioms and stronger safety proofs, re-benchmark it with `swole sim` against `moq`'s `rs/kongest` after `mir2rs` codegen and `armv7` upgrades, verify `aarch64`, `armv7`, and `wasm32-wasip1`, and produce a refreshed `Maintainer:` decision on adopting `kongest` in `moq`.

## Plan

- Apply Rattle-native performance improvements in `rattle/kongest`: pass `&Ack<'_>` by reference, perform in-place `MaxFilter` updates, avoid double-copying 64-byte `Option<Sample>`, and annotate hot value wrappers with `#[inline(always)]` and rare error/fallback paths with `#[cold] #[inline(never)]`.
- Strengthen `rattle/kongest`'s proofs with `Near`-style cwnd, pacing, and `Pacer` safety invariants (retaining `#![never_panics]` and `#[total]` termination, and testing planted invariant bugs).
- Keep `moq`'s `rs/kongest` untouched as the lockstep oracle and verify bit-for-bit differential parity on the simulated bottleneck suite plus `just drift`.
- Re-benchmark with `swole sim` against `moq`'s `rs/kongest` on `kuic`'s benches and explain each instruction-count delta; verify builds and tests across x86-64 (debug `ub_checks`, release, ASan/Miri), `aarch64`, `armv7`, and `wasm32-wasip1`.
- End with a refreshed `Maintainer:` decision on moving/adopting `kongest` in `moq` (noting any public API changes for `moq`'s next breaking release).

## Required

- [Upgrade mir2rs codegen performance and generalize 32-bit (armv7) support](/quest/m3/mir2rs-codegen-perf.md)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
