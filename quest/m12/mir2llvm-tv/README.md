# Automated translation validation for mir2llvm

## Goal

Automatically verify via SMT that [`mir2llvm`](/mir2llvm) (the shipping native FFI backend) preserves Rattle's MIR semantics through `-O0` LLVM IR lowering across real crates (including unbounded loops and UB annotations), replacing unshipped manual `wasm2lean` leaf proofs with a zero-maintenance CI gate.

Non-goals: validating LLVM's `opt -O3` pipeline with Alive2 (dropped after an empirical spike showed Alive2 21.0 cannot parse LLVM 23.1.5 IR, fails on `-O3` IPO/inlining, OOMs/times out on 6/8 pre-inlined leaves, and only unrolls loops 1 iteration), certifying LLVM's `llc` machine-code backend, proving `mirtext`, or writing per-function manual Lean proofs.

## Plan

- **MIR → `-O0` LLVM IR:** lockstep SMT bisimulation cutting at loop headers (backed by a parallel `z3` + `bitwuzla` portfolio, per-object non-escaped `Storage`/`sret` separation, and an independent `Layout/Rules.antt` calculator), validating arbitrary loops without loop invariants and proving every emitted `nuw`/`nsw`/`exact`/`!range`/`!nonnull`/`llvm.assume`/`noalias` flag follows from MIR semantics.
- Every gate reports exact per-function coverage (validated / refused / timeout), refuses silent skips, catches all 8 IR-level planted `mir2llvm` bugs with SMT counterexamples, and keeps the README's proven (Rattle MIR) vs. SMT-validated (`MIR → -O0 LLVM IR`) vs. tested (`opt`, `llc`, `crossing.rs` C ABI, `runtime.c`, `mirtext`) boundaries explicit.
