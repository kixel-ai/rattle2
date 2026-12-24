# [M] Port moq-lite's tokens, probes, bandwidth and GOAWAY as proven steps

## Goal

`moq-lite` session lifecycle and control streams (`lite/session.rs` start/drain/token/GOAWAY, `AuthServe`, `ProbeServe`, `Control`, `RecvBandwidth`, `ProbeStream`, and stream opening/accepting) run as proven sans-IO `&mut self` steps with explicit time inputs and timer outputs.

## Plan

- Split the ~2,500 lines into 1–2 crates of under 1,000 lines wired as stream roles in `rattle/moq_session`'s stream table, using `rattle/moq_auth` for token grants, `rattle/moq_pace` for bandwidth math, and `rattle/moq_lite` for wire messages. (Contingent on [the lite session spike](/quest/m11/moq-sessions-sansio-spike.md) landing `rattle/moq_session` and `rattle/session_parts` and recommending native Rattle session drivers; if the spike keeps drivers in Rust, close this quest.)
- Pass `Instant` in and return the next timer deadline out (no OS clock inside Rattle).
- **Prove** `#![never_panics]`, `#[total]`, bounded buffering, protocol-legal transitions, single stream finish/reset, and that a peer cannot open more than its allowed share of streams per role.
- **Check** two endpoints with `klaw` and run bidirectional in-memory interop tests against `moq-net`.

## Required

- [Spike moq-lite's session as a proven state machine](/quest/m11/moq-sessions-sansio-spike.md) - supplies `rattle/moq_session` and `rattle/session_parts`

## Closes

- [Port moq-lite's tokens, probes, bandwidth and GOAWAY as proven steps](https://github.com/kixel-ai/rattle2/issues/108)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
