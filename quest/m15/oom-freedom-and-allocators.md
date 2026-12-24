# [M] Investigate OOM-abort freedom and Rattle allocators

## Goal

Determine where `specs/Allows.antt` (`no_more` / `fallible_allocations` banning `heap_aborts`), fallible collection APIs, `arena::Arena` / `arena::local::Arena` / `Arena::from_block`, `bump::PerThread`, `#[global_allocator]` and `Vec::zeroed` (`Zeroable`) eliminate OOM aborts or allocation overhead in untrusted parsers, caches and relays.

## Plan

- Audit peer-reachable allocations across `moq_wire`, `kuic_wire`, `kuic_buffer`, `moq_track`, `moq_route`, `moq_archive`, `kodecs_h265`, `kodecs_rtmp_wire` and `native_relay` to see where hostile input or memory pressure can trigger a heap abort today.
- Prototype OOM-abort-free proving on one parser crate (`moq_wire` or `kuic_wire`) and one stateful buffer/cache crate (`slab` or `kuic_buffer`) using `specs/Allows.antt` (`fallible_allocations` / `no_more`) with `Box::try_new_in`, `Vec::push_within_capacity`, `Vec::try_reserve`, `BTreeMap::try_put` and `Slots::try_with_capacity` / `try_grow`. Confirm in a quick local check that an infallible `Vec::push` is rejected by `Allows.antt`.
- Prototype per-packet / per-frame scratch allocation with `arena::local::Arena<P>` (which translates through `mir2rs`) and `arena::Arena<P>` / `Arena::from_block` (handling the symlink copy workaround for the sandbox) on `moq_wire` or `moq_mux_core`, and test `Vec::zeroed` (`Zeroable`) on large slab/frame buffers (`slab`, `kuic_buffer`).
- Evaluate `bump::PerThread` and `#[global_allocator]` (`heap::Heap` + `heap::trim`) for `native_relay` and `snek-native-rattle`.
- Measure allocation counts, instructions, wall time and proof effort vs current `Global` allocator, and file follow-up quests where OOM-abort freedom or arenas earn their cost.

## Related

- [Full track parity](/quest/m11/moq-track-full-parity.md) - bounded slab/track memory
- [Move snek's core to a native Rattle binary](/quest/m12/snek-native-rattle.md) - native Rattle binary candidate for `bump::PerThread` / `arena`
- [Native x86-64 QUIC relay](/quest/m16/native-quic-relay.md) - adopts OOM-abort freedom in the relay core

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
