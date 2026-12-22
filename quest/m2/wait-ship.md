# [M] Generate the Wait crate via mir2rs and verify with klaw and swole

## Goal

The `mir2rs`-generated Rust crate for `Wait` passes differential Rattle interpreter tests (debug `ub_checks` and release), state-graph and temporal-liveness model checking in `klaw`, and `swole` x86-64 and ARM64 benchmarks (measuring Rattle's `Acquire`/`Release` atomic ordering cost), ending with a `Maintainer:` decision on adopting it in `moq`.

## Plan

- Compile the monomorphic `Wait` engine, bounded `Queue`, and `Tasks` core via `mir2rs` for 64-bit and `wasm32`, wrapped in a thin safe Rust API exposing `Clone + Eq + Hash` value-type tasks for `klaw::checker()`.
- Verify differential equivalence against Rattle's interpreter (debug `ub_checks` + release) and run Miri on small schedules.
- Run `klaw` state-graph and weak-fairness liveness checks (`leads_to` / `settles`) over multi-task `Wait` schedules and confirm injected wakeup/livelock bugs fail.
- Benchmark x86-64 and ARM64 (`azure-arm`) instruction and latency counts against `kio`'s current `Relaxed`-atomic channels so the real ARM cost of Rattle's `Acquire`/`Release` model is measured before adoption.
- End with a `Maintainer:` decision on adopting `Wait` in `moq` (aligning with [moq-dev/moq#13169](https://github.com/moq-dev/moq/issues/13169)).

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64

## Required

- [Prove the Wait poll-native concurrency core](/quest/m2/wait-core.md) - the Rattle crate to compile
- [Translate Rattle MIR to unsafe Rust](/quest/m1/mir2rs.md) - the MIR-to-Rust backend
