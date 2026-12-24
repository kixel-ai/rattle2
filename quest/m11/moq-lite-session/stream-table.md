# [M] Share the stream table of both sessions

## Goal

`moq_session` and `moq_ietf_session` run on one table of streams, which is proven once, and `session_parts` knows no protocol. Each further part of a session then builds on that.

## Plan

- **The table** goes to a crate of its own: `streams` with its queue of those that have work (`touch`, `mark`, `next`, `tell`), its limits, and who waits for a stream. About 600 lines of code in each session are the same, with the engine's calls in `edge.rt`. The roles stay an enum of each protocol. The table asks a role only for its pipe, whether it is over, and what it holds.
- **The checks** of two endpoints move too: the lanes and the pair in `cases.rt`, the transport of `tests/model.rs`, and the pair of `tests/endpoints.rs`, about 1,300 lines in each.
- **`lite`'s messages**, `talk`, `control`, `announce`, `listing` and `read`, move together from `session_parts` to a crate of `lite`. `moq_ietf_session` reads a SETUP with `moq_lite::handshake`, which goes to a shared crate for that.
- What both sessions say, prove and refuse stays as it is: their recorded conversations, scripts and models pass unchanged.
- **Prove** the table's contracts once, without a protocol. The proofs of `held` and `next` in each session get shorter. Say by how many lines.
- **Measure** both sessions. Neither costs more instructions.

## Required

- [Tell a peer which tracks a broadcast has](/quest/m11/moq-lite-announcements.md) - it changes the same table

## Closes

- [Share the stream table of both sessions, and move lite's messages out of session_parts](https://github.com/kixel-ai/rattle2/issues/241)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
