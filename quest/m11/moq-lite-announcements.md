# [L] Port moq-lite's announcements as proven steps on the route layer

## Goal

`moq-lite` publisher and subscriber announcements (`AnnounceServe`, `AnnounceRun`, `routed`, `Announced`, `AnnouncePrefix`, `SourceServe`, `TracksRecv`, `route_stream`) run as proven sans-IO `&mut self` steps on top of `rattle/kixel_node`, `rattle/moq_lite`, and `rattle/session_parts`, and interoperate both ways with `moq-net`.

## Plan

- Split into ~3 crates of under 1,000 lines each on `rattle/kixel_node`, `rattle/moq_lite`, and `rattle/session_parts`, modelling one stream per announcement interest with explicit states, pending owed notifications, and memory bounds. (Contingent on [the lite session spike](/quest/m11/moq-sessions-sansio-spike.md) landing `rattle/session_parts` and recommending native Rattle session drivers; if the spike keeps drivers in Rust, close this quest.)
- **Prove** `#![never_panics]`, `#[total]`, bounded buffering per interest, protocol-legal message ordering, and single finish/reset per stream.
- **Check** two endpoints in a `klaw` model and run bidirectional in-memory interop tests against `moq-net`'s `lite` announcements across debug, release, ASan, and Miri.

## Required

- [Spike moq-lite's session as a proven state machine](/quest/m11/moq-sessions-sansio-spike.md) - supplies `rattle/session_parts` and the session stream table

## Closes

- [Port moq-lite's announcements as proven steps on the route layer](https://github.com/kixel-ai/rattle2/issues/107)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
