# Automated translation validation for mir2llvm

## Goal

Automatically verify that [`mir2llvm`](/mir2llvm) (the shipping native FFI backend) preserves Rattle's MIR semantics through both `-O0` IR lowering and LLVM `opt -O3` optimization across real crates (including functions with loops and UB annotations), replacing unshipped manual `wasm2lean` leaf proofs with zero-maintenance CI gates.

Non-goals: certifying LLVM's `llc` machine-code backend, proving `mirtext`, or writing per-function manual Lean proofs.

## Plan

Split translation validation cleanly at the IR boundary so both halves develop and run independently:

- **MIR → `-O0` LLVM IR:** lockstep SMT bisimulation cutting at loop headers (validating loops without loop invariants and verifying emitted `nuw`/`nsw`/`!range`/`!nonnull`/`llvm.assume` flags follow from MIR semantics).
- **`-O0` LLVM IR → `opt -O3` LLVM IR:** Alive2 (`alive-tv`) validating LLVM's optimization passes and catching unsound UB annotations.
- Every gate reports exact per-function coverage (validated / unsupported / timeout), refuses silent skips, catches planted `mir2llvm` bugs, and keeps the README's proven (SMT-validated) vs. trusted (`mirtext`, `llc`, Z3/Alive2, SMT lifter) boundary explicit.
