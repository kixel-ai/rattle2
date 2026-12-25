# [S] Actionable snek proof-goal and ledger failure diagnostics

## Goal

Replace opaque `snek` proof-goal truncation, prose string-patching, and silent ledger rejections with actionable diagnostics so coding agents and humans can resolve open proof obligations and plan/ledger mistakes in one turn.

Non-goals: moving `snek`'s proof kernel to native Rattle (owned by [`snek-native-rattle.md`](/quest/m12/snek-native-rattle.md)), changing Rattle's proof cache keys, or modifying Rattle/AnTT itself.

## Plan

Decided 2026-12-25:
- ✅ Return a typed `LedgerRejection` from `rests_on_proofs` / `settle()` and verify `snek/src/ledger.rs`'s `OPTIONS`/`ASSUMING` against [`rattle/snek_ledger/src/command.rt`](/rattle/snek_ledger/src/command.rt) in a unit test (rejected: keeping `"FAILED, as its steps don't show it"` and the hand-maintained mirror comment).
- ✅ Keep default `BROAD` `snek check` output compact while appending a per-function open-goal summary and a ready-to-run `just check CRATE --only ...` command whenever `room.goals` hides hypotheses, and synthesize AnTT goal stubs directly from parsed `Goal` fields rather than string-replacing Rattle's prose (rejected: dumping unbounded raw Rattle logs by default).

Implementation:

- **Typed ledger rejections and flag-list parity ([`snek/src/ledger.rs`](/snek/src/ledger.rs), [`snek/src/report.rs`](/snek/src/report.rs)):**
  - Replace the `bool` return of `rests_on_proofs` and `standing.unwrap_or(Standing::Failed { steps: [], blocked: [] })` with a `Result<(), LedgerRejection>` (covering: unclosed step input dependency, unknown CLI flag not in `OPTIONS`/`ASSUMING` naming the exact step and flag, non-empty `kept` directory, missing `Bodies` or `Typing`/`Verdict` step for a crate, missing claimed `mir`/`axioms` output, or empty `aim.needs`).
  - Render the exact `LedgerRejection` reason in [`snek/src/report.rs`](/snek/src/report.rs) instead of `"FAILED, as its steps don't show it"`.
  - Add a unit test in `snek/src/ledger.rs` parsing [`rattle/snek_ledger/src/command.rt`](/rattle/snek_ledger/src/command.rt) (via `CARGO_MANIFEST_DIR`, adding zero runtime dependencies to standalone `snek`) and asserting exact set equality with `OPTIONS` and `ASSUMING` so the two lists cannot drift silently.
- **Actionable `BROAD` goal summary and structured stub synthesis ([`snek/src/report.rs`](/snek/src/report.rs), [`snek/src/goals.rs`](/snek/src/goals.rs)):**
  - Whenever `BROAD` mode truncates facts (`room.goals` exhausted), list the affected functions with open-goal counts and print a copy-pasteable `just check <crate> --only fn1,fn2` command alongside the log hint.
  - Replace `answers()`'s `line.replace(&name(model), &name(goal))` prose substitution in [`snek/src/report.rs`](/snek/src/report.rs) with structured rendering from the parsed `Problem`/`Goal` fields (falling back cleanly to raw Rattle advice only for unrecognized goal forms).
- **Clear step-failure provenance ([`snek/src/main.rs`](/snek/src/main.rs), [`snek/src/sandbox.rs`](/snek/src/sandbox.rs)):**
  - When a sandboxed step exits nonzero without matching parsed `error:` lines, report the step name, exit status, and exact sandbox command alongside any captured stderr/stdout rather than `"it failed and printed nothing"`.
- **Proven vs tested & verification:**
  - **Proven:** only input Rattle MIR and `rattle/snek_ledger`'s own MIR (unchanged here). **Tested only:** Rust `snek` reporting, ledger rejection variants, flag parity test, and step-failure formatting.
  - Add unit tests covering each `LedgerRejection` variant, `OPTIONS`/`ASSUMING` parity with `rattle/snek_ledger/src/command.rt`, `BROAD` multi-function open-goal summaries with `--only` guidance, structured AnTT stub generation, and nonzero empty-output step failures.
  - Run `cargo test -p snek` and relevant `just ci` checks.

## Related

- [Sub-second snek status, O(V+E) weighted Rust scheduler, and multi-crate check](/quest/m9/snek-scale-status.md) - also touches `snek/src/ledger.rs` and `snek/src/main.rs`
- [Move snek's proof kernel to a native Rattle runner](/quest/m12/snek-native-rattle.md) - runs the proven `snek_ledger` kernel alongside `snek`'s Rust reporter

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
