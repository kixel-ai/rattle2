# [M] Free handle values on last Held release instead of leaking on free-during-hold

## Goal

Stop [`rattle/ffi_runtime`](/rattle/ffi_runtime) from leaking the handle block and its value when C calls `free` while a `T_hold` loan is still active: count each active `Held` loan as an owner on the handle block and carry a type-erased drop function so `Held::end` receives `End::Gone` and frees both the value and block once the last hold releases (replacing `End::Busy` -> `Handle::leak`), prove the updated ownership and liveness invariants in AnTT, refresh MIR, update the header docs, and enable LeakSanitizer-verified free-during-hold coverage in [`snek-ffi/replay/handles.c`](/snek-ffi/replay/handles.c).

Non-goals: optimizing handle lock fast paths or replacing `T_hold`'s `Box` allocation (owned by [`ffi-runtime-fast-handle-calls`](/quest/m13/ffi-runtime-fast-handle-calls.md)).

## Plan

Follow-up of [PR #333](https://github.com/kixel-ai/rattle2/pull/333) (`quest/m13/ffi-glue-c.md`).

Decided 2026-12-25:
- ✅ Count active `Held` loans as owners alongside `Keep` on the handle block and store a type-erased drop hook so the last `Held::end` cleanly drops the inner value and frees the block on `End::Gone` (restoring the leak-free guarantee Rust's `snek-std` runtime previously had) (rejected: permanently leaking handles freed while a `T_hold` is live; rejected: making `T_hold` typed per concrete `T` across every C API).

Implementation:

- **Owner-counted holds and type-erased drop in [`rattle/ffi_runtime`](/rattle/ffi_runtime):**
  - Update [`rattle/ffi_runtime/src/handle.rt`](/rattle/ffi_runtime/src/handle.rt), [`rattle/ffi_runtime/src/loan.rt`](/rattle/ffi_runtime/src/loan.rt), [`rattle/ffi_runtime/src/owners.rt`](/rattle/ffi_runtime/src/owners.rt), [`rattle/ffi_runtime/src/block.rt`](/rattle/ffi_runtime/src/block.rt), and `rattle/ffi_runtime/src/call.rt` (added by [`ffi-glue-c`](/quest/m13/ffi-glue-c.md)) so creating a `Held` increments the block's owner count (matching `Keep`) and releasing it via `Held::end` decrements the owner count, returning `End::Gone` when it was the final owner.
  - Attach a type-erased destructor/drop function (matching Rattle's proven safe/linear FFI boundary rules — no forged addresses or unchecked casts in glue bodies) so `Held::end` can drop the stored `T` and reclaim the block when `End::Gone` fires after `free` already ran, removing the `Handle::leak` path on `End::Busy`.
  - Update [`rattle/ffi_runtime/proofs`](/rattle/ffi_runtime/proofs), `snek-ffi/src/rattle.rs` (added by [`ffi-glue-c`](/quest/m13/ffi-glue-c.md)), the checked-in C glue crates, and [`snek-ffi/src/header.rs`](/snek-ffi/src/header.rs) (updating the `"End each {library}_hold of a value before you free"` contract note) so Rattle proves no double-free, no use-after-free, and exact owner accounting across concurrent `free` and `Held::end`.
  - Refresh and upload MIR via `just mir --upload` on x86-64 Linux.
- **LeakSanitizer replay coverage & verification (proven vs tested):**
  - **Proven:** `rattle/ffi_runtime` and regenerated C glue crates at 64-bit Rattle MIR (`#![never_panics]`, `#![total]`, handle ownership and borrow/loan state machine invariants). **Tested only:** `mir2llvm` codegen, type-erased drop execution across C/C++/Go, and LeakSanitizer/AddressSanitizer checks.
  - Enable the free-during-hold test case in [`snek-ffi/replay/handles.c`](/snek-ffi/replay/handles.c) (and [`snek-ffi/replay/handles.cpp`](/snek-ffi/replay/handles.cpp) if applicable) under AddressSanitizer + LeakSanitizer to verify the value and handle block are freed with zero leaked bytes when `T_hold` ends after `free`.
  - Run `just ci` on x86-64 Linux (`snek-ffi-c`, `snek-ffi-libraries`, `snek-ffi-python`, `prove`).

## Required

- [Write the C functions of snek ffi in Rattle](/quest/m13/ffi-glue-c.md) - introduces `rattle/ffi_runtime/src/call.rt` and wires C glue to `ffi_runtime`

## Closes

- [ffi_runtime: a handle that C frees during a use leaks its value](https://github.com/kixel-ai/rattle2/issues/341)

## Related

- [Optimize ffi_runtime handle lock fast paths and stack-allocated T_hold](/quest/m13/ffi-runtime-fast-handle-calls.md) - sequenced after this quest so `Held`'s final owner-count and drop-hook layout is settled before sizing stack hold storage

## Hosts

- linux - proving `rattle/ffi_runtime` and C glue crates and uploading MIR requires Rattle on x86-64 Linux
- x86_64
