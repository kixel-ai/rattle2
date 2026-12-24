# Closing the chain of proofs, and tools in Rattle

## Goal

Fewer things to trust between a contract and what runs. The core of our own tool becomes a native Rattle binary. For WebAssembly, one proof covers our compiler from MIR, and others cover the bytes that LLVM made.

## Plan

- **Keep the proofs apart.** Rattle's proof covers its MIR, a proof of `mir2wasm` would cover its translation, and a Lean proof covers one module's bytes. Say which one a claim rests on, and never add them up.
- `mir2rs` stays the one backend that ships for native code and WebAssembly. Changing that is the maintainer's decision.
