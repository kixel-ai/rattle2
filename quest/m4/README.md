# mir2rs foundation, build-time codegen, WASM size, fuzzing, and Rust/TS/FFI pipeline

## Goal

Eliminate parallel-PR merge conflicts from committed generated Rust, cut WASM bundle bloat from duplicated generics, upgrade `mir2rs`'s boundary and concurrency runtime for `rust2-ffi` (Rust, TypeScript, and FFI languages), stress-test `mir2rs` on Rattle's upstream corpus, and validate one proven Rattle engine end-to-end across Rust, Web TypeScript, and Python.

## Plan

- Commit Rattle MIR and the hashes of its sources while generating Rust at build time so `mir2rs` changes stop rewriting multi-megabyte `generated/*/src/mir.rs` files across every parallel PR.
- Measure hand-written Rust vs `mir2rs` WASM sizes and deduplicate monomorphic copies of generic MIR functions in `mir2rs`.
- Extend `mir2rs` with plain `pub`-field value structs (so `rust2-ffi` exports zero-alloc records instead of opaque heap handles), slice-capable `[stand-ins]` (`&[u8]` / `&mut [u8]`), `[u8; N]`, tuples, `String`, crate-enum errors/callbacks, and native OS futex.
- Validate `mir2rs` against Rattle's ~820 upstream test programs and random generator, upgrade `just migrate`, and benchmark one proven Rattle core across Rust, browser TypeScript (`rust2-ffi` `wasm32-wasip1`), and Python.
