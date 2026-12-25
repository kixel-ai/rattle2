# Investigate Rattle's low-level and unused features

## Goal

Audit every low-level or non-advertised feature in the pinned Rattle toolchain ([features.md](/.agents/skills/rattle/references/features.md)) against our `moq`, `moq.pro` and `kodecs` ports, and run small prototypes where a feature could remove mutexes, eliminate OOM aborts, speed up hot paths, harden sandboxing, or cut proof cost.

Each quest produces concrete measurements and a go/no-go recommendation (filing follow-up port quests only where the feature pays for itself).

## Plan

- **Lock-free concurrency**: atomics (`Atomic<T>`, `AtomicInvariant`, `history_row`), `KeyedOnce`, `SetOnce`, `TakeOnce`, `os::semaphore` and `KeyedMutex` to replace mutexes in queues, stats, slabs and caches.
- **OOM-abort freedom & allocators**: `specs/Allows.antt` (`no_more` / `fallible_allocations`) + fallible collection ops, `arena::local::Arena`, `Arena::from_block`, `bump::PerThread`, `#[global_allocator]` and `Vec::zeroed`. Done: [reuse a `Vec`, and rule out an abort only where a caller can use the error](/rattle/GUIDE.md#memory).
- **Waiting, debt transfer & thread pools**: `Condvar::listen`, `std::sync::promise` (`Promise::spawn`), `acquiring`/`releasing` + `OnAccount`, `std::thread::Scope::defer`, raw `#[thread_local] static` (already translated by `mir2rs`), and ordered `os::thread_local::ThreadLocal<T>` / `std::thread_local!` (`#[uses(..)]`).
- **Pinning & linear `Future`s**: `&pin mut`, `Future::finish(pin self)`, `canceled { .. }` cancellation-safety clauses and `ghost suspends`. Done: [we keep sans-IO steps](/README.md#cancellation).
- **Verified `asm fn`, math & bulk primitives**: BMI1/BMI2/AVX2/FMA3/AVX-512 `asm fn`, `Simd` `*_faithful` and `f64::*_nearest` transcendentals, `get_disjoint_mut`, `words::find_byte`, bulk traits, `core::slot` bulk ops and `carrying_*`. Math/bulk helpers and AVX2 `asm fn` duplicating `Simd` are done ([which of them are worth it](/rattle/GUIDE.md#cores-low-level-helpers)); non-`Simd` AVX-512 `asm fn` super-kernels (`vpcompressb`, `vpermt2b`, `vpmaddubsw`) and verified-leaf extraction (`asm2obj`) move to [m19](/quest/m19/README.md).
- **Verified Linux syscalls & sandboxing**: Landlock, `prctl`/`capset`, `timerfd`, `signalfd4` (`Signals`), `sendfile`/`splice`, vectored `sendmsg`/`recvmsg`, typed `setsockopt`, `std::fs::logged::Logged` and `std::net::dns::Resolver`.
- **Proof modularity, dialect & native compiler levers**: `#[dialect(Rust)]`, `#[macro_derive]`, `core::marker::Brand`, `Model::{given, facts}`, `NAME-short_slices`, scoped `m-default_tactic`, `proofs/Impls.antt`, `ArcTail`, and native PGO (`profile`) / LTO (`whole_program`).
