# [S] Build and prove a native Rattle rangemap crate

## Goal

Implement and prove a small native Rattle `rangemap` crate (`RangeSet`, `RangeMap`, `RangeInclusiveSet`, `RangeInclusiveMap`, ~50 functions) with `Sorted`, `Disjoint`, and `NonAdjacent` coalescing invariants plus the reusable `BTreeMap` half-open range lemma from [`rattle/PORTING.md`](/rattle/PORTING.md) §4.2, differentially tested against Rust's `rangemap` and compiled via `mir2rs` for 64-bit and 32-bit.

## Plan

- Implement `RangeSet`, `RangeMap`, `RangeInclusiveSet`, and `RangeInclusiveMap` in native Rattle backed by `BTreeMap` (~400–600 LOC), keeping the crate target-independent (no `#![targets("x86_64-linux")]`) and single-owner (`&mut self`).
- Factor the reusable `BTreeMap` half-open range lemma (`specs.key_ranges.is_backward` for one-sided `range(..=k)`, `range(k..)`, `range_mut(..k)`) so downstream Stage 3–4 crates (`kixel-net-route`, `moq-model-data`) reuse it without repeating proofs.
- Prove `#![never_panics]`, `#[total]`, and the `Sorted` / `Disjoint` / `NonAdjacent` coalescing invariants across insert, remove, gaps, and lookup operations; verify planted coalescing/boundary bugs fail proofs.
- Compile via `mir2rs` for 64-bit and 32-bit (`wasm32`) and differentially test against Rust's `rangemap` crate and Rattle's interpreter in debug (`ub_checks`), release, and ASan/Miri.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
