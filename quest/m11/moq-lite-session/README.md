# The rest of a moq-lite session

## Goal

[`moq_session`](/README.md#sessions) does all that `moq-net` does in a session of `moq-lite` 07, from both sides: any ranges that change, timestamps, compression, and datagrams. What [it can't do](/README.md#sessions) today is then done, and each part talks with `moq-net` in both directions.

## Plan

- [The plan for the drivers](/rattle/PORTING.md#6-session-drivers) says what the first parts cost and taught.
- **Each part** is sans IO, in crates of under 1,000 lines, on `session_parts`, [`session_streams`](/rattle/session_streams) and the [track engine](/README.md#tracks). `moq_session` only gives its streams their roles, and what it says is in crates such as [`lite_parts`](/rattle/lite_parts).
- **Port** what `moq`'s `main` and its [draft](https://github.com/moq-dev/moq/blob/main/drafts/draft-lcurley-moq-lite.md) say when the quest starts, and pin that. `moq` [stops acting on `Min Age`](https://github.com/moq-dev/moq/blob/main/quest/0.22.0/drop-lite-07-min-age.md), so ours does too once that is on `main`.
- **Prove**, besides `#![never_panics]` and `#![total]`, every limit on what a peer can make us keep, and that nothing is owed once there is nothing to write, as [`write`](/rattle/session_routes/src/routes.rt) does. That contract found mistakes which tests had missed.
- **Check** two endpoints in `klaw`, also when they run out of streams and of room, random scripts, and talks with `moq-net` in both directions, in debug, release, ASan and Miri. Then review it against the draft: most mistakes so far were about what a session should say and when, which no proof saw.
- **Measure** with `just rs-bench moq_session --base`. A group that uses nothing new should stay near baseline and well below `moq-net` (small ~1–5% deltas for multi-range/multi-subscription tracking are acceptable).
- **Not planned:** FETCH, which 07 replaced by ranges with an end, and [`moq-lite` 08](https://github.com/moq-dev/moq/blob/main/quest/0.23/kixel-net/lite-08-and-defaults.md), which isn't written yet.
