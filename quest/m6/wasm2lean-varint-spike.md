# [M] Spike a Lean proof of a compiled varint reader with wasm2lean

## Goal

Prove in Lean 4 that one varint reader, as the `.wasm` bytes that `mir2rs`, `rustc` and LLVM made of it, returns the right value and length in bytes for every input. For that function, `mirtext`, `mir2rs`, `rustc` and LLVM then no longer have to be trusted. This ships nothing, and decides whether to do the same for more leaf kernels.

## Plan

- Pin [`wasm2lean`](https://github.com/ANRGUSC/wasm2lean) (BSD-3-Clause), such as at `2a22daf419e1c48c4f715fda6a13b3e2615971d2`, and fetch it instead of copying it. It is untrusted code: run it without access to credentials or the home directory. Copy nothing from `antt2lean` or `arm2lean`, which have no license.
- Compile `get_var` of [`rattle/kuic_base`](/rattle/kuic_base/src/coding.rt) through `mir2rs` for wasm32, behind a small export that takes a pointer and a length, and tells a missing varint from a zero. Pin the bytes by their hash, and lift those.
- State the theorem against a short definition of [RFC 9000's varint](https://www.rfc-editor.org/rfc/rfc9000#section-16) in Lean, not against the lifted code. It covers every input, also one that is too short, and says that the export doesn't trap. Name each assumption about memory and the stack.
- Plant a `<=` for a `<` in `mir2rs`, compile again, and see the theorem fail. Rattle can't see that bug, since it proves the MIR.
- Report this proof apart from Rattle's. It trusts Lean and `wasm2lean`'s semantics of WebAssembly, and Rattle's proof is about its MIR. List the axioms that the theorem uses.
- Record the size of the proof, the time to check it, and what of it another kernel could reuse, with a verdict on expanding.
- Run Lean, proofs and replays alike, only on `azure-x64` or `azure-arm`, never on `fedora`. `just ci` doesn't run it.
- Decided 2026-12-23: ✅ spike wasm2lean on mir2rs's compiled varint reader as a separate Lean proof (rejected: mir2wasm-vs-mir2rs equiv due to 64-bit vs 32-bit pointers, skip Lean).

## Hosts

- linux - Rattle only runs on x86-64 Linux, and Lean only on `azure-x64` or `azure-arm`, never `fedora`
- x86_64

## Related

- [A proven MIR-to-WASM compiler](/quest/m6/proven-mir2wasm-spike.md)
