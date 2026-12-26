# [M] Port IETF moq-transport standalone and joining FETCH

## Goal

Port `moq-transport`'s standalone and joining `FETCH` state machines (object stream framing, range slicing, cancel/error cleanup, and seamless join handoff with `SUBSCRIBE`) into modular single-owner sans-IO Rattle crates (`<= 1,000` LOC each) wired into [`rattle/moq_ietf_session`](/rattle/moq_ietf_session), proven panic-free, total, and bounded.

## Plan

- Build `ietf_fetch` (split into `<= 1,000`-LOC crates for sender/receiver if needed) on top of `subscribe-and-datagrams` and `track_engine`.
- Prove `#![never_panics]`, `#![total]`, bounded in-flight fetch buffers and concurrent fetch limits, monotonic object delivery within requested `(group, object)` bounds, clean linear stream termination on cancel, and `progress` contracts.
- Verify with two-endpoint `klaw` schedules (cancels mid-fetch, joining live subscriptions across group boundaries, missing/evicted ranges) and bidirectional interop against `moq-net`'s IETF driver (debug, release, ASan, Miri).
- **Trust base:** Rattle proves 64-bit MIR only; `mir2rs` and interop tests are tested only. Run `just mir --upload` and `just ci`.

## Required

- [Port IETF moq-transport full SUBSCRIBE, TRACK_STATUS, late subgroups, and datagrams](/quest/m11/moq-ietf-session/subscribe-and-datagrams.md) - joining `FETCH` attaches to an active IETF subscription

## Hosts

- linux - proving the new Rattle crates and uploading MIR requires `x86_64` Linux
- x86_64
