# [M] Port snek-ffi core and C/C++/Go/Swift generators to proven native Rattle

## Goal

Port the first half of [`snek-ffi`](/snek-ffi/src) (~11k prod LOC: shared FFI interface model, ABI/handle/async/cancellation contract rules, `api.json` schema/lock/diff, C header & source generator embedding `std.h`, C++ wrapper generator embedding `std.hpp`, Go `cgo` binding generator, and Swift binding generator) into a proven, zero-syscall native-Rattle crate `rattle/snek_ffi_core`, verified byte-for-byte identical against Rust `snek-ffi`.

Non-goals: porting Python/Kotlin/Node generators or `snek ffi pack` / foreign-driver builds (split into [`rattle-snek-ffi-py-kt-node-pack.md`](/quest/m24/rattle-snek-ffi-py-kt-node-pack.md)), deleting Rust `snek-ffi` yet (kept until Wave 5 alongside `snek-ffi-fuzz`, `snek-ffi/examples/{bind,replay}`, and `snek-ffi/` test/include assets to avoid throwaway conversion shims), or changing FFI ABI contracts.

## Plan

Verified baseline on `main`:
- [`snek-ffi`](/snek-ffi/src) totals 38 prod files (22,348 LOC) + 13 test files (3,527 LOC). Splitting it cleanly into `rattle/snek_ffi_core` (shared FFI IR + `api.json` + C/C++/Go/Swift pure generators, zero syscalls) and `rattle/snek_ffi` (Python/Kotlin/Node + `pack` + foreign-driver orchestration) keeps each quest cleanly `[M]` and lets `snek_ffi_core` land ahead of hosted `Command` waits!

Implementation steps:

1. **Port shared FFI model, `api.json`, and C/C++/Go/Swift generators (`rattle/snek_ffi_core`):**
   - Port FFI surface analysis (reusing `rattle/rattle_ir` + `rattle/rattle_lower` as single source of truth), handle/async/task/cancellation metadata, `api.json` serialization & compatibility diffing (using `rattle/snek_json` and `rattle/sha256`), and C, C++, Go, and Swift code generators (embedding `snek-ffi/include/snek/std.h` and `std.hpp`).
   - Add `specs/Allows.antt` proving zero syscalls and zero panics across `rattle/snek_ffi_core`.
2. **Differential verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** `rattle/snek_ffi_core` proves panic-free, memory-safe, and syscall-free via `just mir --upload snek_ffi_core`.
   - **Tested only:**
     - Differential test comparing every generated `api.json`, `.h`, `.hpp`, `.c`, `.go`, and `.swift` file byte-for-byte against Rust `snek-ffi` across all permanent FFI fixtures (`boundary`, `courier`, `kept`, `ffi_cases`) and refusal negative controls.
     - Run `just fix`, `just docs`, and `nix develop --command quest gate just ci`.

## Required

- [Port mir2llvm pure MIR-to-LLVM IR emitter to proven native Rattle](/quest/m24/rattle-mir2llvm-core.md) - provides `rattle/mir2llvm_ir` and `rattle/rattle_lower`

## Related

- [Port snek-ffi Python/Kotlin/Node generators and snek ffi pack to native Rattle](/quest/m24/rattle-snek-ffi-py-kt-node-pack.md) - builds the second half of `snek-ffi` on `rattle/snek_ffi_core`

## Hosts

- linux - proves `rattle/snek_ffi_core`, runs byte-for-byte differential checks, and runs `just ci`
- x86_64
- aarch64
