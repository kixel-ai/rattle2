# [M] Add proven async task runtime and C/C++ async handles in snek ffi

## Goal

Add the foundational async FFI runtime and C/C++ async contract required for `moq-ffi` to cut directly from UniFFI to `snek ffi`:

1. Extend [`rattle/ffi_runtime`](/rattle/ffi_runtime) with a proven async task and callback-once state machine plus runtime lifecycle hooks (`*_shutdown` draining active callbacks before host runtime teardown, and lock-free atomic `*_started` for post-`fork` detection).
2. Wire async task handles, `set_dispatcher`, and callback-once delivery carrying `bool cancelled` across `snek-ffi`'s shared IR (`ir.rs`, `abi.rs`, `collect.rs`) and C/C++ generators (`header.rs`, `cpp.rs`), verified under ASan and TSan for concurrent completion-vs-cancellation races and dispatcher teardown.

Non-goals: porting `tokio` into Rattle, implementing per-language async bindings for Python/Go/Swift/Kotlin/Node (split into three parallel `[S]` quests gated on this contract and [`/quest/m13/spike-direct-mir2llvm-ffi.md`](/quest/m13/spike-direct-mir2llvm-ffi.md)), or modifying `moq-dev/moq` directly (tracked in [moq-dev/moq#13782](https://github.com/moq-dev/moq/issues/13782)).

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`): ✅ split the former `[L]` `ffi-async-and-fork.md` into this immediately unblocked `[M]` runtime + C/C++ contract quest and three parallel `[S]` per-language async codegen quests (`ffi-async-python-and-fork.md`, `ffi-async-go-and-swift.md`, `ffi-async-kotlin-and-node.md`) gated on this contract and [`/quest/m13/spike-direct-mir2llvm-ffi.md`](/quest/m13/spike-direct-mir2llvm-ffi.md) (rejected: keeping all seven languages bundled in one `[L]` quest blocked behind `retire-moq-auth`).
Decided 2026-12-25: ✅ extend `snek ffi` with async task/cancellation and fork safety so `moq-ffi` cuts directly from UniFFI to `snek ffi` without adopting `rust2-ffi` (rejected: migrating `moq-ffi` to `rust2-ffi` in `0.23`).

1. **Proven task & callback-once state machine in [`rattle/ffi_runtime`](/rattle/ffi_runtime):**
   - Implement and prove a task handle state machine guaranteeing every started async call completes its callback **exactly once** (passing `bool cancelled`, releasing `user_data`, and destroying any completed result or error value when cancelled concurrently with completion — matching Go's `cancelled-result` contract).
   - Expose proven runtime lifecycle hooks: `*_shutdown` (draining active callbacks deterministically before host runtime teardown such as CPython `atexit`) and lock-free atomic `*_started` (for post-`fork` safety checks in Python).
   - Keep the `ffi_runtime` task state machine and C ABI surface independent of whether downstream language bindings use generated `.rt` glue crates or direct `mir2llvm` trampolines ([`/quest/m13/spike-direct-mir2llvm-ffi.md`](/quest/m13/spike-direct-mir2llvm-ffi.md)).

2. **Shared `snek-ffi` async IR & C/C++ bindings (`snek-ffi/src/{ir,abi,collect,header,cpp}.rs`):**
   - Represent async FFI calls and their cancellation/callback signatures in `snek-ffi`'s IR and `api.json` lock format (`snek-ffi/src/lock.rs`).
   - Emit C and C++ async APIs where every async call returns a non-null task handle, accepts a cancellable handle lifecycle, and invokes `<Function>Callback(user_data, cancelled, error, value)` on the configured dispatcher (`set_dispatcher`).

3. **Verification (proven vs tested):**
   - **Proven:** 64-bit Rattle MIR of [`rattle/ffi_runtime`](/rattle/ffi_runtime)'s task state machine (callback-once transitions, cancel-vs-complete cleanup, shutdown drain, and panic/overflow freedom).
   - **Tested only:** `snek-ffi` C/C++ codegen, `mir2llvm` lowering, and concurrent completion-vs-cancellation race, zero-leak, and dispatcher-teardown tests in C and C++ under ASan and TSan. Run `just mir --upload ffi_runtime` and `just ci`.

## Related

- [Async Python asyncio bindings and post-fork safety in snek ffi](/quest/m18/ffi-async-python-and-fork.md) - downstream parallel Python async + fork quest
- [Async Go and Swift bindings with cancellation in snek ffi](/quest/m18/ffi-async-go-and-swift.md) - downstream parallel Go/Swift async quest
- [Async Kotlin coroutines and Node Promise bindings in snek ffi](/quest/m18/ffi-async-kotlin-and-node.md) - downstream parallel Kotlin/Node async quest
- [Link foreign Rust staticlib drivers behind Rattle FFI facades in snek ffi](/quest/m18/ffi-foreign-drivers.md) - companion foreign-driver seam for `moq-ffi`
- [Spike direct mir2llvm FFI trampolines over pre-proved ffi_runtime](/quest/m13/spike-direct-mir2llvm-ffi.md) - informs downstream per-language glue strategy
- [Replace 0.23 rust2-wasm and rust2-ffi plans with rattle2](https://github.com/moq-dev/moq/issues/13782) - downstream `moq-ffi` cutover waiting on `snek ffi` v2

## Hosts

- linux - proves `rattle/ffi_runtime` on `x86_64` or `aarch64` Linux and runs C/C++ ASan/TSan race suites
