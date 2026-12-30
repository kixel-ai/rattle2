# [S] Async Python asyncio bindings and post-fork safety in snek ffi

## Goal

Extend `snek-ffi`'s Python binding (`snek-ffi/src/python.rs` and the settled `m13` trampoline/glue path) with async calls integrated with `asyncio` and deterministic post-`os.fork()` safety matching `moq-ffi`'s contract: prefer the running `asyncio` event loop, bridge coroutine cancellation to the underlying task handle, and after `os.fork()` on a started runtime raise `RuntimeError` on every new call, make releasing inherited handles a no-op, and skip shutdown in exit hooks so the child exits cleanly.

Non-goals: modifying [`rattle/ffi_runtime`](/rattle/ffi_runtime)'s core task state machine or C/C++ ABI (owned by [`ffi_runtime::task`](/rattle/ffi_runtime/src/task.rt)), or Go/Swift/Kotlin/Node async bindings (tracked in parallel sibling quests in `quest/m18/`).

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`): ✅ split Python async + post-`fork` safety into its own parallel `[S]` quest gated on [`ffi_runtime::task`](/rattle/ffi_runtime/src/task.rt) and [the direct trampoline spike](/docs/direct-mir2llvm-ffi-spike.md) so Python codegen builds directly on the settled `m13` glue architecture without rework (rejected: implementing Python async glue ahead of PR #643's glue spike).

1. **`asyncio` integration & cancellation (`snek-ffi/src/python.rs`):**
   - Emit async Python methods that prefer the running `asyncio` event loop, schedule callback-once resolution back onto that loop safely across threads (`call_soon_threadsafe`), and cancel the native task handle when the Python coroutine/future is cancelled (destroying any racing completed result or error without leaking Python references or native handles).
   - Drain active callbacks cleanly via `*_shutdown` during interpreter teardown (`atexit`) without deadlocking the GIL or free-threaded `abi3t` runtime.

2. **Post-`os.fork()` safety:**
   - Track the starting PID alongside the lock-free atomic `*_started` hook from [`ffi_runtime::task`](/rattle/ffi_runtime/src/task.rt).
   - After `os.fork()` on a started runtime, ensure every new FFI call in the child raises `RuntimeError`, finalizers/drops on inherited handles are no-ops (avoiding corrupted inherited locks/allocators), and `atexit` skips `*_shutdown` so the forked child exits cleanly.

3. **Verification (proven vs tested):**
   - **Proven:** 64-bit Rattle MIR of `rattle/ffi_runtime`'s task state machine and lifecycle hooks (already proved by [`ffi_runtime::task`](/rattle/ffi_runtime/src/task.rt)).
   - **Tested only:** Python `asyncio` completion, concurrent cancel-vs-complete races, `atexit` drain, and `os.fork()` child `RuntimeError` + clean-exit tests under ASan/TSan on `cp311-abi3`, `cp315-abi3`, and free-threaded `cp315-abi3t` via `just ci`.

## Related

- [Direct mir2llvm FFI trampoline spike](/docs/direct-mir2llvm-ffi-spike.md) - settled as no-go for a cutover, so bindings stay on generated `.rt` glue
- [Async Go and Swift bindings with cancellation in snek ffi](/quest/m18/ffi-async-go-and-swift.md) - parallel sibling `m18` async quest
- [Async Kotlin coroutines and Node Promise bindings in snek ffi](/quest/m18/ffi-async-kotlin-and-node.md) - parallel sibling `m18` async quest
- [Replace 0.23 rust2-wasm and rust2-ffi plans with rattle2](https://github.com/moq-dev/moq/issues/13782) - downstream `moq-ffi` cutover

## Hosts

- linux - runs Python `abi3`/`abi3t` ASan/TSan and `os.fork()` suites
