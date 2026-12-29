# [S] Fix Python FFI Value alignment UB, Exporter buffer races, Kept.free, and panic-freedom

## Goal

Eliminate five concrete memory-safety, data-race, and proof-contract flaws in Python `abi3` / free-threaded `abi3t` bindings ([`snek-ffi/src/rattle/python.rs`](/snek-ffi/src/rattle/python.rs), [`rattle/cpython_glue`](/rattle/cpython_glue), [`mir2llvm/src/python.rs`](/mir2llvm/src/python.rs)):

1. **Fix unchecked `Value` >8-byte alignment UB (`abi3` and `abi3t`):** stop `mir2llvm_py_class` from storing arbitrarily aligned `Value` enums (e.g., `u128`/`i128` or 16/32-byte aligned structs/SIMD types) at 8-byte-aligned `PyObject` / `PyObject_GetTypeData` offsets (`DATA` / `DATA_T`) without checking or aligning storage.
2. **Fix `Exporter` buffer protocol data races and leaked locks (`cpython_glue/src/view.rt`, `mir2llvm/src/python.rs`):** implement `bf_releasebuffer`, track an atomic export count on `Exporter`, reject concurrent writable `memoryview` exports (`mv1 = m.write(); mv2 = memoryview(mv1.obj)`), and release `Hold` immediately when the last `memoryview` calls `release()` instead of waiting for `Exporter` GC.
3. **Fix broken `Kept.free()` after lender retirement:** add `Kept::dispose()` in `cpython_glue::kept` and use it in generated Python `free` (matching Node's `rattle/node.rs:762`) so freeing a `Kept` handle after its lender retired succeeds instead of raising `BorrowError`.
4. **Emit `#![never_panics]` in generated Python glue:** emit `#![never_panics]` in `CRATE_py/src/main.rt` whenever `!may_panic` (matching C/JNI and Node glue) so Rattle actually proves panic-freedom of generated Python glue.
5. **Prevent user subclassing of `TRef` classes using only the stable ABI:** add a `__init_subclass__` classmethod on generated `TRef` classes that raises `TypeError` for any subclass other than the generated concrete owning `T` class (keeping 100% limited-API compatibility on `abi3`/`abi3t` without mutating opaque `tp_flags`).

Non-goals: rewriting Python FFI away from generated `.rt` glue (evaluated separately by [`spike-direct-mir2llvm-ffi.md`](/quest/m13/spike-direct-mir2llvm-ffi.md)), changing the free-threaded Python watchdog stall investigation (owned by [`fix-python-abi3t-watchdog.md`](/quest/m9/fix-python-abi3t-watchdog.md)), or changing C/Go/Kotlin/Swift/Node bindings.

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`, PR `#659`):
- ✅ Box `Value` (or over-allocate and align inside `PyObject` data, verifying `size_of::<Value>()` fits in `i32`) whenever `align_of::<Value>() > 8` (and enforce an explicit compile-time alignment check in `snek-ffi/src/collect.rs` + `mir2llvm/src/python.rs`) so `u128`/`i128`/SIMD-containing Python exports never cause misaligned-load UB on `abi3` or `abi3t` (rejected: refusing all `> 8`-byte aligned Python types when boxing/over-alignment handles them cleanly; leaving `check_opaque` skipped for Python).
- ✅ Implement `bf_releasebuffer` + atomic export counter on `Exporter` so `mv.release()` releases the Rattle `Hold` deterministically and a second writable `memoryview(mv.obj)` fails closed with `BufferError` (rejected: leaving `Hold` tied to `Exporter` GC and allowing two concurrent writable `memoryview`s in free-threaded Python).

Implementation steps:

1. **Fix `Value` alignment & `size_of` truncation ([`snek-ffi/src/collect.rs`](/snek-ffi/src/collect.rs), [`mir2llvm/src/python.rs`](/mir2llvm/src/python.rs)):**
   - Remove the `if caller == Caller::C` blind spot for alignment validation (`collect.rs:34`) and validate `Value` size/alignment in `mir2llvm/src/python.rs` (`mir2llvm_py_class`, checking `size <= i32::MAX` without silent truncation).
   - For `align_of::<Value>() <= 8`, keep inline storage at the verified offset; for `align_of::<Value>() > 8`, allocate aligned storage (either over-allocating `size + align - 8` inside `PyObject` and computing the aligned pointer, or boxing `Value` behind an 8-byte pointer freed in `tp_dealloc`) so `&Value` is always properly aligned on both `abi3` and `abi3t`.

2. **Implement `bf_releasebuffer` and single-writer exclusivity on `Exporter` ([`rattle/cpython_glue/src/view.rt`](/rattle/cpython_glue/src/view.rt), [`mir2llvm/src/python.rs`](/mir2llvm/src/python.rs)):**
   - Wire `bf_releasebuffer` in `mir2llvm/src/python.rs:348-358` into `cpython_glue::view`.
   - Track an atomic active-export count on `Exporter`:
     - In `bf_getbuffer`, if `is_mut` is true and active exports `> 0` (or if the `Hold` was already released), fail closed with `BufferError` (closing the concurrent writable `memoryview` data race in `abi3t`).
     - In `bf_releasebuffer`, decrement the active count and release the underlying `Hold` immediately when it reaches `0` (so `mv.release()` unlocks the Rattle handle even if `mv.obj` is still referenced).

3. **Fix `Kept.free()`, emit `#![never_panics]`, and lock down `TRef` subclassing ([`rattle/cpython_glue`](/rattle/cpython_glue), [`snek-ffi/src/rattle/python.rs`](/snek-ffi/src/rattle/python.rs), [`mir2llvm/src/python.rs`](/mir2llvm/src/python.rs)):**
   - Add `Kept::dispose()` in `cpython_glue` (matching `rattle/ffi_runtime/src/retained.rt` / `rattle/node.rs:762`) and call it from generated Python `free` on `lifetimes > 0` types.
   - Emit `#![never_panics]` in [`snek-ffi/src/rattle/python.rs:1244-1246`](/snek-ffi/src/rattle/python.rs#L1244-L1246) whenever `!may_panic` (fixing any panicking helper paths in generated Python glue so Rattle proves panic-freedom).
   - Define a stable-ABI `__init_subclass__` classmethod on generated `TRef` types (via `PyType_FromSpecWithBases` methods) that permits only the generated owning `T` class (or marks `TRef` sealed once `T` is built) and raises `TypeError` on any user subclass such as `class Evil(BytesRef): pass` — never mutating opaque `tp_flags` outside the CPython limited API.

4. **Verification (proven vs tested):**
   - **Proven:** Re-prove `rattle/cpython_glue` and generated `*_py` glue crates under `#![never_panics]` (`just mir --upload`). CPython C-API tables and Python runtime behavior remain **tested only**.
   - **Tested only:** Add Python regression tests (run under both `cp311-abi3` and free-threaded `cp315-abi3t` with ASan) covering: (a) a Python-exported `u128` / 16-byte-aligned `Value` type, (b) `mv1 = m.write(); memoryview(mv1.obj)` raising `BufferError`, (c) `exp = mv1.obj; mv1.release()` immediately unlocking `m` for subsequent calls, (d) `kept.free()` succeeding after its lender is freed, and (e) `class Evil(BytesRef): pass` raising `TypeError`. Run `just ci`.

## Related

- [Find the stall of the free-threaded Python FFI suite](/quest/m9/fix-python-abi3t-watchdog.md) - sibling free-threaded Python FFI quest
- [Replace forgeable FFI borrow handles and close unchecked View aliasing across C, C++, Go, and Kotlin](/quest/m13/ffi-opaque-borrows-and-view-aliasing.md) - companion FFI soundness quest for the other languages

## Hosts

- linux - proves `cpython_glue` and `*_py` glue crates, runs Python 3.11/3.15/3.15t ASan suites and `just ci`
- x86_64
- aarch64
