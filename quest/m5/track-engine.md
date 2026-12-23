# [M] Show one group in two tracks of the track engine

## Goal

[The track engine](/README.md#tracks) shows one group in several tracks, also of different sessions, without a copy. Each session pays for what it shows, no reader is stranded or gets a deadline from another track, and evictions are those of `moq-net` where it shares groups.

## Plan

- A first version was taken out of https://github.com/kixel-ai/rattle2/pull/65, in which reviews kept finding bugs in it. A group had one bill, for the session of its first track, while several tracks could have it as their live edge. So a session could pay for a live edge that it couldn't shed, or shed one that another paid for.
- First settle who pays. Either each session that shows a group has a bill for it in the `Ledger`, or only tracks of one session share, or the bill moves on when the track that pays lets go or moves on.
- Whether a group is the live edge, when a later one landed, its floor and its pins belong to a track and a group together, and not to the group.
- Compare it with `moq-net` in `just track`, with sharing in both scripts, and plant a bug for each rule.

## Waiting

- Maintainer: Should the engine show one group in two tracks at all? Nothing in this repository uses it, and neither [an engine for each worker](/quest/m5/per-worker-engines-spike.md) nor [the comparison with `moq-net`](/quest/m6/track-engine-perf-battle.md) asks for it.
  - Drop this quest (Recommended) - it can be planned again once something needs it
  - Build it now - a relay that offers a broadcast under two names would then keep one copy

## Closes

- https://github.com/kixel-ai/rattle2/issues/35

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
