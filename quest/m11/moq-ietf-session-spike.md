# [M] Spike one path of an ietf moq-transport session as proven steps

## Goal

One path of an IETF `moq-transport` session (SETUP, SUBSCRIBE and its answer, groups with objects/subgroups, update, unsubscribe, and `PUBLISH_DONE`) runs as proven sans-IO `&mut self` steps, settling what can be shared with `lite` and correcting the split estimate in `rattle/PORTING.md`.

## Plan

- Reuse `half`, `pipe`, `inbox`, and `cover` from `rattle/session_parts` (moving `lite`-specific `talk` out) and identify what of `rattle/session_tracks` and `rattle/moq_session` both `lite` and `ietf` can share. (Contingent on [the lite session spike](/quest/m11/moq-sessions-sansio-spike.md) landing `rattle/session_parts`, `rattle/session_tracks`, and `rattle/moq_session` and recommending native Rattle session drivers; if the spike keeps drivers in Rust, close this quest.)
- Cover what differs from `lite`: request IDs and updates, track aliases arriving after a group (with an explicit bound on buffered unknown-alias groups), objects with subgroups, and `PUBLISH_DONE` stream counts, in the newest draft `moq-net` speaks.
- **Prove** `#![never_panics]`, `#[total]`, bounded buffering, protocol-legal transitions, and single finish/reset per stream.
- **Check** with a two-endpoint `klaw` model, run bidirectional in-memory interop against `moq-net`, count instructions per group, and update `rattle/PORTING.md` with observed proof-to-code ratio and crate split.

## Required

- [Spike moq-lite's session as a proven state machine](/quest/m11/moq-sessions-sansio-spike.md) - establishes `rattle/session_parts` and the `lite` baseline

## Closes

- [Spike one path of an ietf moq-transport session as proven steps](https://github.com/kixel-ai/rattle2/issues/109)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
