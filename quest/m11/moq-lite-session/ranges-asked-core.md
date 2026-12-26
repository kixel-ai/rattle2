# [M] Engine settlement and range planning for asked tracks

## Goal

Add engine-side reader settlement (`track_parts`, `track_engine`) and proven range-planning/coverage (`session_parts`, `session_wants`), landing the shared `track_engine` hub changes and downstream MIR refreshes once ahead of the session feed wiring.

## Plan

- **Donor branch:** Salvage and adapt directly from [PR #269](https://github.com/kixel-ai/rattle2/pull/269) (branch `quest/m11/moq-lite-session/ranges-asked`, commit `6640f71a`) rather than redesigning from scratch.
- **`track_parts` and `track_engine`:** Extract the timeline/tail additions and `answers.rt` / `asks.rt` / `read.rt` settlement state (`Since`, `SKIP` recorded permanently, `OLD` settling only readers whose max age is at most the peer's, `END` closing readers past it, `reopen_tail`, and `is_sure` live-start gating so a live reader waits for `START` even when older groups are cached and retuning priority/end preserves position without reopening evicted history).
- **`session_parts` and `session_wants`:** Extract `cover.rt` / `timers.rt` proofs and the `session_wants` crate (`asked.rt`, `fit.rt`, `range.rt`, specs and `Covers`/`Invariants` proofs):
  - `Asked` tracks active ranges, what is covered, and what is still owed.
  - A new range is trimmed at both ends by what came, never split; one that stays keeps its Range ID.
  - Too many ranges for one message are joined across the narrowest gap (`fit`).
  - Keep `session_wants` near 1,000 source lines.
- **Prove:** `#![never_panics]`, `#![total]`, `Trims` (a trimmed range drops only accounted-for groups and starts/ends with one that isn't), `Asked` coverage across `open`, `edit`, and `fit`, and `owes` accuracy.
- **Downstream MIR:** Refresh MIR once for all affected programs (`moq_origin`, `moq_track`, `moq_ietf_session`, `moq_session`, `native_relay/shard`, `sessions_c`) so later feed/session PRs don't keep invalidating `track_engine`'s other consumers.
- **Tests:** Focused unit and edge-case tests for `track_engine` settlement and `session_wants` planning/trimming/fitting (keep default test runs fast; no multi-minute fuzz or `klaw` suites in this PR).

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
