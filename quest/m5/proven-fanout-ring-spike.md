# [M] Measure the proven fanout ring inside moq-relay

## Goal

Find out whether the [proven fanout ring](/README.md#fanout) keeps the instructions/frame wins that `moq`'s own ring had in a whole relay (`moq#13201`: 159k → 110k with 4 workers, 232k → 125k with 16), and whether it beats or complements per-worker engines there. So far it was only measured in one process, which can't say.

## Plan

- Put the ring behind the seam in `moq-relay` that `moq#13201` used for its own, on an unmerged branch of `moq`. A message of the ring is whole, so first settle what a group of many frames becomes.
- Run that PR's `chat` benchmark in `swole sim` at 1, 4 and 16 workers, against `moq-net` as it is and with one reader for each worker, which was the cheapest in one process. Compare [an engine per worker](/README.md#workers) too.
- Add the results to the README beside those of `just fanout-bench`, and say which of the designs to pursue.

## Closes

- [Measure rattle/fanout inside moq-relay](https://github.com/kixel-ai/rattle2/issues/69)

## Related

- [An engine per worker](/README.md#workers) needed no ring on `chat`. There, a ring whose readers each take a `Bytes` got slower with more workers, and only one that lends its bytes was faster than the engines.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
