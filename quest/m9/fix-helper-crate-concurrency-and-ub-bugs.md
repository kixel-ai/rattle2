# [S] Fix Worker Bell thread-pinning hang, record data race UB, Track foreign-reader corruption, and native UDP/TLS bugs

## Goal

Close verified concurrency, `unsafe` UB, and protocol-glue bugs in `snek`'s permanent helper crates:

1. **[`worker/src/bell.rs`](/worker/src/bell.rs#L12-L38) & [`worker/src/queue.rs`](/worker/src/queue.rs#L47):**
   - `Worker` auto-implements `Send`, yet `Bell::sleep()` permanently pins `self.sleeper: OnceLock<Thread>` to the first thread that calls `wait()`. Moving a `Worker` to another thread in safe Rust causes all future `Bell::ring()` calls to unpark the old thread while the new thread sleeps until `most` elapses (hanging indefinitely for large `most`).
   - Also `queue.rs:47` calls `room.max(1).next_power_of_two()`, which panics on overflow for `room > (usize::MAX >> 1) + 1` despite the crate's `#![deny(clippy::panic, clippy::arithmetic_side_effects)]` intent.
2. **[`record/src/choosing.rs`](/record/src/choosing.rs#L45-L56):**
   - Constructs an immutable `&[u64]` via `slice::from_raw_parts` over LLVM profile counters that another thread may concurrently increment (data race UB), and invokes `slice::from_raw_parts(null, 0)` UB if a binary has 0 counters and `__llvm_profile_begin_counters()` returns null.
3. **[`track/src/lib.rs`](/track/src/lib.rs#L111-L118):**
   - `Tracks::close_reader(&mut self, reader: Reader)` does not check that `reader` belongs to `self`: passing a `Reader` from another `Tracks` instance clears a live waker slot and pushes it onto `self.free`, aliasing two live readers onto one slot (persistent lost wakeups).
   - Even for a valid `Reader`, `close_reader` calls `self.wake()` at line 113 *before* clearing `*waker = None` at line 115, spuriously waking the closed reader's own waker.
4. **[`native/src/udp.c`](/native/src/udp.c#L35-L38,L111-L125,L146-L151,L181-L188) & [`native/src/tls.rs`](/native/src/tls.rs#L212-L246,L307-L313):**
   - `snek_udp_send()` chooses `IP_TOS` vs `IPV6_TCLASS` by inspecting `it->address` even when `port == 0` (connected socket where `address` is unused/zeroed), sending the wrong ECN cmsg on connected dual-stack IPv4-mapped IPv6 sockets.
   - `snek_udp_receive()` never checks `MSG_CTRUNC` (silently delivering a coalesced multi-packet GRO buffer as one giant datagram if `UDP_GRO` cmsg is truncated) and casts `int size` to `(uint16_t)size` without checking `0 <= size <= UINT16_MAX`.
   - Server `Session::confirm()` in `native/src/tls.rs` drops `self.tls` without preserving `peer_params` and `early_data_accepted`, silently returning `&[]`/`false`/`None` post-confirm on servers while remaining populated on clients.

Non-goals: rewriting `worker`/`track`/`native` architectures or modifying frozen shadow ports.

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` read-only bug hunt):
- ✅ Preserve `Worker: Send` by updating `Bell`'s sleeping `Thread` safely on every `sleep()` (e.g. a small `Mutex<Option<Thread>>` or atomic-guarded thread slot) rather than pinning `OnceLock<Thread>`, fix `choosing.rs` with atomic reads + empty/null guard, tag `track::Reader` with its owning `Tracks` ID and clear its waker before `wake()`, and fix the `native` UDP/TLS bugs with unit tests (rejected: making `Worker: !Send`; leaving `choosing.rs` on `&[u64]` data race).

1. **Fix [`worker/src/bell.rs`](/worker/src/bell.rs) & [`worker/src/queue.rs`](/worker/src/queue.rs):**
   - Update `Bell` so `sleep()` records the current `Thread` on each call (clearing or replacing any previous thread safely under synchronization with `ring()`), and add a cross-thread `Worker` move + `wait`/`ring` regression test in `worker/tests/`.
   - Handle large `room` in `queue.rs:47` without panicking (saturating / returning an error / capping cleanly).

2. **Fix [`record/src/choosing.rs`](/record/src/choosing.rs):**
   - Guard `start == end || start.is_null()` before pointer arithmetic, and read counters via `AtomicU64::load(Ordering::Relaxed)` (or `(&*(start as *const AtomicU64))` over validated non-null length) instead of creating `&[u64]` over concurrently mutated memory.

3. **Fix [`track/src/lib.rs`](/track/src/lib.rs):**
   - Assign each `Tracks` instance a monotonic `u64` ID stored on each `Reader` and assert/fail closed in `close_reader` (and any other `Reader`-taking method) when `reader.owner != self.id`.
   - Clear `*waker = None` *before* calling `self.wake()` in `close_reader`, and add regression tests for both foreign-reader rejection and no spurious wake on close.

4. **Fix [`native/src/udp.c`](/native/src/udp.c) & [`native/src/tls.rs`](/native/src/tls.rs):**
   - Track socket address family (or `getpeername`/explicit flag) for ECN option selection when `port == 0` on connected sockets; enlarge `union control` / check `MSG_CTRUNC` and bounds-check `0 <= size <= UINT16_MAX` in `snek_udp_read_control`.
   - Save `peer_params` and `early_data_accepted` on `Session` in `native/src/tls.rs::confirm()` before dropping `self.tls`, and add server post-confirm tests in `native/tests/`.
