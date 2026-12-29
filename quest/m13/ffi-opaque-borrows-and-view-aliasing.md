# [M] Replace forgeable FFI borrow handles and close unchecked View aliasing across C, C++, Go, and Kotlin

## Goal

Eliminate four P0 memory-safety / UB classes in [`rattle/ffi_runtime`](/rattle/ffi_runtime) and [`snek-ffi`](/snek-ffi) where callers in C, C++, Go, Kotlin, or Swift can forge borrow pointers, trigger unchecked use-after-free, alias `&mut [u8]` buffers, or mutate/escape shared Rattle memory:

1. **Close forgeable `T_ref`/`T_mut`, unchecked `as_ref` UAF, and raw `hold_room` UB (C & C++):** stop exposing writable `{ ptr, len, node, epoch }` fields in `T_ref`/`T_mut`, eliminate the `node == NULL` (`Near::Whole`) raw-pointer bypass on `T_as_ref` (which skips epoch checks after `T_free`), and replace raw 4-argument `hold`/`release` + `hold_room` with a typed, zero-init-safe hold API (wrapped in non-copyable RAII `snek::hold_guard` in C++).
2. **Close unchecked `&mut [u8]` `Loan::View` aliasing, stale UTF-8, and escaping unpinned `Borrow::View` (C, C++, Go, Kotlin):** add runtime byte-range disjointness checks whenever a call accepts `Loan::View`, validate UTF-8 at call time for mutable caller buffers, and forbid returning a `Borrow::View` derived from an unpinned caller buffer in languages without non-escaping lifetimes.
3. **Eliminate safe-Go shared-memory mutation & slice-escape UAF:** remove `shared_[T].Read(func([]T))` and `changing_.Write(func([]byte))` from the safe Go API (replacing with `Copy()`, `CopyInto(dst)`, `At(i)`), since Go's type system cannot prevent writing through `[]T` or escaping slices past `defer release_()`.
4. **Harden C++ & Swift ownership ergonomics:** make `handle(Raw *)` private in C++, delete rvalue `view(...)` overloads, annotate `as_ref()` with `[[clang::lifetimebound]]` + `&& = delete`, make `Bytes_mut` move-only (C++) / `~Copyable` (Swift), propagate C++ callback exceptions/invalid-handle returns through an error status instead of `std::terminate()`/`abort()`, and omit `Sendable` on `!Sync` Swift types.

Non-goals: eliminating C's inherent ability to pass arbitrary garbage integers via casts outside the generated API, changing Python's `Exporter`/`abi3` runtime (owned by [`harden-python-ffi-alignment-and-buffers.md`](/quest/m13/harden-python-ffi-alignment-and-buffers.md)), or rewriting `ffi_runtime` into direct LLVM trampolines (evaluated separately by [`spike-direct-mir2llvm-ffi.md`](/quest/m13/spike-direct-mir2llvm-ffi.md)).

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`, PR `#659`):
- ✅ Replace transparent C `T_ref`/`T_mut` raw-pointer structs and the `Near::Whole` (`node == NULL`) bypass with opaque handle/borrow tokens (keeping `Packed`/`Near` fields behind opaque accessor structs and validating handle liveness via `ffi_runtime`'s generational `Node` table on `as_ref` too, so `T_as_ref` after `T_free` fails closed with `SNEK_STATUS_MOVED`/`OUTLIVED` instead of UAF) (rejected: leaving public mutable `{ ptr, len, node, epoch }` fields and raw-pointer `Near::Whole` UAF documented only in prose).
- ✅ Enforce runtime byte-range overlap checks (`!(a_end <= b_start || b_end <= a_start)`) in generated FFI trampolines whenever any parameter is a `Loan::View` (`&mut [u8]` with `node == NULL`) against every other `Loan::View`/`Borrow::View` in the call, returning `Status::Exclusive`/`Status::Borrowed` — making `&mut` aliasing UB impossible across C, C++, Go, and Kotlin (rejected: prose-only non-aliasing rules).
- ✅ Remove mutable/escaping `Read(func([]T))`/`Write(func([]byte))` callbacks from the safe Go API and replace them with safe `Copy()`/`CopyInto(dst)`/`At(i)` methods, since Go cannot enforce slice immutability or non-escape (rejected: keeping safe-Go callbacks that allow writing into immutable shared Rattle buffers and escaping dangling slices).
- ✅ Also evaluate bounding `ffi_runtime`'s currently unbounded `Node` free-list retention (`rattle/ffi_runtime/src/node.rt:104-108`) and unproven spin loops (`'waiting: loop` in `object.rt`) as a clean internal improvement if tractable within `[M]`, or split node reclamation into a focused follow-up issue if proving reclamation exceeds `[M]` (keeping the primary `[M]` focused on caller-facing UB elimination).

Implementation steps:

1. **Opaque `T_ref`/`T_mut`, checked `as_ref`, and typed zero-init-safe `hold`/`release` ([`rattle/ffi_runtime/src/{cross.rt,call.rt,handle.rt}`](/rattle/ffi_runtime/src), [`snek-ffi/src/{header.rs,cpp.rs,rattle.rs}`](/snek-ffi/src)):**
   - Replace public mutable `{ ptr, len, node, epoch }` fields in `T_ref`/`T_mut` with opaque private-field structs (`_snek_opaque`) and provide accessor helpers where needed; route `T_as_ref` through the handle's generational `Node` + epoch (eliminating the `Near::Whole` raw-pointer bypass so `T_free` invalidates outstanding `T_ref`s cleanly instead of UAF).
   - Replace raw 4-argument `{lib}_hold` / `{lib}_release` + uninitialized `hold_room` with a typed, zero-init-safe hold struct (`{lib}_bytes_hold(T_ref, &out_hold)` returning `snek_status`, with `{lib}_bytes_release(&hold)` idempotently clearing the internal slot and refusing double-release/uninitialized release).
   - In C++, wrap holds in a non-copyable RAII `snek::hold_guard` (and `with_bytes(fn)` returning `std::span`), make `handle(Raw *)` `private` (`friend` factories only), make `Bytes_mut` move-only, annotate `as_ref() const & [[clang::lifetimebound]]` with `as_ref() && = delete`, and `= delete` rvalue `view(std::string &&)` / temporary-container overloads.
   - Add an error status channel for C++ callbacks so exceptions (`snek::error`) or moved/borrowed handle returns inside callbacks propagate cleanly instead of calling `std::terminate()` or `abort()`.

2. **Byte-range disjointness for `Loan::View`, call-time UTF-8 check, and non-escaping `Borrow::View` ([`rattle/ffi_runtime/src/{cross.rt,call.rt}`](/rattle/ffi_runtime/src), [`snek-ffi/src/rattle/functions.rs`](/snek-ffi/src/rattle/functions.rs)):**
   - In generated glue for any function accepting at least one `Loan::View` (`&mut [u8]`), check pairwise byte-range disjointness `(a_ptr, a_len)` vs every other `Loan::View` and `Borrow::View` argument in the same call (checking for `usize` end overflow and empty-slice handling), returning `Status::Exclusive` / `Status::Borrowed` on overlap.
   - Validate UTF-8 on entry for unpinned mutable caller buffers passed as `&str` (instead of trusting a stale `Text::view` check after the caller may have mutated bytes) or restrict `String::view` to immutable buffers.
   - Refuse returning a `Borrow::View` (`node == NULL`) derived from an unpinned caller view in languages without compiler-enforced non-escaping lifetimes (matching Swift's existing refusal at `swift.rs:459`).

3. **Safe Go & Swift hardening ([`snek-ffi/src/go.rs`](/snek-ffi/src/go.rs), [`snek-ffi/src/go/runtime.go`](/snek-ffi/src/go/runtime.go), [`snek-ffi/src/swift.rs`](/snek-ffi/src/swift.rs), [`snek-ffi/src/swift/mutable.swift`](/snek-ffi/src/swift/mutable.swift)):**
   - Remove `shared_[T].Read(func([]T))` and `changing_.Write(func([]byte))` from safe Go bindings; provide explicit `Copy() []T`, `CopyInto(dst []T) int`, and `At(i int) T` (and remove persistent `Bytes_View`/`Bytes_ViewMut` handles if scoped per-call borrows suffice, or keep disjointness-checked per-call views).
   - In Swift, make `BytesMut` `~Copyable`, use `consuming` on single-owner consuming moves (returning ownership on borrow error where needed), and stop marking `!Sync` handles `Sendable` / `FooRef` `@unchecked Sendable`.

4. **Verification (proven vs tested):**
   - **Proven:** Re-prove `rattle/ffi_runtime` and generated FFI glue crates (`just mir --upload`). Rattle proves `ffi_runtime`'s MIR; C/C++/Go/Kotlin/Swift wrappers are **tested only**.
   - **Tested only:** Add ASan and negative misuse tests across C, C++, Go, Kotlin, and Swift suites confirming: (a) `T_as_ref` used after `T_free` fails with status error (zero ASan UAF), (b) overlapping `(Bytes_view_mut, Bytes_view_mut)` and `(Bytes_view_mut, Bytes_view)` fail with `SNEK_STATUS_EXCLUSIVE`/`BORROWED` in C, C++, Go, and Kotlin, (c) double-release or uninitialized release of a hold fails safely without UB, (d) C++ compile-fail tests rejecting `Foo(raw_ptr)`, `String::view(std::string("tmp"))`, copying `Bytes_mut`, and calling `as_ref()` on temporaries, (e) C++ callback throwing `snek::error` propagates cleanly without `std::terminate()`, and (f) Go bindings expose no mutable/escaping `Read`/`Write` slice callbacks. Update [`docs/snek-ffi.md`](/docs/snek-ffi.md) to replace the removed raw hold and Go `Read`/`Write` examples with the new typed hold, C++ `hold_guard`, and Go `Copy`/`CopyInto` APIs, file downstream migration issues in affected repos (`moq-dev/moq`, `moq-dev/kodecs`, `moq-dev/metrics`) per [`AGENTS.md`](/AGENTS.md), and run `just ci`.

## Related

- [Enforce link/load-time ABI handshakes, nodiscard C status returns, and Node/Kotlin contract checks](/quest/m13/ffi-abi-handshakes-and-status-contracts.md) - companion C/C++/Kotlin/Node ABI contract hardening
- [Harden mir2llvm C and JNI boundary validation under Facts::ALL](/quest/m13/harden-c-and-jni-boundary-validation.md) - hardens the LLVM crossing layer beneath these bindings
- [Spike direct mir2llvm FFI trampolines over pre-proved ffi_runtime](/quest/m13/spike-direct-mir2llvm-ffi.md) - separate spike evaluating direct LLVM FFI trampolines over `ffi_runtime`

## Hosts

- linux - proves `rattle/ffi_runtime` and glue crates, runs ASan C/C++/Go/Kotlin/Swift suites and `just ci`
- x86_64
- aarch64
