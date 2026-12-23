# [XL] Moonshot spike: a proven MIR-to-WASM compiler written in native Rattle

## Goal

Build and prove a minimal `MIR -> WebAssembly` compiler written in native Rattle itself (`#![never_panics]`, `#[total]`, valid WASM binary encoding invariants) that directly compiles a proven subset of Rattle MIR (`rattle/spike`, `rattle/comb`, and a varint codec slice) to executable `.wasm` modules—demonstrating an architecture that removes `mir2rs`, `rustc`, and LLVM from the browser trust base.

## Plan

- Implement a standalone native Rattle crate (`rattle/mir2wasm`) that parses Rattle's `mirtext` format (or a canonical binary MIR table emitted by `rattle/mirtext`), refuses any unsupported MIR construct cleanly by name, and emits a valid WebAssembly 1.0 binary module (`type`, `function`, `memory`, `export`, `code` sections, LEB128 encoding, structured control flow lowering for MIR blocks/loops, linear memory frame/stack management).
- Prove `#![never_panics]`, `#[total]` compilation termination, valid LEB128/section-length framing invariants, and (as a stretch goal) semantic preservation for straight-line arithmetic/control-flow ops inside Rattle/AnTT.
- Execute the emitted `.wasm` modules in `wasmtime` / Node V8 and compare every output bit-for-bit against Rattle's own interpreter across `spike`, `comb`, and a varint slice, plus confirm planted encoder/codegen bugs fail both Rattle proofs and differential execution.
- Benchmark compile speed, `.wasm` byte size, and runtime speed against `mir2rs -> rustc -> wasm32-wasip1`, and write a clear findings report on whether expanding `mir2wasm` to full MoQ crates is viable.
- Decided 2026-12-22 (afk, /quest-afk): this spike ships nothing. `mir2rs` stays the one backend, as the [port rules](/quest/README.md) say, and adopting `mir2wasm` would be a maintainer decision that changes them.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
