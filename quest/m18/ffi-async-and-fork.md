# [L] Async tasks, cancellation dispatch, and fork safety in snek ffi

## Goal

`snek ffi` supports async FFI calls across all eight native languages (C, C++, Python, Kotlin, Swift, Go, Node, React Native) with the exact lifetime and cancellation contracts `moq-ffi` requires: non-null task handles, callback-once delivery carrying `bool cancelled` on a configurable dispatcher, deterministic runtime shutdown, and Python post-`fork` safety.

Non-goals: porting `tokio` into Rattle, or modifying `moq-dev/moq` directly (tracked in [moq-dev/moq#13782](https://github.com/moq-dev/moq/issues/13782)).

## Plan

Decided 2026-12-25: ✅ extend `snek ffi` with async task/cancellation and fork safety so `moq-ffi` cuts directly from UniFFI to `snek ffi` without adopting `rust2-ffi` (rejected: migrating `moq-ffi` to `rust2-ffi` in `0.23`).

- **Proven task & callback-once state machine (Rattle runtime):**
  - Extend `rattle/ffi_runtime` with a proven task state machine guaranteeing every started async call completes its callback **exactly once** (carrying `bool cancelled`, releasing `user_data`, and destroying any result or error value when cancelled concurrently with completion — matching Go's `cancelled-result` contract).
  - Expose runtime lifecycle hooks (`*_shutdown` draining active callbacks before host runtime teardown such as CPython `atexit`, and lock-free atomic `*_started` for post-`fork` checks).
- **Per-language async & lifetime bindings (ported/adapted from the contracts in `moq` `0.23/ffi-exporter.md`):**
  - **C / C++**: every async call returns a non-null task handle, invoking `<Function>Callback(user_data, cancelled, error, value)` on the configured dispatcher (`set_dispatcher`).
  - **Python**: prefer the running asyncio event loop; after `os.fork()` on a started runtime, every new call raises `RuntimeError`, releasing inherited handles is a no-op, and exit hooks skip shutdown so the child exits cleanly.
  - **Go**: racing `Close` returns `ErrClosed` instead of panicking; cancelled calls destroy completed results and errors and return `context.Canceled`.
  - **Kotlin / Swift / Node / React Native**: map task handles to `suspend` coroutines (keeping JNI handle keep-alive fences on Android API 26+), Swift `async throws` with task cancellation, and JS `Promise` / `AbortSignal`.
- **Verification:**
  - Exercise concurrent completion-vs-cancellation races, dispatcher teardown, and Python `fork` tests under ASan and TSan across C, C++, Python, Go, Kotlin, Swift, Node, and React Native.
  - Verify callback-once delivery, zero leaks on concurrent cancel-vs-complete under ASan/TSan, and post-`fork` `RuntimeError` + clean child exit directly in the language test suites (alongside Rattle's proof of the task state machine).

## Required

- [Write the C functions of snek ffi in Rattle](/quest/m13/ffi-glue-c.md) - establishes the proven Rattle C ABI glue
- [Python and Kotlin by snek ffi](/quest/m13/ffi-python-and-kotlin.md) - provides the Python and Kotlin generators to extend with async/fork
- [Swift by snek ffi](/quest/m13/ffi-swift-and-go.md) - provides the Swift and Go generators to extend with async/cancellation
- [Node and React Native by snek ffi](/quest/m13/ffi-node-and-react-native.md) - provides the Node and React Native generators to extend with async/Promise

## Related

- [Replace 0.23 rust2-wasm and rust2-ffi plans with rattle2](https://github.com/moq-dev/moq/issues/13782) - downstream `moq-ffi` cutover waiting on `snek ffi` v2
- [Link foreign Rust staticlib drivers behind Rattle FFI facades in snek ffi](/quest/m18/ffi-foreign-drivers.md) - companion foreign-driver seam for `moq-ffi`

## Hosts

- linux - proving the async task runtime requires x86-64 Linux; Apple targets tested on macOS
- x86_64
