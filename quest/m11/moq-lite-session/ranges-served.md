# [L] Serve any ranges, which change

## Goal

A peer may ask `moq_session` for any number of ranges of a track, and add, remove and retune them. It gets each group once, by the most urgent range that still wants it, and a word on each group that it doesn't get. Today a second range is refused.

## Plan

- One or two crates take the place of `session_tracks`' `Publication`, on [`track_subscriber`](/rattle/track_subscriber), which finds and orders the groups. The messages are in `moq_lite`, with `LiveRanges` for the edits.
- **Answers:** each range gets one START, which no update resolves again, and the track one END. After the peer's FIN the rest is still served, so SUBSCRIBE with a FIN is a request of one round trip.
- **Order:** a group goes out at the highest priority of the ranges that want it, in that one's order. That holds for groups under way too, after an update and once a live join's max age is over. Today an update only reaches later groups.
- **Age:** only what live joins alone want gets too old, by the largest max age among them. What a history range wants never does.
- **Losses:** each group in a range gets a stream, is covered by a GROUP_END, or is named once, in DROP, SKIP or OLD by its cause. None is named before the first START. A slice ends with a FIN and no GROUP_END.
- **Too many gaps:** `moq-net` ends a subscription with more than 4,096 open gaps, with an error that allows another one ([13354](https://github.com/moq-dev/moq/pull/13354)). `moq_record` does the same, but `track_engine` closes the oldest gap and `track_subscriber` folds its lowest, and neither says so. Have one record of gaps, and lose no group without a name.
- **Wanted Start** goes to the application, which makes a new group if the track's refresh allows it.
- **Limits:** the ranges and their bytes for each session. A peer that wants more hears NOT_SUPPORTED on that stream, and what the draft calls a violation closes the session.
- **Prove** besides, for any ranges and edits: no group gets two streams, none is named twice, and each that was passed got a stream, a cover or a name.
- **Plant** a group that two ranges get twice, a loss without a name, a history group that gets too old, and an update that resolves a range again.

## Required

- [Share the stream table of both sessions](/quest/m11/moq-lite-session/stream-table.md) - its streams are in there

## Related

- [Ask for what readers want](/quest/m11/moq-lite-session/ranges-asked.md) - the other side. Whichever lands second runs both against each other

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
