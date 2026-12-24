# [M] Investigate dialect migration, macro contracts, proof modularity and PGO/LTO

## Goal

Determine which of Rattle's non-advertised compiler, type-system and proof-engineering features cut porting time, incremental proof time, or native binary latency across `moq`, `kuic` and `snek`.

## Plan

- **Incremental Rust-dialect porting (`#[dialect(Rust)]` + `std::lang::rust::native`)**: test compiling one unported medium-sized module of `kuic` or `moq-net` as `.rs` in Rattle's Rust dialect first (getting a memory-safety verdict fast) and tightening contracts selectively with `std::lang::rust::native`, comparing wall time and friction against full native `.rt` rewrites.
- **Proof modularity & speed**: benchmark `proofs/Impls.antt` (opaque law proofs that do not recheck downstream crates), `specs/Impls.antt`, `lemmas/`, scoped `m-default_tactic`, `#![total(derives)]`, `Model::{given, facts}`, `NAME-short_slices`, `bounds-end`/`bounds-panic`, multi-triple `spec { .. }` and `spec defaults` on an existing multi-crate stack (`moq_wire` or `kuic_wire`). Measure incremental proof speedup after a law edit and lines of boilerplate removed.
- **Type-system & macro ergonomics**:
  - Evaluate `core::marker::Brand` (runtime-chosen ghost values), `#[keyed_by(Trait)]` + named trait impls (`impl Ord for T as ByX`), `#[dyn_form]` / `#[tail_form]` / `ArcTail` (`Arc<Mutex<dyn Trait>>`), `#[may_dangle]`, and custom `static`/`const` (`X-first_value`) for `moq_track`, `kuic` schedulers and `moq_route`.
  - Prototype `#[macro_derive(attributes(..))]` and contract-emitting `macro_rules!` (`rattle/docs/MACROS.md`) on wire error/enum boilerplate (`thiserror`/`num_enum` replacements in `moq_wire` and `kuic_wire`).
  - Document when classical axioms (`Prim.Axiom.{lem,ac}`) are or aren't acceptable (policy: keep default verdicts axiom-free).
- **Native Rattle build levers**: benchmark `whole_program` (LTO), `profile` (PGO), `--processor` (AVX2 / x86-64-v4), `rattle build --unproved --incremental` and `tools/frames` on `native_relay` and `rattle/corpus/bench` (or `mir2wasm`) against `mir2rs` + `rustc -O3` to see how much of the LLVM gap native Rattle closes.
- Update [rattle/GUIDE.md](/rattle/GUIDE.md) with every proven win and file follow-up quests for repo-wide adoption.

## Related

- [snek bench](/quest/m7/snek-bench-parity.md) - native Rattle vs Rust/LLVM benchmarking harness
- [Spike mir2llvm on six programs](/quest/m17/mir2llvm-spike.md) - compares LLVM optimization against native Rattle

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
