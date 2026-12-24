# [M] Investigate promise, Condvar::listen, Scope::defer and thread-locals

## Goal

Determine where Rattle's total waiting and thread-coordination primitives (`std::sync::promise` including `Promise::spawn`, `Condvar::listen` → `Listener`, `acquiring`/`releasing` + `OnAccount`, `std::thread::Scope::defer` / `Deferred`, `spawn_detached`/`spawn_endless`/`join`, and ordered `os::thread_local!` / `access::thread_local!`) improve `wait`, `hls`, `fanout`, `worker`, `native_relay` or `kio`.

## Plan

- **Total waiting (`promise` & `Condvar::listen`)**: compare `std::sync::promise` (`Brand`, `Promise`, `Waiter`, `Flag`, `Promise::spawn`) and `Condvar::listen` against our `rattle/wait` and `rattle/hls` designs. Prototype one leveled-lock wait path with `Condvar::listen` (translated via `mir2rs`) and one total cross-thread handoff with `Promise::spawn` (native Rattle).
- **Custom debt transfer (`acquiring`/`releasing` + `OnAccount`)**: check whether helper functions and callbacks in `wait`, `hls`, or `moq-hls` export can carry lock/promise debt cleanly instead of inlining lock scopes.
- **Scoped worker pools (`std::thread::Scope::defer`)**: investigate borrowing `'env` data (shared slab/config/tables) into long-lived relay/transcode worker threads in `native_relay` without `Arc` overhead or refcount bouncing.
- **Ordered thread-locals (`os::thread_local!` with `#[thread_local(uses(..))]` & `access::thread_local!`)**: investigate per-worker slab caches, scratch arenas and metrics counters in native Rattle binaries with proved teardown order and destructor-safe access.
- Document which primitives translate via `mir2rs` vs require native Rattle binaries, measure overhead vs `Arc`/channels, and file follow-up quests for worthwhile adoptions.

## Related

- [Port and prove moq-hls's export](/quest/m11/moq-media-packaging/hls-export.md) - leveled locks vs single-owner design
- [Relay cluster links, handoff and shutdown](/quest/m11/moq-edge-protocols-and-relay/relay-handoff.md) - graceful worker drain and shutdown

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
