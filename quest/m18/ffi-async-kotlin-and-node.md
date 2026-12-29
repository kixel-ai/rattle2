# [S] Async Kotlin coroutines and Node Promise bindings in snek ffi

## Goal

Extend `snek-ffi`'s Kotlin (`snek-ffi/src/kotlin.rs`) and Node (`snek-ffi/src/native.rs`) bindings with async task handles and cancellation matching `moq-ffi`'s contract:

- **Kotlin (JVM & Android API 26+):** map async task handles to `suspend` coroutines (`suspendCancellableCoroutine`), preserving JNI handle keep-alive fences (`reachabilityFence`) on Android API 26+ and cancelling the native task handle on coroutine cancellation.
- **Node (Node/Bun/Deno):** map async task handles to JS `Promise` + `AbortSignal` cancellation via Node-API thread-safe completion dispatch.

Non-goals: modifying [`rattle/ffi_runtime`](/rattle/ffi_runtime)'s core task state machine or C/C++ ABI (owned by [`/quest/m18/ffi-async-runtime-and-c-cpp.md`](/quest/m18/ffi-async-runtime-and-c-cpp.md)), or Python/Go/Swift async bindings (tracked in parallel sibling quests in `quest/m18/`).

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`): ✅ split Kotlin + Node async bindings into their own parallel `[S]` quest gated on [`/quest/m18/ffi-async-runtime-and-c-cpp.md`](/quest/m18/ffi-async-runtime-and-c-cpp.md) and [`/quest/m13/spike-direct-mir2llvm-ffi.md`](/quest/m13/spike-direct-mir2llvm-ffi.md) (rejected: bundling Kotlin/Node with Python/Go/Swift in one `[L]` quest).

1. **Kotlin `suspend` coroutines & JNI keep-alive (`snek-ffi/src/kotlin.rs`):**
   - Emit `suspend` functions using `suspendCancellableCoroutine` backed by the native task handle and callback-once JNI bridge, cancelling the native handle on `invokeOnCancellation`, preserving `Reference.reachabilityFence` / Android API 26+ handle keep-alive semantics, and releasing global JNI references cleanly on every completion/cancellation path.

2. **Node `Promise` & `AbortSignal` (`snek-ffi/src/native.rs`):**
   - Emit `Promise`-returning methods accepting an optional `AbortSignal`, wiring callback-once completion through Node-API thread-safe functions (`napi_threadsafe_function`) without holding references across environment teardown, and rejecting/cleaning up cleanly on abort races.

3. **Verification (proven vs tested):**
   - **Proven:** 64-bit Rattle MIR of `rattle/ffi_runtime`'s task state machine (already proved by [`/quest/m18/ffi-async-runtime-and-c-cpp.md`](/quest/m18/ffi-async-runtime-and-c-cpp.md)).
   - **Tested only:** Kotlin `java -Xcheck:jni` coroutine cancel-vs-complete and keep-alive race tests, Node/Bun/Deno `Promise` + `AbortSignal` race and ASan/TSan tests, and `just ci`.

## Required

- [Add proven async task runtime and C/C++ async handles in snek ffi](/quest/m18/ffi-async-runtime-and-c-cpp.md) - provides the proven `ffi_runtime` async task state machine and callback-once cancellation semantics
- [Spike direct mir2llvm FFI trampolines over pre-proved ffi_runtime](/quest/m13/spike-direct-mir2llvm-ffi.md) - settles whether Kotlin and Node bindings use generated `.rt` glue crates or direct `mir2llvm` trampolines

## Related

- [Node](/docs/snek-ffi.md#node) - documents the Node addon generator extended here
- [Async Python asyncio bindings and post-fork safety in snek ffi](/quest/m18/ffi-async-python-and-fork.md) - parallel sibling `m18` async quest
- [Async Go and Swift bindings with cancellation in snek ffi](/quest/m18/ffi-async-go-and-swift.md) - parallel sibling `m18` async quest
- [Replace 0.23 rust2-wasm and rust2-ffi plans with rattle2](https://github.com/moq-dev/moq/issues/13782) - downstream `moq-ffi` cutover

## Hosts

- linux - runs Kotlin (`java -Xcheck:jni`) and Node/Bun/Deno ASan/TSan suites
