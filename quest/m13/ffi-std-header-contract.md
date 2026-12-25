# [S] Align snek/std.h status contract with Rattle C glue, fix C view NULL/alignment UB, and refresh contract hashes

## Goal

Update the `snek_status` documentation contract in [`snek-std/include/snek/std.h`](/snek-std/include/snek/std.h) so it matches what `rattle/ffi_runtime/src/call.rt` actually guarantees — stating that callers must ignore the return value when a call reports a nonzero status (rather than promising zeroed output) and that passing a null status pointer aborts the process without printing a message — fix [`snek-ffi/src/header.rs`](/snek-ffi/src/header.rs) `Own::View` / `Own::ViewMut` so empty `(NULL, 0)` views use a properly aligned non-null sentinel instead of 1-byte `""` and invalid `(NULL, len > 0)` views leave `ptr == NULL` instead of fabricating `.rodata` slices, and regenerate and re-prove the checked-in FFI glue crates once.

Non-goals: adding abort messages or guaranteed zero-initialization in `rattle/ffi_runtime/src/call.rt`, fixing Go's empty-span pointer (owned by [`ffi-go-nocallback-and-python-abi3t.md`](/quest/m13/ffi-go-nocallback-and-python-abi3t.md)), or modifying `quest/m9/ci-speedup/cargo-lock-convoy-and-setup.md` (already reconciled alongside planning this quest).

## Plan

Follow-up of [PR #333](https://github.com/kixel-ai/rattle2/pull/333) (`std.h` contract); culprit PR for `Own::View` / `Own::ViewMut` `""` sentinel: [PR #253](https://github.com/kixel-ai/rattle2/pull/253).

Decided 2026-12-25:
- ✅ Match [`snek-std/include/snek/std.h`](/snek-std/include/snek/std.h)'s documented contract to `rattle/ffi_runtime/src/call.rt`'s actual minimal behavior (ignore return value on error; null status aborts without a message) and regenerate the checked-in glue crates and contract hashes (rejected: adding formatting/stderr I/O to `rattle/ffi_runtime/src/call.rt`'s `refused`/`missing` abort paths or zeroing every error return across all generated C shims).
- ✅ Fix `Own::View` / `Own::ViewMut` in the same contract-hash regeneration pass using a freestanding C11/C++11 `SNEK_ALIGNOF(T)` macro in `snek/std.h` and gating the non-null dangling sentinel on `len == 0` so `(NULL, len > 0)` yields `ptr == NULL` instead of `.rodata` `""` (rejected: splitting into a second quest that regenerates and re-proves every checked-in glue crate twice, or pulling `<stdlib.h>` into freestanding `snek/std.h`).

Implementation:

- **Update [`snek-std/include/snek/std.h`](/snek-std/include/snek/std.h):**
  - Revise the `snek_status` comments so they explicitly state:
    1. When a call fails a check and writes a nonzero code into `status`, the return value is unspecified and the caller must ignore it (not guaranteed zeroed).
    2. When `status` is `NULL`, a failed check aborts the process directly without printing a message.
  - Add a freestanding C11/C++11 alignment macro `SNEK_ALIGNOF(T)` (`alignof(T)` under `__cplusplus`, `_Alignof(T)` in C11; requires no extra headers).
  - Check [`snek-std/include/snek/std.hpp`](/snek-std/include/snek/std.hpp) and [`snek-ffi/src/header.rs`](/snek-ffi/src/header.rs) / [`snek-ffi/src/go.rs`](/snek-ffi/src/go.rs) to confirm no wrapper comment or caller relies on the old zeroed-return or abort-message promise.
- **Fix `Own::View` and `Own::ViewMut` in [`snek-ffi/src/header.rs`](/snek-ffi/src/header.rs):**
  - Replace `{ ptr ? ptr : (const {item} *)(const void *)"", len, NULL, 0 }` (and the `ViewMut` equivalent) with `{ ptr ? ptr : (len == 0 ? (const {item} *)(uintptr_t)SNEK_ALIGNOF({item}) : NULL), len, NULL, 0 }` (and `({item} *)` for `ViewMut`).
  - This guarantees `(NULL, 0)` views are properly aligned for element types with `alignof(item) > 1` (eliminating C/UBSan alignment UB and Rattle misaligned-slice UB) while `(NULL, len > 0)` leaves `ptr == NULL` so required borrows abort immediately via `missing()` instead of reading or writing `.rodata` out-of-bounds (and `Option` borrows abort once [`mir2llvm-alloc-abi-and-crossing-soundness.md`](/quest/m12/mir2llvm-alloc-abi-and-crossing-soundness.md) adds the `Lent::Borrow` `(node == NULL, ptr == NULL, len != 0)` check).
- **Regenerate checked-in glue crates and contract hashes:**
  - Because `snek-ffi/src/header.rs` hashes `snek-std/include/snek/std.h` and the header body into each library's `<library>_contract` hash, regenerate all checked-in Rattle C glue crates, re-prove them on x86-64 Linux, and refresh/upload their MIR via `just mir --upload`.
- **Verification (proven vs tested):**
  - **Proven:** regenerated Rattle C glue crates at 64-bit MIR via `just mir --upload`. **Tested only:** header text, contract hash checks, and C/C++/Go/Python FFI replay suites under ASan/UBSan.
  - Add C/C++ tests (compiled with ASan and UBSan) verifying `*_view(NULL, 0)` on an `align > 1` element type is aligned and produces an empty slice, and subprocess abort tests verifying `*_view(NULL, 4)` and `*_view_mut(NULL, 4)` abort instead of reading/writing `.rodata`.
  - Run `just ci` on x86-64 Linux (covering `snek-ffi`, `snek-ffi-c`, `snek-ffi-libraries`, `snek-ffi-python`, and `prove`).

## Closes

- [snek ffi: std.h promises a zeroed result and an abort message that the Rattle glue doesn't give](https://github.com/kixel-ai/rattle2/issues/354)

## Related

- [Break Cargo and snek-ffi lock convoys with prebuilt snek setup and per-task target dirs](/quest/m9/ci-speedup/cargo-lock-convoy-and-setup.md) - changes the scripts of `snek-ffi` too
- [Fix mir2llvm allocator elision, target-blind scalar ABI extensions, C crossing null slices, and checked funnel shifts](/quest/m12/mir2llvm-alloc-abi-and-crossing-soundness.md) - adds the matching `mir2llvm/src/crossing.rs` abort on `{ NULL, len > 0, NULL, 0 }` `Option` borrows
- [Gate Go #cgo nocallback, fix Go empty-span pointer, and fix snek-python abi3t UB and init race](/quest/m13/ffi-go-nocallback-and-python-abi3t.md) - fixes Go's empty-span pointer separately

## Hosts

- linux - regenerating and re-proving the checked-in Rattle C glue crates requires Rattle on x86-64 Linux
- x86_64
