# Verified WebAssembly chain without `rustc`, LLVM, or Lean

## Goal

Close the self-hosting verified WebAssembly pipeline — canonical binary MIR from `mirtext`, verified MIR→MIR optimization (`rattle/miropt` in `m14`), and extended `rattle/mir2wasm` (`#217` constructs + floats) — so the four compiled-byte WebAssembly leaves (`varint`, `packet`, `auth`, `lite`) and `comb` are proven automatically in Rattle and `wasm2lean` can be retired.

## Plan

- **`mir2wasm` soundness (done for integer subset):** Rattle [proves](/README.md#what-the-modules-compute) that compiled modules compute what the MIR says for integer functions (`spike`, `varint`, `comb::fade`).
- **Closing the chain:** add `#217`'s five constructs and IEEE-754 floats to `rattle/mir2wasm`, close the `parse.rt` trust gap via canonical binary MIR from `mirtext`, compose with [`rattle/miropt`](/quest/m14/miropt/README.md) for near-LLVM speed, and retire [`wasm2lean`](/wasm2lean) (`#255`) once all four leaves are covered.
- **Done (`mir2llvm`):** [`mir2llvm`](/README.md#straight-to-llvm) graduated to `m13` as the backend of every native binding of `snek ffi`; `mir2rs` stays for callers in Rust.
