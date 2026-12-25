# [M] Optimize ffi_runtime handle lock fast paths and stack-allocated T_hold

## Goal

Close the ~20 ns / ~100-instruction per-call gap introduced when C glue moved from Rust `snek-std` to proven [`rattle/ffi_runtime`](/rattle/ffi_runtime) (measured at 32 ns / 185 insns vs 12 ns / 85 insns for a field read, 33 ns / 205 insns vs 12 ns / 104 insns for a byte borrow, and 62 ns / 385 insns vs 26 ns / 304 insns for create+free) by adding a proven atomic uncontended shared-reader fast path, reading `Copy` fields under the single check lock, and placing `T_hold`'s `Held` in C caller-supplied stack room instead of a heap `Box`.

Non-goals: porting BRAVO's multi-thread reader table (deferred until a crate actually exhibits high multi-thread contention on one handle) or changing free-during-hold leak semantics (owned by [`ffi-runtime-free-during-hold`](/quest/m13/ffi-runtime-free-during-hold.md)).

## Plan

Follow-up of [PR #333](https://github.com/kixel-ai/rattle2/pull/333) (`quest/m13/ffi-glue-c.md`).

Decided 2026-12-25:
- ✅ Land all three targeted single-handle optimizations in `rattle/ffi_runtime` and `snek-ffi` (uncontended atomic shared-reader fast path for scoped `&` calls, single-lock `Copy` field getters, and C-stack `{library}_hold` storage replacing `Box`), proving every changed invariant in AnTT and deferring BRAVO's sharded reader table until multi-thread contention is actually observed (rejected: restoring BRAVO's full sharded reader table upfront without a multi-threaded handle workload; rejected: leaving every FFI handle call taking the mutex twice and heap-allocating `Held`).
- ✅ Sequence this quest strictly after [`ffi-runtime-free-during-hold`](/quest/m13/ffi-runtime-free-during-hold.md) (so `Held`'s final owner-count and type-erased drop fields are settled once before sizing stack storage and avoiding duplicate `loan.rt` / glue proofs) and expose an exact-sized opaque aligned C struct for caller-allocated `{library}_hold` storage, relying on `<library>_contract` (which already hashes the generated header and `std.h`) and compile-time size/alignment checks to reject any ABI mismatch (rejected: keeping `uintptr_t` + heap `Box` and skipping stack storage; rejected: reserving a fixed oversized byte buffer on the stack when `<library>_contract` already requires header-matched callers).

Implementation:

- **Atomic uncontended shared-reader fast path ([`rattle/ffi_runtime/src/gate.rt`](/rattle/ffi_runtime/src/gate.rt), [`rattle/ffi_runtime/src/node.rt`](/rattle/ffi_runtime/src/node.rt), [`rattle/ffi_runtime/src/object.rt`](/rattle/ffi_runtime/src/object.rt)):**
  - For a scoped `&` borrow that ends within the C call, track active shared readers via an atomic counter beside the node's lock and fall back to acquiring the mutex only when an exclusive user or waiter is present, keeping the proven exclusion/epoch invariants intact.
- **Single-lock `Copy` field getters (`rattle/ffi_runtime/src/call.rt`, [`snek-ffi`](/snek-ffi)):**
  - Let generated `Copy` field getters read the field under the check lock (or atomic fast path) in a single critical section instead of locking to begin and locking again to end.
- **C-stack hold room replacing `Box` ([`rattle/ffi_runtime/src/loan.rt`](/rattle/ffi_runtime/src/loan.rt), `snek-ffi/src/rattle.rs`, [`snek-ffi/src/header.rs`](/snek-ffi/src/header.rs), [`snek-ffi/src/cpp.rs`](/snek-ffi/src/cpp.rs), [`snek-ffi/src/go.rs`](/snek-ffi/src/go.rs), [`snek-std/include/snek/std.hpp`](/snek-std/include/snek/std.hpp)):**
  - Replace `{library}_hold`'s heap `Box` allocation for `Held` with an opaque caller-allocated C struct (verified by layout/alignment checks) so `Held` lives directly in C/C++/Go's stack frame without a heap allocation per hold.
- **Proofs, MIR, and benchmarks (proven vs tested):**
  - **Proven:** all modified `rattle/ffi_runtime` state-machine / atomic-fast-path / loan invariants and regenerated C glue crates at 64-bit Rattle MIR (`just mir --upload`). **Tested only:** `mir2llvm` codegen, C/C++/Go ABI layout agreement on stack `T_hold`, ASan/TSan replays, and microbenchmarks.
  - Measure and report before/after ns and instruction counts (via `swole` / the benchmark used in [#342](https://github.com/kixel-ai/rattle2/issues/342)) for: (1) read a field of a value, (2) borrow the bytes of a value, and (3) make a handle and free it.
  - Run `just ci` on x86-64 Linux.

## Required

- [Write the C functions of snek ffi in Rattle](/quest/m13/ffi-glue-c.md) - introduces the Rattle C glue and `rattle/ffi_runtime/src/call.rt` being optimized
- [Free handle values on last Held release instead of leaking on free-during-hold](/quest/m13/ffi-runtime-free-during-hold.md) - settles `Held`'s owner-count and drop-hook layout in `loan.rt` and C glue before sizing stack-allocated hold storage

## Closes

- [ffi_runtime: a use of a handle takes its lock twice, about 20 ns of each call](https://github.com/kixel-ai/rattle2/issues/342)

## Hosts

- linux - proving `rattle/ffi_runtime` and C glue crates, uploading MIR, and running `swole` benchmarks requires x86-64 Linux
- x86_64
