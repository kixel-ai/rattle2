# [M] Catch up with moq

## Goal

`just drift` passes against `moq`'s `main`.

## Plan

[PR 200](https://github.com/kixel-ai/rattle2/pull/200) has the reason for each of the first 58 files, and ported the messages, the record, `moq_auth`, `kongest` and RTMP.

Decided 2026-12-24: that PR lands first, with a harness and a pin of its own, and the route layer is the next one. In this order, what remains:

1. **The route layer**: `kixel_route`, `kixel_node`, `kixel_relay` and `moq_net`, whose `goaway.rt` has the old rule for a GOAWAY, by the pin `wire`. [13366](https://github.com/moq-dev/moq/pull/13366) comes first, since moq calls what it fixes a vulnerability: what a peer asks for costs its prefixes times the claims above them, and all of it at once. Our port still has that cost, and no contract speaks of it. Then [13424](https://github.com/moq-dev/moq/pull/13424): a GOAWAY says nothing about a whole node any more, only about its session, and `DRAIN` is never sent. Then [13336](https://github.com/moq-dev/moq/pull/13336), [13303](https://github.com/moq-dev/moq/pull/13303), [13471](https://github.com/moq-dev/moq/pull/13471) and [13503](https://github.com/moq-dev/moq/pull/13503). That changes what `moq_route` and `moq_session` say too. Settle with [PR 151](https://github.com/kixel-ai/rattle2/pull/151) who goes first, as it builds on these crates.
2. **`moq_track`'s `ENTRY`** is 1,712 bytes in moq, and not 1,720: a field that our harness added was counted too. The track crates of [PR 127](https://github.com/kixel-ai/rattle2/pull/127) have the same number. [`parity/wire/patch.sh`](/parity/wire/patch.sh) can drop its `probe` then.
3. **One harness again**: once `wire` can move to where `net` is, put `parity/net` back into `parity/wire`, and `parity/size/net` into `parity/size`.
4. **What other work held**, each once no open PR changes its crate:
   - `slab`, by the pin `cache` ([PR 127](https://github.com/kixel-ai/rattle2/pull/127))
   - `hls`, by `hls` ([PR 209](https://github.com/kixel-ai/rattle2/pull/209))
   - `kuic_*` and `qmux*`, by `qmux` and those that start with `quic-` ([PR 207](https://github.com/kixel-ai/rattle2/pull/207), [PR 208](https://github.com/kixel-ai/rattle2/pull/208))
   - `moq_drain`, `moq_rotate` and `moq_dial`, by `handoff`

- **How:** decide for each file whether the change reaches what `rattle/` ports. Port what does, prove it again, record `moq`'s new answers, and move the file in the `[oracle]` of its crate's `snek.toml`. A pin moves only with a harness that builds that commit. Give the reason for each file that needs no change.
- **Not here:** `moq`'s new stream assembler, of 1 KiB pages that each have a bitmap ([13204](https://github.com/moq-dev/moq/pull/13204) and [13319](https://github.com/moq-dev/moq/pull/13319)). `kuic_buffer` gets that in [a quest of its own](/quest/m10/kuic-assembler-pages.md), so give that as the reason for `assembler.rs`. Its `send_buffer.rs` belongs here.

## Closes

- [Port what changed in moq since our copies: 13 files moved on, one is gone](https://github.com/kixel-ai/rattle2/issues/58)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
