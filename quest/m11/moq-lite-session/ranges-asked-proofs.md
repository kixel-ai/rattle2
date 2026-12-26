# [M] Prove no duplicate asks and no stranded readers for followed tracks

## Goal

Prove the two properties deferred from followed-track subscriptions per the maintainer decision on [PR #269](https://github.com/kixel-ai/rattle2/pull/269): no group is asked for twice in one subscription, and no reader waiting for a group is forgotten.

## Plan

- **No duplicate asks in one subscription:** Extend `session_wants` / `session_feed` contracts beyond `Trims` at range ends so that across range handovers, updates, and joins within one subscription, no group already requested on that subscription is requested a second time.
- **No stranded waiting readers:** Tie `track_engine`'s linear `Owed` to the state of every waiting reader across `session_feed` and `moq_session`, proving that every reader waiting for a group is settled once no subscription owes it or the track ends.
- **Docs:** Update the proven-vs-tested table (`README.md` or the split per-crate doc) to move both properties from tested to proven.

## Required

- [ranges-asked-feed.md](/quest/m11/moq-lite-session/ranges-asked-feed.md) - followed tracks must land before strengthening their proofs

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
