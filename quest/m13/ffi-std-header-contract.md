# [S] Align snek/std.h status contract with Rattle C glue and refresh contract hashes

## Goal

Update the `snek_status` documentation contract in [`snek-std/include/snek/std.h`](/snek-std/include/snek/std.h) so it matches what `rattle/ffi_runtime/src/call.rt` actually guarantees after [`ffi-glue-c`](/quest/m13/ffi-glue-c.md) lands — stating that callers must ignore the return value when a call reports a nonzero status (rather than promising zeroed output) and that passing a null status pointer aborts the process without printing a message — and regenerate and re-prove the checked-in FFI glue crates whose contract hashes incorporate `std.h`.

Non-goals: adding abort messages or guaranteed zero-initialization in `rattle/ffi_runtime/src/call.rt`, or modifying `quest/m9/ci-speedup/cargo-lock-convoy-and-setup.md` (already reconciled alongside planning this quest).

## Plan

Follow-up of [PR #333](https://github.com/kixel-ai/rattle2/pull/333) (`quest/m13/ffi-glue-c.md`).

Decided 2026-12-25:
- ✅ Match [`snek-std/include/snek/std.h`](/snek-std/include/snek/std.h)'s documented contract to `rattle/ffi_runtime/src/call.rt`'s actual minimal behavior (ignore return value on error; null status aborts without a message) and regenerate the checked-in glue crates and contract hashes (rejected: adding formatting/stderr I/O to `rattle/ffi_runtime/src/call.rt`'s `refused`/`missing` abort paths or zeroing every error return across all generated C shims).

Implementation:

- **Update [`snek-std/include/snek/std.h`](/snek-std/include/snek/std.h):**
  - Revise the `snek_status` comments so they explicitly state:
    1. When a call fails a check and writes a nonzero code into `status`, the return value is unspecified and the caller must ignore it (not guaranteed zeroed).
    2. When `status` is `NULL`, a failed check aborts the process directly without printing a message.
  - Check [`snek-std/include/snek/std.hpp`](/snek-std/include/snek/std.hpp) and [`snek-ffi/src/header.rs`](/snek-ffi/src/header.rs) / [`snek-ffi/src/go.rs`](/snek-ffi/src/go.rs) to confirm no wrapper comment or caller relies on the old zeroed-return or abort-message promise.
- **Regenerate checked-in glue crates and contract hashes:**
  - Because `snek-ffi/src/header.rs` hashes `snek-std/include/snek/std.h` into each library's `<library>_contract` hash, regenerate all checked-in Rattle C glue crates, re-prove them on x86-64 Linux, and refresh/upload their MIR via `just mir --upload`.
- **Verification (proven vs tested):**
  - **Proven:** regenerated Rattle C glue crates at 64-bit MIR via `just mir --upload`. **Tested only:** header text, contract hash checks, C/C++/Go/Python FFI replay suites under ASan.
  - Run `just ci` on x86-64 Linux (covering `snek-ffi`, `snek-ffi-c`, `snek-ffi-libraries`, `snek-ffi-python`, and `prove`).

## Required

- [Write the C functions of snek ffi in Rattle](/quest/m13/ffi-glue-c.md) - introduces `rattle/ffi_runtime/src/call.rt` and the generated Rattle C glue crates whose contract hashes depend on `std.h`

## Closes

- [snek ffi: std.h promises a zeroed result and an abort message that the Rattle glue doesn't give](https://github.com/kixel-ai/rattle2/issues/354)

## Related

- [Break Cargo and snek-ffi lock convoys with prebuilt snek setup and per-task target dirs](/quest/m9/ci-speedup/cargo-lock-convoy-and-setup.md) - notes `ffi-replay` deletion in `snek-ffi/test.sh` once `ffi-glue-c` lands

## Hosts

- linux - regenerating and re-proving the checked-in Rattle C glue crates requires Rattle on x86-64 Linux
- x86_64
