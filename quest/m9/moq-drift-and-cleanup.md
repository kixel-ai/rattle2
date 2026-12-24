# [M] Catch up with moq

## Goal

`just drift` passes against `moq`'s `main`.

## Plan

[PR 200](https://github.com/kixel-ai/rattle2/pull/200) has the reason for each of the first 58 files, and ported the messages, the record, `moq_auth`, `kongest` and RTMP. In this order, what remains:

1. **The route layer**: `kixel_route`, `kixel_node` and `kixel_relay`, by the pin `wire`. [13366](https://github.com/moq-dev/moq/pull/13366) comes first, since moq calls what it fixes a vulnerability: what a peer asks for costs its prefixes times the claims above them, and all of it at once. Our port still has that cost, and no contract speaks of it. Then [13424](https://github.com/moq-dev/moq/pull/13424): a GOAWAY says nothing about a whole node any more, only about its session, and `DRAIN` is never sent. Then [13336](https://github.com/moq-dev/moq/pull/13336), [13303](https://github.com/moq-dev/moq/pull/13303), [13471](https://github.com/moq-dev/moq/pull/13471) and [13503](https://github.com/moq-dev/moq/pull/13503). That changes what `moq_route` and `moq_session` say too. Settle with [PR 151](https://github.com/kixel-ai/rattle2/pull/151) who goes first, as it builds on these crates.
2. **`moq_track`'s `ENTRY`** is 1,712 bytes in moq, and not 1,720: a field that our harness added was counted too. The track crates of [PR 127](https://github.com/kixel-ai/rattle2/pull/127) have the same number. [`parity/wire/patch.sh`](/parity/wire/patch.sh) can drop its `probe` then.
3. **`moq_jitter` and `moq_mux_core`**, by the pin `mux`: `Jitter::opened` finds the same frames through an index, and `resized`, `starved` and `poll_starved` are new. Of `fmp4/mod.rs`, only the writer of init segments changed, which `mux_cut` has.
4. **What other work held**: `slab` (PR 127), `hls`, `kuic_*` and `qmux*`, `moq_drain` and `moq_rotate`, and `mux_cut`. Take each once no open PR changes its crate.

- **How:** decide for each file whether the change reaches what `rattle/` ports. Port what does, prove it again, record `moq`'s new answers, and move the file in the `[oracle]` of its crate's `snek.toml`. A pin moves only with a harness that builds that commit. Give the reason for each file that needs no change.
- **Not here:** `moq`'s new stream assembler, of 1 KiB pages that each have a bitmap ([13204](https://github.com/moq-dev/moq/pull/13204) and [13319](https://github.com/moq-dev/moq/pull/13319)). `kuic_buffer` gets that in [a quest of its own](/quest/m10/kuic-assembler-pages.md), so give that as the reason for its files.

## Closes

- [Port what changed in moq since our copies: 13 files moved on, one is gone](https://github.com/kixel-ai/rattle2/issues/58)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
