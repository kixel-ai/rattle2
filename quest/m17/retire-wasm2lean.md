# [M] Prove the four WebAssembly leaves through miropt + mir2wasm and retire wasm2lean

## Goal

Compile all four [`wasm2lean`](/wasm2lean) leaves (`varint::value`/`rest`, `kuic_wire::leaf::header`, `moq_auth::leaf::{asked, ends, due}`, `moq_wire::leaf::{group, datagram}`) plus `comb` end-to-end through verified `rattle/miropt` → `rattle/mir2wasm` with full `--covered` soundness coverage (`IsRight`), verify parity and speed against `mir2rs` wasm32, and retire `wasm2lean` so no compiled-byte Lean proofs rot on `rustc`/LLVM updates.

## Plan

- **End-to-end verified compilation:** run each of the four leaves from [`wasm2lean/leaves.sh`](/wasm2lean/leaves.sh) plus `comb` through canonical MIR → `rattle/miropt` (Passes 1–5) → `rattle/mir2wasm`, confirming `--covered` reports every exported function and all transitive callees as covered under the composed `Refines` + `IsRight` theorem. (If `moq_auth` has already graduated via [retire-moq-auth](/quest/m14/retire-moq-auth.md), read its pinned external MIR from `moq-dev/moq`.)
- **Parity & performance gate:**
  - Compare every leaf against Rattle's recorded interpreter cases (`cases.txt`, `leaf_cases.txt`, `value.txt`, `rest.txt`) in wasmtime and V8.
  - Benchmark module size and execution speed beside `mir2rs` wasm32 (`-O3` and `-Oz`) in V8/wasmtime.
  - Wire a lightweight CI / gate check ensuring `mir2wasm --covered` stays green on the four leaves whenever their MIR or `miropt`/`mir2wasm` changes (replacing `wasm2lean`'s brittle SHA-256 pins).
- **Retire `wasm2lean`:** delete [`wasm2lean`](/wasm2lean) and its `justfile` recipes (`wasm2lean`, `wasm2lean-bugs`), and update [`README.md`](/README.md#a-proof-of-compiled-bytes) and [`quest/m12/README.md`](/quest/m12/README.md) so every claim accurately states what is proven (Rattle MIR + `miropt` + `mir2wasm` down to `.wasm` bytes) vs trusted (Rattle, `mirtext`'s canonical binary emitter, `rattle/wasm/specs/Run.antt`, and the Wasm engine).

**Decisions**

- Decided 2026-12-25: ✅ replace `wasm2lean` with verified `miropt` + `mir2wasm` + canonical MIR and retire `wasm2lean` once all four leaves pass (rejected: keeping Lean proofs over LLVM output and repeatedly fixing hash/codegen drift as in `#255`; keeping `wasm2lean` on `varint` alone).

## Required

- [MIR→MIR inlining and SROA](/quest/m14/miropt/inline-and-sroa.md) - closes the speed gap to LLVM without complicating `lower.rt`'s proof
- [mir2wasm #217 constructs and floats](/quest/m17/mir2wasm-constructs-and-floats.md) - covers the constructs and floats reached by the four leaves and `comb`
- [Canonical binary MIR for mir2wasm](/quest/m17/mir2wasm-canonical-mir.md) - closes the `parse.rt` trust gap before removing Lean's byte check

## Closes

- [wasm2lean: the proofs of auth and packet no longer match what mir2rs builds](https://github.com/kixel-ai/rattle2/issues/255)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
