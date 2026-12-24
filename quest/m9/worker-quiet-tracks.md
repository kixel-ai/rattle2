# [S] Stop quiet tracks from starving a worker's slab store

## Goal

A single publisher creating many quiet tracks with small groups cannot exhaust all slabs in `rattle/worker` and starve other tracks on the same worker.

## Plan

- Separate small groups into their own slabs (mirroring `append` vs `append_whole` lanes) or compact/evict the longest-quiet track's small live groups when `StreamSlab::vacant` returns `None`, matching the direction chosen for [`moq_track`](/quest/m11/moq-track-full-parity.md).
- Prove that no quiet-track workload can block new groups while total live bytes remain below the worker's budget, preserving `AllOut` refcount exactness and cursor loss accounting.
- Add the 400-track reproduction from [#117](https://github.com/kixel-ai/rattle2/issues/117) (256 slabs of 256 KiB, four 60 KB groups + sixteen 5-byte groups per track) as a deterministic regression test and confirm a new track still receives groups.

## Closes

- [Quiet tracks can fill a worker's store, so others lose their groups](https://github.com/kixel-ai/rattle2/issues/117)

## Related

- [Full track parity](/quest/m11/moq-track-full-parity.md) - solves the same slab-starvation issue (`#77`) in `moq_track`
- [Native x86-64 QUIC relay](/quest/m16/native-quic-relay.md) - runs the worker store under hostile publishers

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
