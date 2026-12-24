# [M] Give the track engine what sessions need

## Goal

`rattle/moq_track` directly exposes frame lengths before the final chunk, frame positions, room-again wakes after `Taken::Part`, newest group at or before a media timestamp, and exact track/group end reasons, removing the workarounds in `rattle/session_tracks`.

## Plan

- Add the five missing session capabilities from [#110](https://github.com/kixel-ai/rattle2/issues/110) to `rattle/moq_track` (and `rattle/track_parts` where shared):
  - **Frame size before last chunk:** let `lite` 07 forward frame headers without opening a second reader to measure the frame.
  - **Positions in frames:** track frame indices explicitly (not just chunk counts) so `START` and mid-group ranges stay exact even after front-trimming.
  - **Room-again wake:** wake a writer paused after `Taken::Part` when space frees up instead of forcing `EVICTED`.
  - **Newest group at or before a time:** once frames carry timestamps, query the newest group `<= t`.
  - **Why something ended:** distinguish finished vs closed on `End`, and age expiry vs eviction on `Dropped`.
- State contracts for each new query/event, prove `#![never_panics]` and `#[total]`, add cases in `rattle/moq_track/src/cases.rt`, and delete the session-side workarounds in `rattle/session_tracks` once [the lite session spike](/quest/m11/moq-sessions-sansio-spike.md) lands it (if the spike instead decides to keep session drivers in Rust and does not land `rattle/session_tracks`, omit the workaround-removal step and keep the five `moq_track` API additions).

## Required

- [Full track parity](/quest/m11/moq-track-full-parity.md) - adds frame timestamps needed by the newest-group-at-time lookup
- [Spike moq-lite's session as a proven state machine](/quest/m11/moq-sessions-sansio-spike.md) - introduces `rattle/session_tracks` whose workarounds this removes

## Closes

- [Give the track engine what sessions need: frame sizes and positions, room again, times, and why a track ended](https://github.com/kixel-ai/rattle2/issues/110)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
