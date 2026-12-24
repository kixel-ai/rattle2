# mir2rs upgrades, kongest optimization, Stage 3–4 MoQ ports, and kuic/moq-auth trials

## Goal

Keep native Rattle + `mir2rs` as MoQ's target source language for sans-IO, single-owner (`&mut self`) crates, upgrade `mir2rs` codegen, 32-bit/`armv7` support, and safe Rust boundary crossings, optimize and re-evaluate `kongest`, port and prove Stages 3–4 of [`rattle/PORTING.md`](/rattle/PORTING.md), and run empirical Rattle porting trials on `kuic` and `moq-auth`.

## Plan

- **Architecture:** Keep all OS/async runtimes in Rust (`moq-tokio` and Linux `io_uring` `moq-uring`), keep native Rattle crates sans-IO and single-owner (`&mut self`) wherever possible (lock-free for `moq-uring` and `wasm32`), and leave other languages to [`snek ffi`](/quest/m13/README.md) and [`snek js`](/quest/m14/README.md).
- **Deferral:** Stage 5 (`moq-model-state`) waits for Stage 4. Its start, the single-owner [track engine](/README.md#tracks), is done.
