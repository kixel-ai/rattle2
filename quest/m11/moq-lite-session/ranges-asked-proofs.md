# [M] Prove bounded re-asks and no stranded readers for followed tracks

## Goal

Prove the two properties deferred from followed-track subscriptions per the maintainer decision on [PR #269](https://github.com/kixel-ai/rattle2/pull/269): no group is asked for twice by one subscription except within a range whose ends are missing (and no group is given to a reader twice), and no reader waiting for a group is forgotten.

## Plan

- **No redundant re-asks or duplicate delivery:** Keep the settled `never split` trimming and gap-joining design from [ranges-asked-core.md](/quest/m11/moq-lite-session/ranges-asked-core.md). Extend `session_wants` / `session_feed` contracts beyond single-range `Trims` to prove that across range handovers and updates within one subscription, each newly requested range starts and ends with an unaccounted-for group (so no already-accounted group is asked for again except inside a range whose ends are missing), and no group is delivered to a reader twice.
- **No stranded waiting readers:** Tie `track_engine`'s linear `Owed` to the state of every waiting reader across `session_feed` and `moq_session`, proving that every reader waiting for a group is settled once no subscription owes it or the track ends.
- **Docs:** Update the proven-vs-tested table (`README.md` or the split per-crate doc) to move both properties from tested to proven.

## Required

- [ranges-asked-feed.md](/quest/m11/moq-lite-session/ranges-asked-feed.md) - followed tracks must land before strengthening their proofs

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
