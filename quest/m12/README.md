# Tools in Rattle and closing the chain of proofs

## Goal

Fewer things to trust between a contract and what runs. The proof core of `snek` becomes a native Rattle binary. Lean proofs for four compiled WebAssembly leaves (`varint`, `packet`, `auth`, `lite`) are done; `mir2wasm` soundness is done for functions without floats, in [`m17`](/quest/m17/README.md).

## Plan

- **Keep the proofs apart.** Rattle's proof covers its MIR, and a Lean proof covers one module's compiled bytes. Say which one a claim rests on, and never add them up.
- `mir2rs` stays the one backend that ships for native code until [`mir2llvm`](/README.md#what-it-lacks-for-a-binding) can carry the bindings.
