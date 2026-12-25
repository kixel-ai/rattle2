# [M] Make snek check single-turn and add stdlib lookup

## Goal

Eliminate multi-turn proof-debugging overhead in `just check`: print compact goal facts inline, fix multi-crate `snek check` dropping crate dependencies, accept comma-separated `--only` with prefix suggestions on miss, and add `snek lookup <term>` indexing the pinned Rattle/AnTT stdlib's lemmas and contracts.

Non-goals: changing Rattle's compiler or proof semantics, or altering `just prove`'s verdict/cache guarantees.

## Plan

- **Single-turn `snek check` output ([`snek/src/report.rs`](/snek/src/report.rs)):**
  - Stop hiding goal context behind `.tmp/snek/log/*.trial.txt` when reporting trial failures: inline the compact facts (`known.*`, `now.*`, and pasteable goal signature) for the first open goals directly (full context under `--only`, bounded summary when many goals fail), while still keeping the log file path for full output.
  - Keep `snek_goals` parity tests passing (only the shell formatting layer in `report.rs` decides what to print).
- **Multi-crate `snek check` and `--only` UX ([`snek/src/main.rs`](/snek/src/main.rs), [`snek/src/plan.rs`](/snek/src/plan.rs)):**
  - Fix [`#273`](https://github.com/kixel-ai/rattle2/issues/273): when multiple crates with `snek.toml` are passed to `snek check` (e.g., `just check rattle/session_lists rattle/moq_session`), resolve each crate's own `snek.toml` dependency chain independently instead of treating positional arguments as a manual bare chain; keep manual chain order only for crates without `snek.toml` (or an explicit `--chain` flag).
  - Support comma-separated `--only a,b` in addition to repeated `--only a --only b`.
  - When `--only PREFIX` matches zero functions, print the top matching module/function prefixes from the crate's interface (and note when a wrapper crate like `kongest` delegates to `facade`), rather than exiting with a bare miss.
- **`snek lookup <query>` over pinned Rattle/AnTT stdlib:**
  - Add a fast read-only subcommand (`snek lookup <query>`, exposed via `just lookup`) that searches the pinned checkout under `~/.cache/rattle2/<commit>/src/` (following symlinks as `rg -L` does) for `.antt` `pub`/`abbrev`/`unfoldable` lemma signatures (`antt/lib`, `rattle/library/*/specs`, `rattle/logic`) and `.rt` `ensures`/`requires` contracts (`rattle/library/*/src`), returning exact `from <Module> use <Name>` import lines ready to paste.
- **Verification:**
  - Add unit/integration tests covering multi-crate `snek check` with overlapping dependencies, comma-separated `--only` + miss suggestions, inline goal facts in `report.rs`, and `snek lookup` against the pinned stdlib.

## Closes

- [snek check: a crate loses its dependencies if a program on it is given too](https://github.com/kixel-ai/rattle2/issues/273)

## Related

- [Package snek as a standalone multi-repo toolchain](/quest/m9/graduate/snek-standalone.md) - downstream repos inherit the improved `snek check` and `snek lookup`
- [Move snek's core to a native Rattle binary](/quest/m12/snek-native-rattle.md) - keep `snek_goals` and `snek_maker` parity tests in sync

## Hosts

- linux - end-to-end `snek check` and pinned stdlib tests require x86-64 Linux
- x86_64
