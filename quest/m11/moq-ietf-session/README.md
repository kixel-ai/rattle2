# Complete moq-transport (IETF) session drivers

## Goal

Extend [`rattle/moq_ietf_session`](/rattle/moq_ietf_session) beyond its single happy path (~2.6k LOC) to cover the remaining sans-IO `moq-transport` session drivers from [rattle/PORTING.md#6-session-drivers](/rattle/PORTING.md#6-session-drivers) (~10k LOC): setup and request updates, namespaces and `PUBLISH`, full `SUBSCRIBE`/`TRACK_STATUS`/late subgroups/datagrams, and standalone/joining `FETCH`, all proven `#![never_panics]` and `#![total]` with explicit peer memory bounds and tested in both directions against `moq-net`.

## Plan

- Split into small single-owner sans-IO crates (<= ~1,000 LOC each) sharing `session_parts`, `session_streams`, `track_engine`, `track_subscriber`, and `track_datagrams`, following the proven pattern from [The rest of a moq-lite session](/quest/m11/moq-lite-session/README.md).
- Pin against `moq`'s `main` when each child quest starts, prove `#![never_panics]`, `#![total]`, bounded buffering, and `progress` ("nothing left to write means nothing owed"), and test two endpoints in `klaw` plus live interoperability in both directions with `moq-net` (debug, release, ASan, Miri).
- **Trust base:** Rattle proves 64-bit MIR only; `mir2rs`, `klaw` simulations, and `moq-net` interop tests are tested only.
