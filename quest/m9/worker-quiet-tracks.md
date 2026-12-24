# [S] Stop quiet tracks from starving a worker's slab store

## Goal

A single publisher creating many quiet tracks with small groups cannot exhaust all slabs in `rattle/worker` and starve other tracks on the same worker. If the machine itself has no memory for another slab, the store says so by `None`, and the process goes on.

## Plan

- Separate small groups into their own slabs (mirroring `append` vs `append_whole` lanes) or compact/evict the longest-quiet track's small live groups when `StreamSlab::vacant` returns `None`, matching the direction chosen for [`moq_track`](/quest/m11/moq-track-full-parity.md).
- Prove that no quiet-track workload can block new groups while total live bytes remain below the worker's budget, preserving `AllOut` refcount exactness and cursor loss accounting.
- **No memory:** `vacant` aborts the process today when a new slab can't be allocated, though its contract allows `None`. Give `None` there too, by the patch and the test in [issue 171](https://github.com/kixel-ai/rattle2/issues/171), and **prove** by `("store", fallible_allocations)` in `specs/Allows.antt` that the store never aborts for memory. No free slab and no memory then take the same way through `worker`: evict small groups first, and only then lose one. `slab::cache` and the callers' own lists may still abort.
- Each program that uses `slab` needs its MIR again: `kuic_buffer`, `moq_track`, `worker`, `native_relay` and its `shard`.
- Add the 400-track reproduction from [#117](https://github.com/kixel-ai/rattle2/issues/117) (256 slabs of 256 KiB, four 60 KB groups + sixteen 5-byte groups per track) as a deterministic regression test and confirm a new track still receives groups.

## Closes

- [Quiet tracks can fill a worker's store, so others lose their groups](https://github.com/kixel-ai/rattle2/issues/117)
- [Have slab's store give None instead of aborting when memory runs out](https://github.com/kixel-ai/rattle2/issues/171)

## Related

- [Full track parity](/quest/m11/moq-track-full-parity.md) - solves the same slab-starvation issue (`#77`) in `moq_track`
- [Native x86-64 QUIC relay](/quest/m16/native-quic-relay.md) - runs the worker store under hostile publishers

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
