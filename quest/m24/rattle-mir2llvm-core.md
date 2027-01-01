# [M] Port mir2llvm pure MIR-to-LLVM IR emitter to proven native Rattle

## Goal

Port the pure, zero-syscall MIR → LLVM IR lowering and emission core of [`mir2llvm`](/mir2llvm/src) (~14k prod LOC: `emit`, `body`, `code`, `abi`, `form`, `intrinsic`, `libcall`, `vector`, `validity`, `value`, `units`, `crossing`, `entering`, `shim`, `web`, `python`, `node`, `debug`, `witness`, `options`, `target`, `processor`, `once`, and `hosted` IR declaration/entry generation) into a proven native-Rattle crate `rattle/mir2llvm_ir` — dropping the Rust `jni-sys` dependency in favor of a C JNI header `_Static_assert` — and verify byte-for-byte identical `-O0` LLVM IR against Rust `mir2llvm` across every crate, `.mir` fixture, 64-bit target, and `wasm32`.

Non-goals: porting `mir2llvm`'s subprocess tool/linker/ThinLTO/library/hosted driver (`tools.rs`, `whole.rs`, `library.rs`, `hosted.rs` build orchestration — split into [`rattle-mir2llvm-driver.md`](/quest/m24/rattle-mir2llvm-driver.md)), deleting Rust `mir2llvm` yet, or linking `libLLVM` C++ APIs.

## Plan

Verified baseline on `main`:
- [`mir2llvm/src`](/mir2llvm/src) is cleanly separable into a pure MIR → LLVM IR text generator (~14k prod LOC, zero filesystem/process calls) and a subprocess build/link driver (~4k prod LOC).
- `jni-sys` is used in only one place ([`mir2llvm/src/crossing/jni.rs#L10-L14`](/mir2llvm/src/crossing/jni.rs#L10-L14)) to assert `GET_DIRECT_BUFFER_ADDRESS_INDEX == 230` at compile time, which is cleaner as a C `_Static_assert` against `<jni.h>` in JNI tests.
- Splitting pure `rattle/mir2llvm_ir` from the hosted driver lets `mir2llvm_ir` land, prove panic-free/syscall-free, and unblock [`rattle-mir2llvm-tv.md`](/quest/m24/rattle-mir2llvm-tv.md) and [`rattle-snek-ffi-c-cpp-go-swift.md`](/quest/m24/rattle-snek-ffi-c-cpp-go-swift.md) immediately without waiting on `std::process::Command`!

Implementation steps:

1. **Port pure IR emitter & target/ABI/crossing modules (`rattle/mir2llvm_ir`):**
   - Port `target`, `processor`, `options`, `abi`, `form`, `value`, `code`, `validity`, `intrinsic`, `libcall`, `vector`, `body`, `emit`, `units` (multi-CGU splitting), `crossing` (C, JNI, callbacks), `entering`, `shim`, `web`, `python`, `node`, `debug`, `witness`, `once`, and `hosted` syscall/hook IR declarations + `hosted_entry` + `hosted::header()`.
   - Preserve every soundness guard (`ProvenProgram` typestate for `Facts::ALL`, `NativeTarget` vs `Wasm32`, `ModuleMeta`, 32-bit `repr.valid` traps, target-gated intrinsics, and fail-closed refusals).
   - Add `specs/Allows.antt` proving zero syscalls and zero panics across `rattle/mir2llvm_ir`.
2. **Differential & SMT verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** `rattle/mir2llvm_ir` proves panic-free, memory-safe, and syscall-free via `just mir --upload mir2llvm_ir`.
   - **SMT-validated (`mir2llvm-tv`):** validate LLVM IR emitted by `rattle/mir2llvm_ir` across covered permanent crates and `.mir` fixtures on `x86_64-linux`, `aarch64-linux`, and `wasm32`.
   - **Tested only:**
     - Differential test asserting byte-for-byte identical LLVM IR output and identical refusal errors between `rattle/mir2llvm_ir` and Rust `mir2llvm` across all permanent fixtures (`spike`, `varint`, `boundary`, `wire_simd`, `fir`, `mir2rs_portability`, `mir2llvm_wide`, `mir2llvm_wasm_rt`, `courier`), all `mir2llvm/tests/*.mir` files, C/JNI/Python/Node/web crossings, multi-CGU splits, and `hosted::header()`.
     - Verify `GET_DIRECT_BUFFER_ADDRESS_INDEX == 230` via a C `_Static_assert` against `<jni.h>` in JNI test fixtures.
     - Run `just fix`, `just docs`, and `nix develop --command quest gate just ci`.

## Required

- [Port rattle-lower to proven native Rattle](/quest/m24/rattle-lower.md) - provides `rattle/rattle_lower`
- [Port snek-semver and snek-ts to proven native Rattle](/quest/m24/rattle-snek-semver-and-ts.md) - provides `rattle/snek_ts` for web wrapper emission

## Related

- [Port mir2llvm tool, ThinLTO, and hosted build driver to native Rattle](/quest/m24/rattle-mir2llvm-driver.md) - wraps `rattle/mir2llvm_ir` with subprocess LLVM/clang/lld orchestration
- [Port mir2llvm-tv SMT translation validator to native Rattle](/quest/m24/rattle-mir2llvm-tv.md) - validates IR emitted by `rattle/mir2llvm_ir`
- [Port snek-ffi core and C/C++/Go/Swift generators to proven native Rattle](/quest/m24/rattle-snek-ffi-c-cpp-go-swift.md) - builds on `rattle/mir2llvm_ir`
- [`kixel-ai/rattle#183`](https://github.com/kixel-ai/rattle/issues/183) - streaming `Display`/`Debug` writers reduce intermediate string memory when emitting large LLVM IR modules

## Hosts

- linux - proves `rattle/mir2llvm_ir`, runs byte-for-byte differential + `mir2llvm-tv` validation, and runs `just ci`
- x86_64
- aarch64
