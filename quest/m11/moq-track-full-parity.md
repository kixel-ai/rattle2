# [L] Give the track engine all that moq-net's tracks do

## Goal

[`moq_track`](/README.md#tracks) does what `moq-net`'s `model/track` and its cache do, checked against `moq-net` itself, for one owner. A quiet track no longer keeps memory that busy ones need.

## Plan

- **Compare first.** Extend the scripts of `just parity moq_track` with what only our own cases test today: late groups and gaps, fills and their holds, warm heads, readers' records, parked encoders, and reads that stop within a group. `moq-net` prefetches a batch and counts it as read, so compare after the batch or model the difference. Two tracks that show one group stay out, as decided before.
- **Then add what is missing:**
  - timestamps on frames, and giving up on a late group by how far the media is ahead
  - subscriptions whose range, priority or budget changes, and what they add up to for the publisher
  - datagrams
  - a reader's pace and receive window, on [`moq_pace`](/rattle/moq_pace)
  - fetches that move to another route
- **Quiet tracks:** when slabs run out, copy small live edges into a shared slab and release theirs. Each `SliceRef` has one owner, so that is a copy and a release. The case in [issue 77](https://github.com/kixel-ai/rattle2/issues/77) becomes a test, and a bound on what quiet tracks hold becomes a contract.
- **Prove** as before that nothing panics, no `Owed` is lost, and the bill is the sum of what is held. Add that a subscription's change strands no reader and that a group which expires by media time wakes its readers.
- Keep crates near 1,000 lines, so split `track_parts` and the engine as they grow.
- Plant bugs for each new part. Measure with `just rs-bench moq_track` after each, since the engine's lead over `moq-net` is partly that it did less.
- `js/net`'s `track.ts` answers the same scripts where it has the same behavior. List what differs.

## Closes

- [Compare the rest of the track engine's cache with moq-net's](https://github.com/kixel-ai/rattle2/issues/73)
- [Give the track engine what is left of moq-net's model/track](https://github.com/kixel-ai/rattle2/issues/74)
- [Quiet tracks can keep every slab of the track engine](https://github.com/kixel-ai/rattle2/issues/77)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
