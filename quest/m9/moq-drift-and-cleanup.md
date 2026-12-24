# [S] Catch up with moq

## Goal

`just drift` passes against `moq`'s `main`.

## Plan

- **Drift:** for each file that `just drift` lists, decide whether the change reaches what `rattle/` ports. [Issue 58](https://github.com/kixel-ai/rattle2/issues/58) found 13 changed files and one that is gone, `model/cache/accounting.rs`, so start from a new run. Port what matters, prove it again, record `moq`'s new answers, and move the file's line in [`moq.tsv`](/rattle/moq.tsv) (or `[oracle]` in `snek.toml` if [snek bench and parity](/quest/m7/snek-bench-parity.md) lands first). Give the reason for each file that needs no change.
- **Not here:** `moq`'s new stream assembler, of 1 KiB pages that each have a bitmap ([13204](https://github.com/moq-dev/moq/pull/13204) and [13319](https://github.com/moq-dev/moq/pull/13319)). `kuic_buffer` gets that in a quest of its own, from [issue 177](https://github.com/kixel-ai/rattle2/issues/177), so give that as the reason for its file. The first of the two also changed `cid_state.rs` and `spaces.rs`, which issue 58's list is too old to have: decide those here.

## Closes

- [Port what changed in moq since our copies: 13 files moved on, one is gone](https://github.com/kixel-ai/rattle2/issues/58)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
