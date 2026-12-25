# [S] Make snek check single-turn and add stdlib lookup

## Goal

Eliminate multi-turn proof-debugging overhead in `just check`: print compact goal facts inline, accept comma-separated `--only` with prefix suggestions on miss, and add `snek lookup <term>` indexing the pinned Rattle/AnTT stdlib's lemmas and contracts.

Non-goals: multi-crate `snek check` dependency resolution (owned by [`snek-scale-status`](/quest/m9/snek-scale-status.md)), changing Rattle's compiler or proof semantics, or altering `just prove`'s verdict/cache guarantees.

## Plan

- **Single-turn `snek check` output ([`snek/src/report.rs`](/snek/src/report.rs)):**
  - Stop hiding goal context behind `.tmp/snek/log/*.trial.txt` when reporting trial failures: inline the compact facts (`known.*`, `now.*`, and pasteable goal signature) for the first open goals directly (full context under `--only`, bounded summary when many goals fail), while still keeping the log file path for full output.
  - Keep `snek_goals` parity tests passing if this lands before [snek-kernel-trim.md](/quest/m12/snek-kernel-trim.md) retires `snek_goals` (only the shell formatting layer in `report.rs` decides what to print).
- **Better `--only` UX ([`snek/src/main.rs`](/snek/src/main.rs), [`snek/src/report.rs`](/snek/src/report.rs)):**
  - Support comma-separated `--only a,b` in addition to repeated `--only a --only b`.
  - When `--only PREFIX` matches zero functions, print the top matching module/function prefixes from the crate's interface (and note when a wrapper crate like `kongest` delegates to `facade`), rather than exiting with a bare miss.
- **`snek lookup <query>` over pinned Rattle/AnTT stdlib:**
  - Add a fast read-only subcommand (`snek lookup <query>`, exposed via `just lookup`) that searches the pinned checkout under `~/.cache/rattle2/<commit>/src/` (following symlinks as `rg -L` does) for `.antt` `pub`/`abbrev`/`unfoldable` lemma signatures (`antt/lib`, `rattle/library/*/specs`, `rattle/logic`) and `.rt` `ensures`/`requires` contracts (`rattle/library/*/src`), returning exact `from <Module> use <Name>` import lines ready to paste.
- **Verification:**
  - Add unit/integration tests covering comma-separated `--only` + miss suggestions, inline goal facts in `report.rs`, and `snek lookup` against the pinned stdlib.

## Related

- [Sub-second snek status, O(V+E) weighted Rust scheduler, and multi-crate check](/quest/m9/snek-scale-status.md) - owns the multi-crate `snek check` dependency fix ([#273](https://github.com/kixel-ai/rattle2/issues/273))
- [Package snek as a standalone multi-repo toolchain](/quest/m9/graduate/snek-standalone.md) - downstream repos inherit the improved `snek check` and `snek lookup`
- [Trim m12 native Rattle TCB to the 6 proven kernel crates](/quest/m12/snek-kernel-trim.md) - retires `snek_goals` from the verified kernel

## Hosts

- linux - end-to-end `snek check` and pinned stdlib tests require x86-64 Linux
- x86_64
