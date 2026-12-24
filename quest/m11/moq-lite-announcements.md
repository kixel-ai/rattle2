# [M] Tell a peer which tracks a broadcast has, and hear it from one

## Goal

A `moq-lite` session of [`moq_session`](/README.md#sessions) answers TRACKS for the broadcasts that it announces, and asks a peer for them, as proven sans-IO `&mut self` steps that interoperate both ways with `moq-net`'s `TracksServe` and `TracksRecv`. [Announcements](/README.md#sessions), the rest of the issue below, are done. This quest's advisor ruled that the two are split, as each is a protocol of its own on streams of its own: see the decisions in https://github.com/kixel-ai/rattle2/pull/151.

## Plan

- One crate of under 1,000 lines on `rattle/session_parts`, with the messages of `rattle/moq_lite/src/tracks.rt`, and one stream in both directions for each listing (`ControlType::Tracks`, 8) in `rattle/moq_session`'s table.
- **The publisher** says the tracks that there are, SYNCED, and then each change, until the broadcast ends. Changes that a slow peer never read collapse. A newer listing of the same broadcast replaces the older one. The application gives what a track says of itself, which `rattle/moq_session/src/hear.rt` now makes up, and offers a track under its broadcast's identity, so that a listing or a SUBSCRIBE that names one can be answered.
- **The subscriber** refuses a track that is listed twice, one that goes without having been there, and a second SYNCED. TRACKS_INCOMPLETE comes only between peers whose SETUPs both allow it. How many tracks a peer may list, and the bytes of their names, have a limit.
- Datagram tracks are listed like others. The session can't send datagrams yet.
- **Prove** `#![never_panics]`, `#[total]`, those limits, that SYNCED comes once and nothing follows the end, and, as in `session_routes`, that nothing is owed when there is nothing to write.
- **Check** two endpoints in `generated/moq_session/tests/model.rs`, random scripts, and talks with `moq-net` in `parity/wire/tests`, across debug, release, ASan and Miri.

## Closes

- [Port moq-lite's announcements as proven steps on the route layer](https://github.com/kixel-ai/rattle2/issues/107)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
