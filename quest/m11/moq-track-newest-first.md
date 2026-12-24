# [M] Read a track's newest group first, over several ranges

## Goal

A reader of the [track engine](/README.md#tracks) gets what `moq-net`'s `track::Subscriber` gets: any number of ranges by time, their groups newest first unless a range asks for them in order, and a group that two ranges have only once. A group that is missing in between holds nothing up.

## Plan

- **In the engine**, one query: the newest group of a run that this reader hasn't had. `track_engine` is large already, so nothing else goes there. Its contract says that the group is there, is in the run, wasn't given before, and that no newer one is still to be given.
- **Above it**, a crate for one subscription: it holds the ranges, finds the first and last group of each by time, picks the next group, and opens a reader for it, as [`session_tracks`](/rattle/session_tracks) does today. `Engine::ask` and `demand` already add such ranges and orders up for the publisher, so call them with the same ranges.
- Port the order from `poll_recv_group` and the ranges from `track::Subscriber`, at the commit that `moq_track` is pinned to.
- **Prove**, besides `#![never_panics]` and `#![total]`: each group is given at most once for a subscription, also while its ranges change. Each group that is there and in a range is given or was dropped by the engine before its turn. In a range that asks for order, keys only go up.
- **Compare** with `moq-net` in `just parity`: random groups that come late, end, fail and expire, under ranges that overlap, change and end, in both orders. Compare what is given, in which order, and who is woken.
- **Plant** a group that two ranges get twice, a wait for a missing group, and a range that starts one group late. See each caught.
- Then `session_tracks` uses it in place of its own search, if it gets shorter.

## Required

- [What sessions need](/quest/m11/moq-track-session-api.md) - adds the newest group at or before a time

## Closes

- [Let readers of the track engine take the newest group first, and several ranges](https://github.com/kixel-ai/rattle2/issues/206)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
