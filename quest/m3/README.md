# mir2rs upgrades, kongest optimization, Stage 3–4 MoQ ports, and kuic/moq-auth trials

## Goal

Keep native Rattle + `mir2rs` as MoQ's target source language for sans-IO, single-owner (`&mut self`) crates, upgrade `mir2rs` codegen, 32-bit/`armv7` support, and safe Rust boundary crossings, optimize and re-evaluate `kongest`, port and prove Stages 3–4 of [`rattle/PORTING.md`](/rattle/PORTING.md), and run empirical Rattle porting trials on `kuic` and `moq-auth`.

## Plan

- **Architecture:** Keep all OS/async runtimes in Rust (`moq-tokio` and Linux `io_uring` `moq-uring`), keep native Rattle crates sans-IO and single-owner (`&mut self`) wherever possible (lock-free for `moq-uring` and `wasm32`), and ride `moq`'s existing `0.23` `rust2-ffi` (`ffi-exporter`) and `rust2-wasm` (`wasm32-wasip1`, zero `wasm-bindgen`) layers for Kotlin/Swift/Python/Go/C++/C and JS/Wasm rather than building separate FFI or Wasm layers in `rattle2`.
- **Deferral:** Stage 5 (`moq-model-state`) is deferred until Stages 3–4 validate the single-owner slab/data architecture and `mir2rs` boundary upgrades.
