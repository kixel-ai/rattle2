# [S] Report parity branch coverage before proving

## Goal

Surface unexercised branches in `just parity` before agents spend turns proving buggy state machines by adding a report-only LLVM branch-coverage summary listing 0-hit functions and uncovered regions in the ported crate.

Non-goals: enforcing an arbitrary coverage percentage threshold in `just parity`, or touching `wasm2lean` (deleted by [`delete-wasm2lean`](/quest/m12/delete-wasm2lean.md)).

## Plan

- **Report-only branch coverage in `just parity` ([`snek/src/oracle.rs`](/snek/src/oracle.rs), [`justfile`](/justfile)):**
  - Add a `--coverage` mode (or lightweight post-run summary) to `just parity` that compiles the generated Rust crate with `-C instrument-coverage` / `llvm-cov` and prints any **0-hit functions or uncovered regions** in the ported crate's translated code.
  - Keep it strictly report-only calibration (no hard percentage gate); verify on at least one existing parity crate (`moq_wire` or `moq_track`) that a deliberately unreachable branch or unhit state arm is clearly reported.
  - Document the workflow step in [`rattle/GUIDE.md`](/rattle/GUIDE.md) beside the existing "check that random input reaches new code" note.
