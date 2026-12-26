# [M] Catch up with moq

## Goal

`just drift` passes against `moq`'s `main`.

## Plan

[PR 200](https://github.com/kixel-ai/rattle2/pull/200) has the reason for each of the first 58 files, and ported the messages, the record, `moq_auth`, `kongest` and RTMP. [PR 247](https://github.com/kixel-ai/rattle2/pull/247) ported the route layer, and [PR 263](https://github.com/kixel-ai/rattle2/pull/263) the track engine and `slab`. Both are by the pin `net` since, and compared in `parity/net`. In this order, what remains:

1. **The sessions**, by the pin `wire` (wait for [ranges-asked-core.md](/quest/m11/moq-lite-session/ranges-asked-core.md) and [ranges-asked-feed.md](/quest/m11/moq-lite-session/ranges-asked-feed.md) to land first so `track_engine`, `session_routes`, and `moq_session` don't collide). PR 247 ported only what the route layer needs of `session_answer` and `session_routes`: the limit on claims above the prefixes that a peer asks for, and no `DRAIN`. First let `session_routes`'s `Link` and `moq_session`'s `Origin` say whether the peer is a client, as moq's `Link::Local` does. `Routes::join` always passes `local: false`, so `Claim::entered` never runs for a session, and a client could hold back the claim of a relay that it names as its announcer. No two sessions may share a node before that. moq's `lite/subscriber/routed.rs` now also counts the path of each place that a claim is filed at, where `session_asks` counts the claim's own path once. It files the claims that take more places last when a permit changes, and has one limit for both directions.
   What moq's engine changed that a session has to use:
   - moq now takes a group whose last frame is as late as the next one's start ([13492](https://github.com/moq-dev/moq/pull/13492)). `moq_session` does so for each track with times, by `Engine::receive`. Drop that once moq does, which it plans for 0.23.
   - moq's publisher ranked a group that waits for credit and one that may take its place by two rules, so two groups could trade places forever ([13488](https://github.com/moq-dev/moq/pull/13488)). The engine ranks no groups, and [a session](/rattle/moq_session/README.md#sessions) has one rule for both since [PR 267](https://github.com/kixel-ai/rattle2/pull/267), with a test.
   - A session over its budget sheds edges that nobody reads and nothing brings back before frames that readers took of such tracks ([13323](https://github.com/moq-dev/moq/pull/13323)). So open a track with `fills` only if its source gives a group again.
   - moq ends a subscription with an error that allows another one, once more than 4,096 gaps between its groups are open ([13354](https://github.com/moq-dev/moq/pull/13354)). The engine closes the oldest gap instead (`GAPS_MAX`), and tells nobody. `moq_record` has moq's rule, and [a session](/rattle/moq_session/README.md#sessions) names the lowest gap as lost.
2. **One harness again**: once the sessions are by `net` too, put what is left of `parity/wire` into `parity/net`, and drop the pin `wire`.
3. **What other work held**, each once no open PR changes its crate:
   - `hls`, by `hls` ([PR 209](https://github.com/kixel-ai/rattle2/pull/209))
   - `kuic_*` and `qmux*`, by `qmux` and those that start with `quic-` ([PR 207](https://github.com/kixel-ai/rattle2/pull/207), [PR 208](https://github.com/kixel-ai/rattle2/pull/208))
   - `moq_drain`, `moq_rotate` and `moq_dial`, by `handoff`

- **How:** decide for each file whether the change reaches what `rattle/` ports. Port what does, prove it again, record `moq`'s new answers, and move the file in the `[oracle]` of its crate's `snek.toml`. A pin moves only with a harness that builds that commit. Give the reason for each file that needs no change.
- **Not here:** `moq`'s new stream assembler, of 1 KiB pages that each have a bitmap ([13204](https://github.com/moq-dev/moq/pull/13204) and [13319](https://github.com/moq-dev/moq/pull/13319)). `kuic_buffer` has such pages since [PR 208](https://github.com/kixel-ai/rattle2/pull/208), so give that as the reason for `assembler.rs`. Its `send_buffer.rs` belongs here.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
