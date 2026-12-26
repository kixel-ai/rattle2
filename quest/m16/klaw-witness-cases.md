# [S] Lock klaw witness traces into mir/cases.txt

## Goal

Add a deterministic exporter from `klaw` `.cover` / `.cover_quiet` witness traces (and counterexample traces) in existing Rust `klaw` models (`moq_relay`, `moq_session`, `moq_ietf_session`, `qmux`, `kuic_connection`) into each crate's `rattle/<crate>/mir/cases.txt` format (`FUNCTION HEX_INPUT`), so Rattle's interpreter, `mir2rs`, `mir2llvm`, and `mir2wasmgc` all differentially check the exact corner-case interleavings `klaw` finds without hand-transcribing byte scripts.

Non-goals: writing a custom spec-to-`.rt` DSL or code generator, replacing random/oracle fuzz cases in `mir/cases.txt`, or adding `klaw` as a runtime dependency of `snek`.

## Plan

Decided 2026-12-26 (maintainer, `/quest-plan`): ✅ skip a custom spec-to-`.rt`/`.antt` codegen DSL and instead ship this unblocked `[S]` witness-to-`mir/cases.txt` exporter ahead of [native-Rattle `klaw` models](/quest/m16/native-klaw-models.md) (rejected: adding a second spec language to maintain; skipping witness locking).

- **1. Shared witness-case writer (`record` / `snek::cases`):**
  - Reuse [`snek/src/cases.rs`](/snek/src/cases.rs)'s `Case` line format (`FUNCTION HEX_INPUT [ANSWER] [oracle] [miri]`) so exported witness scripts merge deduplicated and sorted into `rattle/<crate>/mir/cases.txt` without clobbering existing `oracle` answers or `miri` tags, ready for `just mir` to fill interpreter answers.
  - Provide a small `dev`-test helper (in [`record`](/record/src/lib.rs) or a test support module) that accepts `(function_name, Vec<u8>)` pairs emitted by a per-model `&klaw::Trace<M>` → byte-script encoder (`fn(&Trace<M>) -> Vec<u8>` over `trace.events`, since `klaw::Report::witness` returns `Option<&Trace<M>>`) and either checks that every witness script is already present in `mir/cases.txt` (default CI mode, failing loudly on drift) or merges missing ones when an explicit update env var (e.g. `UPDATE_KLAW_CASES=1`) is set.
- **2. Wire the first two model families end-to-end (`moq_relay` and `moq_session`):**
  - [`generated/moq_relay/tests/handoff.rs`](/generated/moq_relay/tests/handoff.rs): encode the `klaw` handoff witnesses (`Old` and `New` event traces from `giver`/`taker` schedules) into the byte-script format read by [`rattle/moq_relay/src/givers.rt`](/rattle/moq_relay/src/givers.rt) and [`takers.rt`](/rattle/moq_relay/src/takers.rt) (`giver_cases` / `taker_cases`).
  - [`generated/moq_session/tests/model/mod.rs`](/generated/moq_session/tests/model/mod.rs): encode representative `.cover` / `.cover_quiet` witnesses into [`rattle/moq_session/src/cases.rt`](/rattle/moq_session/src/cases.rt) scripts (`pair_cases` / `peer_cases`), and document the same helper pattern for `moq_ietf_session`, `qmux`, and `kuic_connection` where a matching interpreted script entrypoint exists.
  - Keep exported witness counts small and bounded (only named `.cover*` witnesses and regression traces, never Cartesian sweeps) so `mir/cases.txt` and interpreter runtime stay tight.
- **3. Proof & verification boundary:**
  - State clearly in the PR and docs that locking `klaw` witnesses into `mir/cases.txt` **tests** translator parity (`mir2rs`, `mir2llvm`, `mir2wasmgc`) against Rattle's interpreter on `klaw`-discovered schedules; Rattle's proof still covers 64-bit MIR only, and `klaw` covers bounded finite spaces only.
  - Run `just mir moq_relay moq_session` (updating interpreter answers and uploading MIR), verify `just ci` passes, and verify deleting one witness line from `mir/cases.txt` fails the drift test loudly.

## Related

- [Adopt bounded klaw 0.7 optimizations across wait and generated model tests](/quest/m9/adopt-klaw-0-7-cleanup.md) - folds `.find()` witnesses into single-pass `.cover()` / `.cover_quiet()` reports on `moq_relay`, `moq_ietf_session`, and `qmux`
- [Pin external native-Rattle klaw and port relay/native harnesses](/quest/m16/native-klaw-models.md) - runs `klaw` directly inside native Rattle once `kixel-ai/klaw#156` lands

## Hosts

- linux - re-running Rattle's interpreter and `just mir` requires x86-64 Linux
- x86_64
