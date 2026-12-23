# [M] Port and prove kuic varint and range_set in native Rattle

## Goal

Port and prove the bottom layer of `kuic` from [`rattle/KUIC_PORTING.md`](/rattle/KUIC_PORTING.md) (`varint`, `coding` primitives, and `range_set` — ~500 LOC) in native Rattle, proving `#![never_panics]`, `#[total]`, varint round-trip bijectivity, and `RangeSet` sortedness/disjointness/coalescing invariants, compiled via `mir2rs` and differentially tested against `kuic`.

## Plan

- Port `kuic`'s `varint.rs`, pure `coding.rs` helpers, and `range_set/` (`array_range_set` and `btree_range_set`, replacing `btree_map::Range::default()` with `Option` per `rattle/KUIC_PORTING.md`) into a target-independent native Rattle crate (`rattle/kuic_base`).
- Prove `#![never_panics]`, `#[total]`, varint encode↔decode round-trip and canonical-length bounds (`< 2^62`), and `RangeSet` invariants (strictly ordered, non-overlapping, maximally coalesced intervals, accurate element count / bounds).
- Plant bugs (off-by-one varint limit, overlapping merge, non-coalesced adjacent insert) and confirm Rattle refuses each.
- Translate via `mir2rs` for 64-bit, `wasm32`, and `armv7`, verify against Rattle's interpreter and differentially against `moq`'s `rs/kuic` across randomized interval/varint scripts, and track upstream files in `rattle/moq.tsv` for `just drift`.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
