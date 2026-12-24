# [L] Port moq-lite's announcements as proven steps on the route layer

## Goal

`moq-lite` publisher and subscriber announcements (`AnnounceServe`, `AnnounceRun`, `routed`, `Announced`, `AnnouncePrefix`, `SourceServe`, `TracksRecv`, `route_stream`) run as proven sans-IO `&mut self` steps on top of `rattle/kixel_node`, `rattle/moq_lite`, and `rattle/session_parts`, and interoperate both ways with `moq-net`.

## Plan

- Split into ~3 crates of under 1,000 lines each on `rattle/kixel_node`, `rattle/moq_lite`, and `rattle/session_parts`, modelling one stream per announcement interest with explicit states, pending owed notifications, and memory bounds. `rattle/session_parts` and the stream table are those of [the first path of a session](/README.md#sessions).
- **Prove** `#![never_panics]`, `#[total]`, bounded buffering per interest, protocol-legal message ordering, and single finish/reset per stream.
- **Check** two endpoints in a `klaw` model and run bidirectional in-memory interop tests against `moq-net`'s `lite` announcements across debug, release, ASan, and Miri.

## Closes

- [Port moq-lite's announcements as proven steps on the route layer](https://github.com/kixel-ai/rattle2/issues/107)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
