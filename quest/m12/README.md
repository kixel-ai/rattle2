# Tools in Rattle and closing the chain of proofs

## Goal

Fewer things to trust between a contract and what runs: move `snek`'s trimmed 6-crate certificate-checking kernel (`snek_key`, `snek_ledger`, `snek_plan`, `snek_schedule`, `snek_builds`, `snek_standing`, plus proven `declares_foreign` and `modules::of_program`) to a native Rattle runner (`snek-runner`) behind the untrusted Rust planner. (Translation validation of `mir2llvm` is done, and replaced the `wasm2lean` leaf proofs; see [README.md](/README.md#each-function-against-its-mir). `mir2wasm` soundness is done for functions without floats; see [README.md](/README.md#what-the-modules-compute).)

## Plan

- **Keep proven, SMT-validated, and tested claims strictly apart.** Rattle/AnTT proves 64-bit MIR; `mir2llvm` translation validation SMT-validates `MIR → -O0 LLVM IR` (leaving `opt`, `llc`, `crossing.rs` C ABI, and `runtime.c` tested). Never add them up into a single claim.
- **Harden and scale the TCB boundary and translation validation:** close verified soundness/UB/safety bugs across `snek_standing`, `snek_builds`, `rattle-ir`, `mir2rs`, `mir2llvm`, `native`, and `stand-ins`, eliminate fragile LLVM IR text-rewriting passes in `mir2llvm`, make `mir2llvm-tv` failures diagnosable without weakening its independent allowlist, and scale `mir2llvm-tv` fact slicing, shared-table SIMD swizzle terms, and periodic >4 KiB aggregate equality for large codec and protocol functions.
- `mir2rs` stays the one backend that ships for native code until [`mir2llvm`](/README.md#what-it-lacks-for-a-binding) can carry the bindings.
