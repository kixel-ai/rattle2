# [M] Investigate Rattle atomics and lock-free data structures

## Goal

Determine where Rattle's low-level atomics (`core::sync::atomic::Atomic<T>`, `SetOnce`, `TakeOnce`, `KeyedOnce<K, T>` + `Suits<K>`, `AtomicInvariant`/`history_row`, `os::lock`, `os::semaphore`, `KeyedMutex`) can replace mutexes or Rust `unsafe` queues across `worker`, `fanout`, `moq_track`, `moq-net` stats, `moq-auth` caches and `kuic`.

## Plan

- Survey every mutex, `RwLock`, `OnceLock` and cross-thread queue across `rattle2` (`wait`, `fanout`, `hls`, `worker`, `moq_track`, `native_relay`) and `moq` (`moq-net/src/stats*`, `moq-net/src/model`, `moq-auth`, `moq-hls`, `moq-audio` ring, `moq-relay`, `kio`).
- Keep the relay finding in mind: **prefer single-owner per worker over lock-free fanout rings** (our relay benchmark showed log choice barely moves per-frame cost). Focus atomics where single-owner doesn't fit: one-shot cells (`KeyedOnce`/`SetOnce`/`TakeOnce` for decoded keys, `moq-hls` `part_target`, close reasons), atomic counters (`moq-net` `model/cache.rs` and `stats.rs`), and the `moq-audio` SPSC ring.
- Check the `mir2rs` cost of Rattle's atomic ordering rule (`Relaxed` becomes `Acquire`/`Release`/`AcqRel`, which cost up to 4.2% on ARM64 in one lock benchmark) against mutexes and Rust's `Relaxed` atomics.
- Prototype and prove two concrete lock-free structures (keeping `mir2rs` parity + TSan/Miri tests where translated):
  - **SPSC audio/worker ring** using `Atomic<T>` + `AtomicInvariant` / `history_row` (copying Rattle's `core/tests/threads/ring`), e.g. for `moq-audio`'s ring or worker handoff.
  - **Lock-free write-once / keyed cache or stats counter** using `KeyedOnce<K, T>` + `Suits<K>`, `SetOnce`/`TakeOnce`, and `Atomic<u64>` (e.g. `moq-auth` decoded key cache or `moq-net` counter registry).
- Evaluate `os::semaphore` (weighted reader/writer concurrency) and `KeyedMutex` for any remaining shared-state cases.
- Measure instructions and wall time on x86-64 and ARM64 (`azure-arm`) vs the current mutex/Rust baselines, record proof-to-code ratio, and file follow-up port quests only for clear wins.

## Related

- [Full track parity](/quest/m11/moq-track-full-parity.md) - shares hot-path fanout and worker state
- [snek bench](/quest/m7/snek-bench-parity.md) - compares native Rattle and Rust/LLVM timings

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
