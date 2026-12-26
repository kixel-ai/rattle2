# [M] Port IETF moq-transport full SUBSCRIBE, TRACK_STATUS, late subgroups, and datagrams

## Goal

Extend [`rattle/moq_ietf_session`](/rattle/moq_ietf_session) and [`rattle/ietf_tracks`](/rattle/ietf_tracks) with full `SUBSCRIBE` / `SUBSCRIBE_OK` / `SUBSCRIBE_DONE`, `TRACK_STATUS`, track aliases, group timestamps, late-starting subgroups, and IETF datagrams over `track_subscriber` and `track_datagrams`, proven panic-free, total, and bounded.

## Plan

- Split additions into `<= 1,000`-LOC crates (`ietf_subscribe`, `ietf_datagrams`, plus targeted extensions in `ietf_tracks` and `moq_ietf_session`) on top of `setup-and-requests`, `track_subscriber`, and `track_datagrams`.
- Prove `#![never_panics]`, `#![total]`, bounded alias/subgroup/datagram tables, bounded waiting groups before track-name resolution, single stream termination, and `progress` contracts.
- Verify with two-endpoint `klaw` schedules (reordered subgroups, stream/buffer exhaustion, datagram drops) and bidirectional interop against `moq-net`'s IETF driver (debug, release, ASan, Miri).
- **Trust base:** Rattle proves 64-bit MIR only; `mir2rs` and interop tests are tested only. Run `just mir --upload` and `just ci`.

## Required

- [Port IETF moq-transport setup, requests, and updates](/quest/m11/moq-ietf-session/setup-and-requests.md) - provides request updates, aliases, and control-stream lifecycle

## Hosts

- linux - proving the new Rattle crates and uploading MIR requires `x86_64` Linux
- x86_64
