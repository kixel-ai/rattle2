# [M] Report SKIP and wake START when an open group ends past a range's start

## Goal

Fix the publisher range-serving bug where a subscription range starting inside an open group never learns that no group starts at the keys covered when that group later ends past the range's start: signal a bounded `holes` change in the track engine when an open group ends past its start, teach [`rattle/session_serve/src/sweep.rt`](/rattle/session_serve/src/sweep.rt) to emit `SKIP` via `span_over` and wake waiting `START` ranges, tighten the model in [`rattle/range_checks`](/rattle/range_checks), prove all contracts in AnTT, and lock in both reproducers in [`parity/wire/tests/session/ranges.rs`](/parity/wire/tests/session/ranges.rs).

Non-goals: implementing subscriber-side range asking (owned by [`ranges-asked`](/quest/m11/moq-lite-session/ranges-asked.md)) or fixing `Side::wait`'s `kio::Waiter` drop in `parity/wire` (owned by [`parity-wire-ranges-waiter`](/quest/m9/parity-wire-ranges-waiter.md)).

## Plan

Culprit PR: [PR #267](https://github.com/kixel-ai/rattle2/pull/267).

Decided 2026-12-25:
- ✅ Emit a bounded `holes.change` signal when a group ends more than one key after its start (without allocating a per-group hole run, preserving `Holes`'s bounded `RUNS_MAX` invariant), teach `name_holes` to consult `engine.span_over` for groups not delivered to this subscription and emit `SKIP` (matching `moq-net`), and answer any range waiting for `START` on the same wake (rejected: inserting every closed multi-key group into `Holes`'s `skips` set, which would contend with `RUNS_MAX`; rejected: waiting until the next group or track end to flush `SKIP`).

Implementation:

- **Signal open-group closure in the track engine ([`rattle/track_parts/src/holes.rt`](/rattle/track_parts/src/holes.rt), [`rattle/track_engine/src/engine.rt`](/rattle/track_engine/src/engine.rt), [`rattle/track_engine/src/outcome.rt`](/rattle/track_engine/src/outcome.rt)):**
  - When a group ends more than one key after its start, record a bounded `Change` on `holes` (covering `(key + 1, end - 1)` without inserting a new persistent hole entry per group) so `session_serve::Publication::heed` picks up the affected key span.
- **Emit `SKIP` and wake waiting `START` in [`rattle/session_serve`](/rattle/session_serve):**
  - In [`rattle/session_serve/src/sweep.rt`](/rattle/session_serve/src/sweep.rt) (`Publication::name_holes`) and [`rattle/session_serve/src/place.rt`](/rattle/session_serve/src/place.rt), when a key in `self.holes` falls inside `engine.span_over(track, at)` for a group that this subscription does not receive, name that covered span with `SKIP` matching `moq-net`.
  - Ensure a range waiting for its initial `START` (such as `groups(150, 1000)` when group 140 ends at 160) is answered immediately with `START` (without a group, at 160) and `SKIP` from 150 to 160, rather than stalling until a later group arrives.
- **Tighten [`rattle/range_checks`](/rattle/range_checks) and prove all crates:**
  - Update the audit model in [`rattle/range_checks/src/audit.rt`](/rattle/range_checks/src/audit.rt) (and [`rattle/range_checks/src/asked.rt`](/rattle/range_checks/src/asked.rt) if applicable) so it expects every key covered by a closed open group to be accounted for by `GROUP_END`, `DROP`, `SKIP`, or `OLD`.
  - Prove all touched Rattle crates (`track_parts`, `track_engine`, `session_serve`, `range_checks`, `moq_session`) on x86-64 Linux and refresh/upload MIR via `just mir --upload`.
- **Regression tests & verification (proven vs tested):**
  - **Proven:** `#![never_panics]`, `#![total]`, bounded `Holes` invariants, and `session_serve` / `range_checks` / `moq_session` contracts at 64-bit Rattle MIR. **Tested only:** `mir2rs` translation, `generated/moq_session` tests, and `parity/wire` differential runs against `moq-net`.
  - Add both reproducer cases from [#340](https://github.com/kixel-ai/rattle2/issues/340) (`is_timed: true`, `before: [Span(0, 100), Begin(140)]`, `ranges: [Asked::groups(150, 160)]` and `[Asked::groups(150, 1000)]`, `after: [Span(140, 160), Wait(2000), Span(200, 300), End, Fin]`) to [`parity/wire/tests/session/ranges.rs`](/parity/wire/tests/session/ranges.rs), add a deterministic closed-group `[15, 16)` / group 14 reproducer to [`generated/moq_session/tests/ranges.rs`](/generated/moq_session/tests/ranges.rs), and (if [PR #269](https://github.com/kixel-ai/rattle2/pull/269)'s `follow` test binary has landed) verify `SEED=2038770 cargo test --release -p moq_session --test follow both::readers_get_what_our_publisher_has`.
  - Run `just parity wire`, `just test moq_session`, `just rs-bench moq_session --base` (confirming no instruction regression on steady-state groups), and `just ci`.

## Closes

- [session_serve: a range that starts in an open group never hears of the keys that this group covers](https://github.com/kixel-ai/rattle2/issues/340)

## Related

- [Ask for what readers want, as it changes](/quest/m11/moq-lite-session/ranges-asked.md) - subscriber-side range asking (PR #269); coordinate if both touch `moq_session`
- [Keep kio::Waiter alive in parity/wire ranges test and prune stale exceptions](/quest/m9/parity-wire-ranges-waiter.md) - also edits `parity/wire/tests/session/ranges.rs`

## Hosts

- linux - proving `track_parts`, `track_engine`, `session_serve`, `range_checks`, and `moq_session` and uploading MIR requires Rattle on x86-64 Linux
- x86_64
