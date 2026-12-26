# [XS] Scope Python FFI allocation hook to the measuring thread

## Goal

[`snek-ffi/python/allocations.c`](/snek-ffi/python/allocations.c) counts only allocations made on the thread that called `start()`, concurrent threads cannot race hook installation or clobber another thread's measurement, [`snek-ffi/python/test.py`](/snek-ffi/python/test.py) reports large-allocation counts and byte equality separately while keeping both strict, and a regression test verifies another thread's `moq_wire.Bytes.view(data).clone()` does not increment the measuring thread's count — resolving [#453](https://github.com/kixel-ai/rattle2/issues/453).

Non-goals: changing Python FFI runtime semantics or relaxing any allocation or round-trip assertion in `test_stays`.

## Plan

- **Thread-scoped C hook ([`snek-ffi/python/allocations.c`](/snek-ffi/python/allocations.c)):**
  - Replace process-wide `static size_t counts[2], least_large` with `_Thread_local` state (`counts[2]`, `least_large`, and `is_active`) plus `void stop(void)` that clears `is_active = 0`, matching Go's `#282` fix in [`snek-ffi/go/heap/heap.go`](/snek-ffi/go/heap/heap.go) so allocations outside an active window on the same thread or on any other thread are ignored.
  - Guard `__sanitizer_install_malloc_and_free_hooks(allocates, frees)` with a thread-safe one-time initializer (`pthread_once` or an atomic state transition) so concurrent calls to `start()` under free-threaded CPython cannot race hook installation.
  - Keep `start(size_t least)` resetting only the calling thread's counters and setting `is_active = 1`, and `count(int is_large)` returning only the calling thread's counter.
- **Python harness, separate diagnostics, and cross-thread regression ([`snek-ffi/python/test.py`](/snek-ffi/python/test.py)):**
  - In `Allocations.__call__`, wrap `yield` in `try ... finally: self.library.stop()` so an early exception never leaves the calling thread armed, and keep separate diagnostics for total allocations and large allocations.
  - In `stays()`, split the combined `moq_wire.write` assertion (`assert allocates.library.count(1) == 1 and again == written` at line 204) into two separate strict assertions — one reporting observed vs expected large allocations (with `start`/`stop` in `try ... finally`) and one asserting `again == written`.
  - Add a regression test (mirroring `TestCountsOwnThread` in [`snek-ffi/go/uses_test.go`](/snek-ffi/go/uses_test.go)): spawn a worker thread synchronized with events/barriers so the worker performs `moq_wire.Bytes.view(data).clone()` (and optionally calls `start()`/`stop()` of its own) strictly inside the main thread's active measurement window; assert the main thread records `count(1) == 0` for the worker's clone and `count(1) == 1` when the main thread runs `clone()` itself.
- **Verification (tested only; test harness code, no Rattle proof):**
  - Run `snek-ffi/python/test.sh stays` and `snek-ffi/python/test.sh` across GIL (CPython 3.11/3.15) and free-threaded (CPython 3.15t) builds under ASan with both `PYTHONMALLOC=malloc` and `PYTHONMALLOC=pymalloc` (including ARM64 Linux if available, where `#453` was reproduced), plus `just ci`.

## Closes

- [Python FFI allocation test counts allocations made by unrelated threads](https://github.com/kixel-ai/rattle2/issues/453)

## Related

- [Diagnose and fix free-threaded Python FFI watchdog exhaustion](https://github.com/kixel-ai/rattle2/pull/468) - sibling test-harness reliability fix in `snek-ffi/python/test.py`
- [Write Python's extension in Rattle](https://github.com/kixel-ai/rattle2/pull/427) - edits other tests in `snek-ffi/python/test.py` (does not touch `allocations.c` or `test_stays`)
