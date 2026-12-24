# [S] Catch up with moq

## Goal

`just drift` passes against `moq`'s `main`.

## Plan

- **Drift:** for each file that `just drift` lists, decide whether the change reaches what `rattle/` ports. [Issue 58](https://github.com/kixel-ai/rattle2/issues/58) found 13 changed files and one that is gone, `model/cache/accounting.rs`, so start from a new run. Port what matters, prove it again, record `moq`'s new answers, and move the file's line in [`moq.tsv`](/rattle/moq.tsv) (or `[oracle]` in `snek.toml` if [snek bench and parity](/quest/m7/snek-bench-parity.md) lands first). Give the reason for each file that needs no change.

## Closes

- [Port what changed in moq since our copies: 13 files moved on, one is gone](https://github.com/kixel-ai/rattle2/issues/58)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
