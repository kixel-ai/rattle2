# Toolchain velocity and Rattle to Rust

## Goal

Speed up Rattle builds and proofs with a perf/bugfix-only fork, translate proven Rattle programs into standalone Rust crates via both `mir2rs` and `body2rs` (reaching `wasm32`, `rust2-ffi`, and `rust2-ts`), support library verdicts without `main()`, and measure what the proofs buy.
