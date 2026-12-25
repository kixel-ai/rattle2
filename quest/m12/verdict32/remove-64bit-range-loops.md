# [XS] Remove 64-bit Step::greatest loops from moq_wire, moq_model, and moq_session

## Goal

Eliminate the single 64-bit-only `core` dependency (`core::iter::step::integers::impl-Step-for-usize::greatest`) from [`rattle/moq_wire`](/rattle/moq_wire), [`rattle/moq_model`](/rattle/moq_model), and [`rattle/moq_session`](/rattle/moq_session) so all three reach zero 64-bit-only functions in [`rattle/stdlib32/catalog.txt`](/rattle/stdlib32/catalog.txt) and qualify for 32-bit verdicts.

## Plan

Decided 2026-12-24: ✅ rewrite the 4 `RangeInclusive<usize>` loops that pull in `Step::greatest` so `moq_wire`, `moq_model`, and `moq_session` join the 49 already-clean crates at zero 64-bit-only functions (rejected: leaving those crates stuck on checked 32-bit arithmetic).

- Replace `usize` inclusive-range loops (`0..=n`, which desugar through `Step::greatest` → `usize::MAX` 64-bit literal) with exclusive ranges (`0..n + 1` or a `while` loop) while preserving identical semantics and proofs:
  - [`rattle/moq_wire/src/ledger.rt`](/rattle/moq_wire/src/ledger.rt) (lines 55, 64: `for _ in 0..=ledger.len()`).
  - [`rattle/moq_model/src/facade.rt`](/rattle/moq_model/src/facade.rt) (line 304: `for _ in 0..=self.map.len()`, plus line 35 if `usize`).
  - [`rattle/moq_session/src/frames.rt`](/rattle/moq_session/src/frames.rt) (line 190: `'chunks: for _ in 0..=SIZE_MAX`) and [`rattle/session_tracks/src/publish.rt`](/rattle/session_tracks/src/publish.rt) (line 313: `'runs: for _ in 0..=RUNS_MAX`), plus any other `Step::greatest` call site `reach.py` reports in those three programs.
- Re-prove and upload updated MIR (`just mir` + `just upload`) for affected programs.
- Run `just stdlib32-programs moq_wire moq_model moq_session` and verify [`rattle/stdlib32/catalog.txt`](/rattle/stdlib32/catalog.txt) reports `0 only for 64 bits` for all three (52/56 translated programs clean).
- Run `just ci` to confirm parity, proofs, and catalog checks pass.

## Related

- [Zero-patch AnTT 32-bit verdict linker](/quest/m12/verdict32/linker.md) - produces 32-bit verdicts for clean crates
- [Unlock per-crate unchecked 32-bit arithmetic in mir2rs](/quest/m12/verdict32/mir2rs-unchecked-32bit.md) - reclaims ~1/6 of `moq_wire` wasm32 size once verified

## Hosts

- linux - re-proving Rattle crates requires x86-64 Linux
- x86_64
