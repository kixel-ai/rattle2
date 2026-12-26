# [M] Ask for what readers want, as it changes

## Goal

Wire `session_feed` and `moq_session` so `Endpoint::{follow, unfollow, ask, track_info}` asks a peer for what readers of a track want as they come, change, and go, and settles each reader with what the peer says, while keeping manual `subscribe` supporting overlapping subscriptions on the same track.

## Plan

- **Donor branch:** Salvage the tested protocol logic, edge-case fixes, and targeted tests from [PR #269](https://github.com/kixel-ai/rattle2/pull/269) (branch `quest/m11/moq-lite-session/ranges-asked`, commit `6640f71a`), revising the bottlenecks that caused PR #269 to churn.
- **Multiple subscriptions per track (settled maintainer decision on PR #269):** `subscribe` must allow overlapping subscriptions on the same track due to replacement races, and never return `None` solely because another subscription already feeds that track. What arrives on any subscription counts for the track, and no subscription gives up a group that another still owes.
- **Crate scale and proof time:** Keep every new crate near 1,000 lines (`AGENTS.md`). PR #269's `session_feed` grew to 1,883 lines (`feed.rt` alone 1,280 lines) and `moq_session` to 9,701 lines, with `snek.sh` hitting 40–55 min runs. Split `session_feed` into small cohesive crates (e.g., per-feed state/fills vs multi-feed coordination) — or decouple manual `subscribe` on `session_tracks::Subscription` from `follow`'s `Feed` behind a thin per-track owed query if `TrackFeeds`/`Rest` is what slows proofs. Always isolate slow goals with `just check CRATE --only FN` before running full `snek.sh`.
- **Settled API and wire behavior (from PR #269):**
  - API: `Endpoint::{follow, unfollow, ask, track_info}`, `Wish`, `Since`, and `Event::Over`; `subscribe`, `update`, and `unsubscribe` keep their signatures. Offer a `Joined` start for resume.
  - Fills: batched `SUBSCRIBE` ending with `FIN` at once, retried at most once, requiring 1 bidirectional stream slot (vs 2 for a new track subscription) so 63 followed tracks never starve fills.
  - Loss settlement: `DROP` is per-subscription; `OLD` settles only readers whose max age is at most the peer's; `SKIP` is recorded permanently in the engine; `END` closes readers past it; torn groups retry after 1s and release once no subscription owes their span; frames before `TRACK_INFO` wait within bounds; pending refusals flush before connection close and clear on unfollow/re-follow.
- **Prove vs test:** Prove `#![never_panics]`, `#![total]`, stream/buffer limits, and that no group is given up while any subscription owes it. Leave "no group is asked for twice by one subscription except within a range whose ends are missing, none is given to a reader twice, and nobody who waits is forgotten" tested here (proved in [ranges-asked-proofs.md](/quest/m11/moq-lite-session/ranges-asked-proofs.md)), and state that clearly in the docs.
- **Tests and fixtures:**
  - Keep direct regression tests, two-sided `klaw` checks, and `just parity moq_session` against `moq-net`, plus Miri/ASan checks on the generated Rust.
  - Keep default `cargo test` and `klaw` model runs fast (do not run 200k+ random seeds or 140+ CPU-s model searches by default).
  - Use a single tagged `cases.txt` fixture for `moq_session` (matching `main`'s fixture cleanup) and do not run manual mutant-planting loops (`AGENTS.md`).
- **Benchmarks:** Waive the epic's zero-instruction-regression gate for this quest — accept a small (~1–5%) instruction delta on single-frame groups while staying well below `moq-net`, and do not spend iteration cycles micro-optimizing proven MIR.

## Required

- [ranges-asked-core.md](/quest/m11/moq-lite-session/ranges-asked-core.md) - engine settlement and `session_wants` range planning land first

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
