# [M] Prove the compiled bytes of three more leaves in Lean

## Goal

Lean proves that three more small functions which read hostile input or guard access do what their standard or rule says, as the `.wasm` bytes that `mir2rs`, `rustc` and LLVM made of them. A mistake that `mir2rs` could make in any of them breaks its proof.

## Plan

- Follow [the varint proof](/README.md#a-proof-of-compiled-bytes): a small program for each leaf, a module that is pinned by its hash, a definition that knows nothing of the code, and [`Leaf.lean`](/wasm2lean/varint/Leaf.lean) shared by all. Move that file and `varint.sh` to where every leaf can use them.
- **Only code without loops.** That proof found loops not worth it, as Rattle already has their invariants. Export the function that ships, or factor its step without a loop out of the crate and have the crate call it:
  - **`kuic_packet`:** the first byte, version and lengths of one short or long header, from [`read_header`](/rattle/kuic_packet/src/decode.rt). The loop over 0-RTT packets around it, and copying connection IDs, stay out.
  - **`moq_auth`:** which role's grant is asked, and whether a prefix ends at a segment where its bytes ended, with the lease's `due`. The walk along a path is a loop, so it stays with Rattle's proof. Say that next to the claim.
  - **`moq_wire`:** the headers of [`Group`](/rattle/moq_lite/src/group.rt) and [`Datagram`](/rattle/moq_lite/src/datagram.rt), in each version.
- For each, plant a bug in `mir2rs` such as `<=` for `<`, see the proof fail, and let Lean prove that the claim is then wrong.
- State what a caller promises about memory and the stack, and list the axioms.
- Record the size of each proof, the time to check it, how much of `Leaf.lean` it reuses, and what an update of `rustc` breaks. If a leaf costs far more than the varint did, stop there and say why.
- `just ci` runs none of this. Batch the proofs into one run of Lean.

## Hosts

- linux - Lean runs only on `azure-x64` or `azure-arm`, never on `fedora`, and Rattle needs x86-64, so use `azure-x64`
- x86_64
