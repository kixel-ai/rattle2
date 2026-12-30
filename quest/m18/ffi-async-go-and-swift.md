# [S] Async Go and Swift bindings with cancellation in snek ffi

## Goal

Extend `snek-ffi`'s Go (`snek-ffi/src/go.rs`) and Swift (`snek-ffi/src/swift.rs`) bindings — both of which wrap the C header emitted by [`ffi_runtime::task`](/rattle/ffi_runtime/src/task.rt) — with async task handles and cancellation matching `moq-ffi`'s contract:

- **Go:** `context.Context` cancellation destroys any racing completed result or error and returns `context.Canceled`, and racing `Close` returns `ErrClosed` instead of panicking.
- **Swift:** `async throws` methods bridge structured Swift task cancellation (`withTaskCancellationHandler`) to the native task handle without leaking continuations or handles.

Non-goals: modifying [`rattle/ffi_runtime`](/rattle/ffi_runtime)'s core task state machine or C/C++ ABI (owned by [`ffi_runtime::task`](/rattle/ffi_runtime/src/task.rt)), or Python/Kotlin/Node async bindings (tracked in parallel sibling quests in `quest/m18/`).

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`): ✅ split Go + Swift async bindings into their own parallel `[S]` quest gated on [`ffi_runtime::task`](/rattle/ffi_runtime/src/task.rt) and [the direct trampoline spike](/docs/direct-mir2llvm-ffi-spike.md) (rejected: bundling Go/Swift with Python/Kotlin/Node in one `[L]` quest).

1. **Go async & `Close` race semantics (`snek-ffi/src/go.rs`):**
   - Generate `context.Context`-taking Go wrappers over the C async task handles and callback trampoline (`cgo`), cancelling the native task handle when `ctx.Done()` fires.
   - Ensure racing `Close` on a handle returns `ErrClosed` rather than panicking, and when a call is cancelled concurrently with completion, destroy the completed result or error cleanly and return `context.Canceled`.

2. **Swift `async throws` & structured cancellation (`snek-ffi/src/swift.rs`):**
   - Generate `async throws` Swift methods backed by `withTaskCancellationHandler` + checked continuation over the C async task handle and callback-once trampoline, guaranteeing the continuation resumes exactly once and the native task handle is cancelled/released on Swift task cancellation.

3. **Verification (proven vs tested):**
   - **Proven:** 64-bit Rattle MIR of `rattle/ffi_runtime`'s task state machine (already proved by [`ffi_runtime::task`](/rattle/ffi_runtime/src/task.rt)).
   - **Tested only:** Go concurrent cancel-vs-complete and racing-`Close` tests under `go test -race` + ASan on Linux, Swift `async throws` cancellation/race tests on macOS, and `just ci`.

## Related

- [Direct mir2llvm FFI trampoline spike](/docs/direct-mir2llvm-ffi-spike.md) - settled as no-go for a cutover, so bindings stay on generated `.rt` glue
- [Async Python asyncio bindings and post-fork safety in snek ffi](/quest/m18/ffi-async-python-and-fork.md) - parallel sibling `m18` async quest
- [Async Kotlin coroutines and Node Promise bindings in snek ffi](/quest/m18/ffi-async-kotlin-and-node.md) - parallel sibling `m18` async quest
- [Replace 0.23 rust2-wasm and rust2-ffi plans with rattle2](https://github.com/moq-dev/moq/issues/13782) - downstream `moq-ffi` cutover

## Hosts

- linux - runs Go `-race` and ASan async suites
- macos - runs Swift `async throws` cancellation suites
