# rattle2 questline

## Goal

Find out whether functions and libraries proven in Rattle can usefully ship outside Rattle as portable Rust crates (and through [rust2](https://github.com/kixel-ai/rust2) to every target language) with measurable safety and speed wins on Kixel code.

## Plan

- **m0** was the C spike. It worked, as the [README](/README.md) shows.
- **m1** speeds up the Rattle toolchain via a perf/bugfix-only fork and builds the `Rattle -> Rust` backends (`mir2rs` on proven MIR, then `body2rs` for idiomatic Rust, `wasm32`, and `rust2-ffi`/`rust2-ts`) plus standalone library verdicts.
- **m2** builds Rattle-native sans-IO primitives (collections, `StreamSlab`, `WaitToken` poll-native concurrency) and benchmarks Rattle head-to-head against Verus, Aeneas, and `rust2-lean` on `kio`'s `SendCredit`.
- **m3** proves four real Kixel components (`moq-auth`, `moq-e2ee`, `kodecs-mpegts`, and a `kodecs-h264` kernel) as self-contained crates compiled to Rust and measured against the originals.
