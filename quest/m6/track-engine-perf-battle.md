# [M] Zero-copy Track Engine perf battle (Arena, Half, select_unpredictable, and mir2rs noalias)

## Goal

Push proven native Rattle + `mir2rs` strictly past hand-written `moq-net` across 1, 64, and 512 readers and across `moq_wire`'s lagging object-property/namespace hot paths (+30–45% instructions today) by combining Rattle's `arena::Arena`, `extend_zeroed`, `std::algebra::Half`, and `core::hint::select_unpredictable` with a `mir2rs` `noalias` / in-place sret codegen pass, measuring each lever individually with `swole sim`.

## Plan

- Profile the exact LLVM codegen gaps left in `mir2rs` after `m3/mir2rs-codegen-perf` (specifically `&mut` lowering to `*mut u8` losing `noalias`, whole-struct `Option<T>` copies instead of in-place writes, and small-`Vec` churn in `moq_wire` object properties/namespaces).
- Prototype a sound `noalias` / disjoint-`&mut` and sret/copy-elision upgrade in `mir2rs` (verified under Miri stacked/tree borrows, ASan, and planted aliasing bugs!) and apply Rattle's `arena::Arena`, `extend_zeroed`, and branchless `select_unpredictable` patterns to `moq_wire` and the Track Engine hot paths.
- Report a before/after `swole sim` instruction table isolating each lever across `moq_wire` (object properties, namespace requests, ledger), `kongest`, `slab`, and the Track Engine at 1, 64, and 512 readers.

## Required

- [Spike and prove single-owner MoQ Track Engine with linear Owed tokens](/quest/m5/track-engine.md)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
