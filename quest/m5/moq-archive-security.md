# [M] Port and prove moq-archive security core (layout, cut policy, bounded loader, index)

## Goal

Port and prove the pure sans-IO core of `moq-archive` (`layout.rs`, `producer/model.rs`, `consumer/index/model.rs`, cut policy, and bounded loader — ~1,200 LOC, keeping `object_store` async I/O in thin Rust) in native Rattle, closing the memory-unbounded and index/key-collision bug classes tracked in `moq`'s five `oss-scan` archive security quests.

## Plan

- Port `moq-archive`'s `layout.rs` key encoding/parsing, `producer/model.rs` cut/write state machine, and `consumer/index/model.rs` bounded index/hole-visibility model into a single-owner (`&mut self`) native Rattle crate (`rattle/moq_archive`).
- Prove `#![never_panics]`, `#[total]` termination on untrusted archive index/object keys, `layout.rs` key encode↔decode injectivity (no path/segment ambiguity), atomic write-order and monotone LIST-prefix invariants in `producer/model.rs`, hole-visibility invariants in `consumer/index/model.rs`, and explicit memory/entry caps closing unbounded-allocation attacks.
- Plant key-collision, unbounded-load, and write-order bugs to confirm Rattle refuses each; translate via `mir2rs` (64-bit, `wasm32`, `armv7`), verify against Rattle's interpreter and differentially against `moq`'s `rs/moq-archive` models/tests, and track upstream files in `rattle/moq.tsv`.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
