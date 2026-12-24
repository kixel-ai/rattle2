# [L] Port and prove moq-net's origin and resume

## Goal

Which route serves a broadcast, and how a reader goes on when that route changes or a session reconnects, is one proven state machine for each. A reader gets each group at most once, and a switch strands nobody.

## Plan

- Port `model/origin`, with `rival`, `standby`, `follow`, `front` and `announced`, and `model/resume` as `&mut self` state machines on the track engine, [`kixel_relay`](/rattle/kixel_relay) and [`moq_record`](/rattle/moq_record). Split them into crates of under 1,000 lines.
- `moq` plans [origins whose scope can shrink](https://github.com/moq-dev/moq/blob/main/quest/0.23/origin-scope/README.md) in 0.23. If that is on `main` when this starts, port it, and otherwise leave room for it: a scope that narrows is one more event.
- **Prove:**
  - A broadcast that has a live route has one that serves it, and a standby takes over when that one ends.
  - A reader gets no group twice, and none that is above the boundary from a route that was replaced.
  - Each gap that a switch leaves is asked for, or reported as lost.
  - No waiting reader is forgotten, by linear `Owed` values as in the engine.
  - Nothing panics, and every step ends.
- Take `moq-net`'s `klaw` models, such as `resume_model` and `gaps_model`, as statements of what to prove, for any number of routes and groups.
- Compare with `moq-net` on random scripts of routes that come, go, drain and rival each other while readers read. Test the translation in debug, release, ASan, Miri, `wasm32` and `armv7`, and track the files in `rattle/moq.tsv`.
- Plant a boundary off by one, a standby that is never promoted and a gap that nobody asks for.

## Required

- [Full track parity](/quest/m11/moq-track-full-parity.md) - fetches that move, changing subscriptions and records

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
