# [M] Port kio SendCredit to Rattle and compare against Verus, Aeneas, and rust2-lean

## Goal

`kio`'s pure `SendCredit` and `WarmSettle` machines are ported into a self-contained crate in `rattle2`, proved for `WithinCredit` and `options_rank_below` (`#[total]`, panic-free, overflow-free), compiled to Rust via `mir2rs` and `body2rs`, differentially tested against `kio`'s native Rust outcomes, and published as a head-to-head comparison row against Verus, Aeneas, and `rust2-lean`.

## Plan

- Port the exact machine semantics from `kio/lab/pure-machine` (matching the baseline in `rust2/driver/lean/README.md`) into `rattle2`, without touching `moq` or `rust2`.
- Prove `WithinCredit` and `options_rank_below` directly in Rattle/AnTT with zero custom axioms, and verify planted logic/credit bugs fail the proof.
- Replay `rust2`'s randomized `SendCredit` state/event traces across Rattle's interpreter, `mir2rs`, and `body2rs` to confirm bit-for-bit agreement with native Rust.
- Record proof/spec line counts, warm/cold verification times, and `swole` runtime instruction counts beside the existing `rust2-lean`, Aeneas, and Verus numbers in `rattle2`'s README.

## Required

- [mir2rs](/quest/m1/mir2rs.md) - MIR-to-Rust backend required by the Goal
- [body2rs](/quest/m1/body2rs.md) - typed-body-to-Rust backend required by the Goal

## Related

- [bench](/quest/m1/bench.md) - `swole` measurement harness
- [collections](/quest/m2/collections.md) - shared `rattle-std` helpers
