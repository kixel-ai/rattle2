# Tools in Rattle and closing the chain of proofs

## Goal

Fewer things to trust between a contract and what runs: move `snek`'s trimmed 6-crate certificate-checking kernel (`snek_key`, `snek_ledger`, `snek_plan`, `snek_schedule`, `snek_builds`, `snek_standing`, plus proven `declares_foreign` and `modules::of_program`) to a native Rattle runner (`snek-runner`) behind the untrusted Rust planner, plan to retire the unshipped `wasm2lean` leaf proofs (#255) in favor of automated translation validation on the shipping `mir2llvm` backend, recover zero-patch AnTT-checked 32-bit (`wasm32`/`armv7`) overflow proofs for `mir2rs`, and verify multi-endpoint protocol liveness across `kuic` and `moq` sans-IO cores with `klaw` and adversarial simulation. `mir2wasm` soundness is done for functions without floats, in [`m17`](/quest/m17/README.md).

## Plan

- **Keep proven, SMT-validated, and tested claims strictly apart.** Rattle/AnTT proves MIR (and `verdict32` proves 32-bit MIR conditional on Rust's allocator axiom); `mir2llvm` translation validation SMT-validates `MIR → -O0 LLVM IR` (leaving `opt`, `llc`, `crossing.rs` C ABI, and `runtime.c` tested); `klaw` exhaustively tests multi-endpoint liveness within finite model bounds, and seeded simulation tests larger realistic scales. Never add them up into a single claim.
- `mir2rs` stays the one backend that ships for native code until [`mir2llvm`](/README.md#what-it-lacks-for-a-binding) can carry the bindings.
