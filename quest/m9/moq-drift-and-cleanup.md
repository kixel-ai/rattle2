# [S] Catch up with moq, and tidy what the ports left behind

## Goal

`just drift` passes against `moq`'s `main`, the 32-bit catalog names every program, and one crate has the proven history log.

## Plan

- **Drift:** for each file that `just drift` lists, decide whether the change reaches what `rattle/` ports. [Issue 58](https://github.com/kixel-ai/rattle2/issues/58) found 13 changed files and one that is gone, `model/cache/accounting.rs`, so start from a new run. Port what matters, prove it again, record `moq`'s new answers, and move the file's line in [`moq.tsv`](/rattle/moq.tsv) (or `[oracle]` in `snek.toml` if [snek bench and parity](/quest/m7/snek-bench-parity.md) lands first). Give the reason for each file that needs no change.
- **Catalog:** bring [`stdlib32`](/rattle/stdlib32/README.md) up to date for `moq_model` and every other program in `rattle/crates.sh` missing from the catalog (14 programs beyond `moq_model` at last audit) by `just stdlib32`. Check in `just ci` that the catalog names every program, so the next one can't be missed.
- **History:** move [`rattle/wait`](/rattle/wait) onto [`rattle/history`](/rattle/history), and delete its own `src/history.rt`, `specs/History.antt` and `proofs/Beside.antt`. All of it is ghost code, so the generated Rust stays the same.

## Closes

- [Port what changed in moq since our copies: 13 files moved on, one is gone](https://github.com/kixel-ai/rattle2/issues/58)
- [Add moq_model to the 32-bit catalog](https://github.com/kixel-ai/rattle2/issues/64)
- [Move rattle/wait onto the shared rattle/history](https://github.com/kixel-ai/rattle2/issues/68)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
