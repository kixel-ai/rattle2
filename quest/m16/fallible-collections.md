# [M] Pure-Rattle fallible_collections crate (FallibleDeque and seeded FallibleMap)

## Goal

Ship a proven native Rattle crate `rattle/fallible_collections` on unpatched Rattle `3237c149` (no compiler fork) providing `FallibleDeque<T>` and a DoS-safe seeded `FallibleMap<K, V>` over `std::slot::Slots::try_with_capacity`, both proven `fallible_allocations` in `specs/Allows.antt` so `m16/native-quic-relay`, `kuic_*`, and `moq_track` hot paths can eliminate `VecDeque`/`HashMap` OOM aborts without forking Rattle.

Non-goals: patching Rattle's `alloc`/`std` or forking the compiler (`Tier 0` unpatched `3237c149` decision), or replacing `VecDeque`/`HashMap` in cold test/harness crates.

## Plan

Decided 2026-12-26:
- ✅ Stay on Tier 0 (unpatched `anthropics/rattle` `3237c149`) and solve the missing `VecDeque`/`HashMap` fallible allocation APIs ([anthropics/rattle#1770](https://github.com/anthropics/rattle/issues/1770), [#1771](https://github.com/anthropics/rattle/issues/1771)) as an external proven Rattle crate over `std::slot::Slots::try_with_capacity` + SipHash-2-4 tags, revisiting a Tier 1/`stdlib32` fork only if upstream stays frozen after Wave 1 `moq` graduation (rejected: forking Rattle now).

Implementation:
- **`FallibleDeque<T>` (`rattle/fallible_collections/src/deque.rt`):**
  - Ring buffer backed by `Slots<T>` (`Slots::try_with_capacity`, `Slots::try_grow`) with power-of-two capacity, `try_push_back`, `try_push_front`, `pop_front`, `pop_back`, `front`, `len`, `try_reserve`, and an emptying `Drop` whose `ensures` proves no slot leaks.
  - Prove `#![never_panics]`, `#![total]`, FIFO/deque list model equivalence (`Model` as `List T`), and `specs/Allows.antt` `fallible_allocations` (zero `heap_aborts`).
- **`FallibleMap<K, V>` (`rattle/fallible_collections/src/map.rt`):**
  - Open-addressed hash table over `Slots<Entry<K, V>>` taking host-supplied SipHash-2-4 seed keys (`SeededState` / proven SipHash from `kuic_tokens`), with `try_insert`, `get`, `get_mut`, `remove`, `try_reserve`, `len`, and an emptying `Drop`.
  - Prove `#![never_panics]`, `#![total]`, key-uniqueness & lookup model invariants, and `specs/Allows.antt` `fallible_allocations` (zero `heap_aborts`, zero `#[unconfined]` syscalls).
- **Verification (proven vs tested):**
  - **Proven:** 64-bit Rattle MIR of `rattle/fallible_collections` (panic freedom, termination, functional models, zero `heap_aborts` via `specs/Allows.antt`). **Tested only:** `mir2rs` translation, OOM-injection allocator tests (failing every allocation step to confirm clean `Err` and zero leaks under ASan), differential parity against Rust's `VecDeque` and `HashMap` on 100k random operation scripts, and Miri.
  - Run `just mir --upload fallible_collections` and `just ci`.

## Related

- [Build an experimental native x86-64 Rattle QUIC relay](/quest/m16/native-quic-relay.md) - unblocks full `fallible_allocations` OOM-abort freedom on hot paths currently blocked by `VecDeque`/`HashMap`

## Hosts

- linux - proving `rattle/fallible_collections` and uploading MIR requires `x86_64` Linux
- x86_64
