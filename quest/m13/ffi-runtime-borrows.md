# [L] Prove the borrows that C keeps, and the threads of snek ffi

## Goal

What C may keep between two calls, a `&T` or a `&mut T` of a value in the library, and the thread that a value has to stay on, are decided by proven Rattle in place of `lend.rs`, `refs.rs` and `thread.rs` of [`snek-std`](/snek-std).

## Plan

- Put both into crates beside `rattle/ffi_runtime`, each under 1,000 lines, and leave the C ABI as it is.
- **Prove:**
  - A borrow whose lender was dropped, moved or used exclusively fails with its `Status`, and reads nothing of the lender.
  - Two uses of overlapping values never run at once, unless both only read.
  - A node is used again only once no use can still name it. Its epoch has 51 bits, so say what holds when it wraps, or prove that it can't.
  - A value that isn't `Send` is only used and dropped on its thread, and one whose thread ended is leaked, as today.
- `refs.rs` reads nodes that another thread may free, as a sequence lock does. If that can't be proven at a fair price, a lock for each node is fine: measure it, and prefer the simpler one.
- `tests/models` and `tests/runtime` stay until a proof says the same, as with the handles.

## Required

- [The handles and buffers of snek ffi in Rattle](/quest/m13/ffi-runtime-handles.md) - has the borrow state that these build on

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
