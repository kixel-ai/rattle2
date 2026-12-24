# [S] Share one CPU budget across concurrent just mir interpreters

## Goal

`just mir` never oversubscribes the host: concurrent crate prints share one CPU/job budget instead of each spawning `xargs -P "$(nproc)"` `mirtext` workers and stalling `quest gate`.

## Plan

- Replace the unbounded `xargs -P "$(nproc)"` in [`rattle/print.sh`](/rattle/print.sh) with a job limit passed from `snek` (either dividing the `Session` jobs budget across active crates or running interpreter cases directly under `snek`'s `Session` job limiter).
- Verify on a multi-crate `just mir` run that peak active `mirtext` processes stay bounded by the configured jobs budget while wall time stays comparable and recorded outputs are byte-identical.

## Closes

- [just mir starts one interpreter per core for each crate it prints at once](https://github.com/kixel-ai/rattle2/issues/121)

## Related

- [snek.toml](/quest/m7/snek-manifest.md) - moves MIR printing under `snek`

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
