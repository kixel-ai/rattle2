# DX, compile-time, and workflow polish

## Goal

Improve developer and CI ergonomics across `mir2rs` and `snek` (opaque `PartialEq`/`Eq` exports, `&self` methods on owned `Value` structs holding `Vec`s, emitted `mir.rs` compile-time shrinking, host-budget prover `--threads` scaling, and stale-only MIR refresh) without outranking urgent soundness/CI-burn fixes (`m9`), TCB/runner/pin-bump foundations (`m12`), web/shadow-port retirement (`m14`), backend convergence (`m21`), or off-Nix distribution (`m22`).

## Plan

- **Decided 2027-01-01 (maintainer, `/quest-plan` vision backlog audit):** ✅ move the four non-soundness `m9` DX/compile-time/workflow quests ([`mir2rs-opaque-partial-eq.md`](/quest/m23/mir2rs-opaque-partial-eq.md), [`mir2rs-shrink-and-profile-compile-time.md`](https://github.com/kixel-ai/snek/pull/966), [`scale-prover-threads-from-host-budget.md`](/quest/m23/scale-prover-threads-from-host-budget.md), [`stale-only-mir-refresh.md`](/quest/m23/stale-only-mir-refresh.md)) into `m23` so `m9` stays reserved for urgent soundness and CI-burn fixes while `m12`, `m14`, `m21`, and `m22` rank ahead of routine DX polish (rejected: leaving `m9` as a catch-all queue ahead of TCB hardening, the 526-commit `kixel-ai/rattle` pin upgrade, shadow-port evacuation, and off-Nix distribution).
