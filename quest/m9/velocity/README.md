# Eliminate recurring agent token sinks and proof/CI stalls

## Goal

Cut recurring agent retry loops, merge conflicts, slow CI feedback, and proof-debugging overhead across `rattle2` (and downstream repositories consuming standalone `snek`), while catching unexercised parity branches and `wasm2lean` drift early.

## Plan

- **De-conflict hot shared files:** move per-crate documentation out of the 545 KB [`README.md`](/README.md) into per-crate `README.md` files (which travel cleanly when crates graduate), and drop the committed per-program section of [`rattle/stdlib32/catalog.txt`](/rattle/stdlib32/catalog.txt).
- **Tighten the proof and CI inner loop:** make `snek check` single-turn and searchable over the pinned stdlib, optimize `snek` and fix parallel sandbox races, keep `just mir` + CI fast and fail-fast, and rewrite the vendored skills for `rattle2`.
- **Verify early:** report unexercised parity branches before proving, and gate `wasm2lean`'s `.wasm` hashes on `mir2rs` edits without running Lean in CI.
- **Explicit non-goals (tracked elsewhere):** worktree `dev-shell-hook` auto-allow ([`kixel-ai/dotfiles#1417`](https://github.com/kixel-ai/dotfiles/issues/1417)), compound `quest review` hook injection ([`kixel-ai/quest#2450`](https://github.com/kixel-ai/quest/pull/2450)), native Rattle `snek` cutover ([`snek-native-rattle`](/quest/m12/snek-native-rattle.md)), and crate graduation ([`graduate`](/quest/m9/graduate/README.md)).
