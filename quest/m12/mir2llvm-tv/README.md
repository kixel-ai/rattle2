# Automated translation validation for mir2llvm

## Goal

Automatically verify that [`mir2llvm`](/mir2llvm) (the shipping native FFI backend) preserves Rattle's MIR semantics through both `-O0` IR lowering and LLVM `opt -O3` optimization across real crates (including functions with loops and UB annotations), replacing unshipped manual `wasm2lean` leaf proofs with zero-maintenance CI gates.

Non-goals: certifying LLVM's `llc` machine-code backend, proving `mirtext`, or writing per-function manual Lean proofs.

## Plan

Split translation validation cleanly at the IR boundary so both halves develop and run independently:

- **MIR → `-O0` LLVM IR:** lockstep SMT bisimulation cutting at loop headers (validating arbitrary loops without loop invariants and proving emitted `nuw`/`nsw`/`exact`/`!range`/`!nonnull`/`llvm.assume`/`noalias` flags follow from MIR semantics).
- **`-O0` LLVM IR → `opt -O3` LLVM IR:** Alive2 (`alive-tv`) validating LLVM's optimization passes on the annotated IR within a stated loop-unroll bound.
- Every gate reports exact per-function coverage (validated / unsupported / timeout) and loop-unroll bounds, refuses silent skips, catches planted bugs, and keeps the README's proven (SMT-validated) vs. trusted (`mirtext`, `llc`, Z3/Alive2, SMT lifter) boundary explicit.
