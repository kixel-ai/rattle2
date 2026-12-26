# [M] Port IETF moq-transport namespaces and PUBLISH

## Goal

Port `moq-transport`'s namespace announcement/subscription state machines (`PUBLISH_NAMESPACE`, `SUBSCRIBE_NAMESPACE`) and `PUBLISH` / track-list negotiation into modular single-owner sans-IO Rattle crates (`<= 1,000` LOC each) wired into [`rattle/moq_ietf_session`](/rattle/moq_ietf_session), proven panic-free, total, and bounded.

## Plan

- Build on `setup-and-requests` with dedicated crates (`ietf_namespaces`, `ietf_publish`) reusing `kixel_route`/`origin_*` prefix rules where applicable.
- Prove `#![never_panics]`, `#![total]`, bounded pending namespace/publish entries per peer, no duplicate active namespace claims, and `progress` contracts ensuring drained control output leaves no queued state behind.
- Verify with two-endpoint `klaw` schedules and bidirectional interop against `moq-net`'s IETF driver (debug, release, ASan, Miri).
- **Trust base:** Rattle proves 64-bit MIR only; `mir2rs` and interop tests are tested only. Run `just mir --upload` and `just ci`.

## Required

- [Port IETF moq-transport setup, requests, and updates](/quest/m11/moq-ietf-session/setup-and-requests.md) - provides the IETF request-ID table and control-stream lifecycle

## Hosts

- linux - proving the new Rattle crates and uploading MIR requires `x86_64` Linux
- x86_64
