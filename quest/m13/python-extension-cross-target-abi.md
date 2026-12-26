# [M] Fix CPython extension ABI for Windows x64/ARM64 and ARM64 LLVM IR

## Goal

Make `mir2llvm`'s CPython extension lowering ([`mir2llvm/src/python.rs`](/mir2llvm/src/python.rs)), CPython raw imports ([`rattle/cpython_raw/src/lib.rt`](/rattle/cpython_raw/src/lib.rt)), and `snek-ffi`'s Python build/test scripts emit valid, target-matching ABI and PE/COFF `.pyd` linking across `LinuxArm64`, `MacArm64`, `WindowsX64`, and `WindowsArm64` (in addition to `LinuxX64` and `MacX64`), and verify generated `mir2llvm_py_*` signatures against `crossing.rs` call sites for every target in `Target::ALL`.

Non-goals: shipping Windows CPython wheels in `snek ffi` packaging (owned by [`ffi-release.md`](/quest/m13/ffi-release.md)), changing Python's GIL/subinterpreter policy (already verified sound for `Abi3` and `Abi3t`), or modifying `mir2llvm`'s general C ABI engine (`mir2llvm/src/abi.rs`).

## Plan

### Verified defects

1. **`mir2llvm_py_text` and all 12 `mir2llvm_py_items_*` helpers hardcode SysV x86-64 `{ ptr, i64 }` returns:**
   - [`mir2llvm/src/python.rs`](/mir2llvm/src/python.rs) (lines 743–755 `mir2llvm_py_text`, lines 868–882 `ITEMS`) hardcode `define { ptr, i64 }` independent of `Target`.
   - [`mir2llvm/src/crossing.rs`](/mir2llvm/src/crossing.rs) (lines 80–84, 109–118) lowers `Option<&[T]>` (`maybe_slice`) as a 16-byte aggregate via `abi::convention(target, ...)`:
     - On `Target::WindowsX64`, 16-byte aggregates are returned via hidden `sret` pointer (`call void @mir2llvm_py_text(ptr sret([16 x i8]) align 8 %ret, ptr %it)`), colliding with `define { ptr, i64 } @mir2llvm_py_text(ptr %it)` (wrong arity and `RCX` register corruption — crashes on the first `str` or `memoryview`/buffer argument).
     - On all ARM64 targets (`LinuxArm64`, `MacArm64`, `WindowsArm64`, `AndroidArm64`, `IosArm64`, `IosSimulatorArm64`), `abi::words()` lowers 16-byte aggregates as `[2 x i64]`, emitting `call [2 x i64]` against `define { ptr, i64 }` (LLVM IR signature mismatch).
2. **Hardcoded `zeroext i1` on ARM64 Linux/Android/Windows:**
   - [`mir2llvm/src/python.rs`](/mir2llvm/src/python.rs) (lines 687–741: `mir2llvm_py_is`, `mir2llvm_py_is_main`, `mir2llvm_py_is_bytes`, `mir2llvm_py_is_view`, `mir2llvm_py_is_float`) hardcode `define zeroext i1`.
   - [`mir2llvm/src/abi.rs`](/mir2llvm/src/abi.rs) (line 151, `abi::extension`) omits `zeroext` on `LinuxArm64`, `AndroidArm64`, and `WindowsArm64`, producing mismatched call-site vs definition attributes.
3. **Windows LLP64 `unsigned long` (32-bit) vs `u64` mismatch on `PyType_GetFlags`:**
   - [`rattle/cpython_raw/src/lib.rt`](/rattle/cpython_raw/src/lib.rt) (line 318), [`snek-ffi/src/rattle/python/models.rt`](/snek-ffi/src/rattle/python/models.rt) (lines 183–184), and [`rattle/cpython_values/src/number.rt`](/rattle/cpython_values/src/number.rt) (line 21) declare `PyType_GetFlags(class: &Object) -> u64`.
   - CPython's Limited API declares `unsigned long PyType_GetFlags(PyTypeObject *)` — 64-bit on LP64 Unix, but **32-bit** on Windows x64 and Windows ARM64 (LLP64). On Windows ARM64, the upper 32 bits of `x0` are unspecified after a 32-bit return, corrupting `PyType_GetFlags(...) & flag` checks (such as `Py_TPFLAGS_LONG_SUBCLASS`).
4. **Windows PE/COFF `.pyd` linking and `dllimport` data globals:**
   - [`mir2llvm/src/library.rs`](/mir2llvm/src/library.rs) (lines 305–318) rejects any Windows library with `host` or `may_take` symbols (`"a library for Windows has to say which file has ..."`).
   - [`mir2llvm/src/python.rs`](/mir2llvm/src/python.rs) (line 671 `@py.known`, lines 885–914 `HOST`) declares CPython's 14 imported data globals (`PyBaseObject_Type`, `PyBytes_Type`, `PyFloat_Type`, `PyMemoryView_Type`, 6 `PyExc_*`, and 4 `_Py_*Struct`) without `dllimport` and places 10 of them into constant array `@py.known`. PE/COFF cannot relocate `dllimport` data addresses into a read-only constant table; on Windows they must be marked `dllimport` and loaded through `__imp_*` in code, and `lld-link` needs a generated import library (`python3.lib` for `Abi3`, `python315t.lib` or matching free-threaded DLL name for `Abi3t`, built via `llvm-dlltool` from a `.def` list of the used CPython symbols).
   - [`snek-ffi/python/build.sh`](/snek-ffi/python/build.sh) (line 29) and [`snek-ffi/python/test.py`](/snek-ffi/python/test.py) assume `.so`/`.dylib` rather than `.pyd` on Windows.
5. **Header/ABI test blind spot:**
   - [`mir2llvm/tests/check.rs`](/mir2llvm/tests/check.rs) (lines 727–746, `header()`) checks CPython declarations only on `tools::host()` (LP64) and explicitly filters out `mir2llvm_py_*` (line 743), so neither Windows LLP64 `unsigned long` nor ARM64/Win64 `mir2llvm_py_*` signature mismatches were caught.

### Implementation

- **Target-parameterized `mir2llvm_py_*` IR generation ([`mir2llvm/src/python.rs`](/mir2llvm/src/python.rs)):**
  - Thread `target: Target` into `Extension::add` (and helper emission).
  - Emit `mir2llvm_py_is*` return attributes from `abi::extension(target, Kind::Bool)` instead of hardcoding `zeroext`.
  - Emit `mir2llvm_py_text` and `mir2llvm_py_items_*` using `abi::convention` for the 16-byte `(ptr, i64)` aggregate (`Value { size: 16, align: 8, scalars: [(0, POINTER), (8, U64)], is_aggregate: true }`):
    - `WindowsX64`: `define void @SYMBOL(ptr sret([16 x i8]) align 8 %out, ptr %arg)` storing pointer at offset 0 and length at offset 8.
    - ARM64 targets: `define [2 x i64] @SYMBOL(ptr %arg)` packing `ptrtoint ptr to i64` and length into `[2 x i64]`.
    - SysV x86-64: keep `define { ptr, i64 } @SYMBOL(ptr %arg)`.
- **Target-safe `PyType_GetFlags` wrapper ([`rattle/cpython_raw/src/lib.rt`](/rattle/cpython_raw/src/lib.rt), [`rattle/cpython_values/src/number.rt`](/rattle/cpython_values/src/number.rt), [`snek-ffi/src/rattle/python/models.rt`](/snek-ffi/src/rattle/python/models.rt), [`snek-ffi/src/rattle/python/imports.axioms`](/snek-ffi/src/rattle/python/imports.axioms), [`mir2llvm/src/python.rs`](/mir2llvm/src/python.rs)):**
  - Replace the raw `PyType_GetFlags(class: &Object) -> u64` foreign import in `rattle/cpython_raw/src/lib.rt` (line 318) and its call site in `rattle/cpython_values/src/number.rt` (lines 10, 21) with `mir2llvm_py_type_flags(class: &Object) -> u64` (following the existing `mir2llvm_py_type` / `mir2llvm_py_is_*` pattern).
  - Update the generator templates in [`snek-ffi/src/rattle/python/models.rt`](/snek-ffi/src/rattle/python/models.rt) (lines 183–184) and [`snek-ffi/src/rattle/python/imports.axioms`](/snek-ffi/src/rattle/python/imports.axioms) (lines 200, 203), and update/regenerate `src/models.rt`, `imports.axioms`, and `snek.toml` host/import entries across all 6 existing defining crates: `rattle/boundary_py`, `rattle/cpython_cases`, `rattle/moq_wire_py`, `rattle/rattle2_moq_py`, `rattle/slab_py`, and `rattle/waits_py`.
  - In `mir2llvm/src/python.rs`, emit `mir2llvm_py_type_flags` in `OWN` calling target-aware `PyType_GetFlags` from `HOST` (`i32 @PyType_GetFlags(ptr)` + `zext i32 to i64` on `target.is_windows()` vs `i64 @PyType_GetFlags(ptr)` on LP64 targets).
  - Re-prove and upload MIR for `cpython_raw`, `cpython_values`, and all 6 dependent Python extension crates via `just mir --upload`, verifying zero stale `cpython_raw::PyType_GetFlags` models, axioms, or `snek.toml` entries remain.
- **Windows PE/COFF `.pyd` support ([`mir2llvm/src/python.rs`](/mir2llvm/src/python.rs), [`mir2llvm/src/library.rs`](/mir2llvm/src/library.rs), [`mir2llvm/src/system.rs`](/mir2llvm/src/system.rs), [`snek-ffi/python/build.sh`](/snek-ffi/python/build.sh), [`snek-ffi/python/test.py`](/snek-ffi/python/test.py)):**
  - On `target.is_windows()`, mark imported CPython `HOST` data globals (`external dllimport global ...`) and lower `mir2llvm_py_known` with a `switch` over `%which` returning each imported global address in code instead of a constant relocation table `@py.known`.
  - Allow `Library` to carry an explicit Windows DLL import map (e.g. `dll_imports: BTreeMap<String, BTreeSet<String>>`, mapping `"python3.dll"` / `"python315t.dll"` to the imported CPython symbols, keeping the fail-closed check in `library.rs` for unattributed `host`/`may_take` symbols) and generate the matching `.lib` via `llvm-dlltool` in `system::stand_ins`, emitting `<name>.pyd` (or copying `<name>.dll` -> `_native.pyd` in `snek-ffi/python/build.sh` and updating extension discovery in `snek-ffi/python/test.py`).
- **Cross-target verification ([`mir2llvm/tests/check.rs`](/mir2llvm/tests/check.rs)):**
  - Add a test iterating `Target::ALL` over a Python extension module and verifying via `opt -passes=verify` (and direct declaration/definition matching without excluding `mir2llvm_py_*`) that every `mir2llvm_py_*` call site emitted by `crossing.rs` matches its definition emitted by `python.rs` in signature, parameter attributes, and return attributes.
  - Extend `header()` to cross-check every `HOST` and `cpython_raw` declaration against `Python.h` under both LP64 (`x86_64-unknown-linux-gnu`) and Windows LLP64 (`x86_64-pc-windows-msvc` / `aarch64-pc-windows-msvc`) clang targets (verifying `unsigned long` mismatches fail loudly).
  - Run `snek-ffi/python/test.py` on `aarch64` Linux/macOS and (when available) Windows x64/ARM64.
- **Proven vs tested:** Rattle proves 64-bit MIR for `cpython_raw`, `cpython_values`, and generated `_py` crates; `mir2llvm/src/python.rs`, `crossing.rs`, PE/COFF `.pyd` linking, and CPython header/runtime checks are **tested** only.

## Related

- [Run and verify mir2llvm libraries on real iOS ARM64 and Windows ARM64 hardware](/quest/m13/mir2llvm-ios-win-arm64-runs.md) - runs `mir2llvm` test suites on real Windows ARM64 hardware
- [Pack the bindings for every registry, reproducibly](/quest/m13/ffi-release.md) - packages Python wheels across Linux, macOS, and Windows
- [Support Windows hosts in mir2llvm and fail closed on unsupported target TLS](/quest/m13/mir2llvm-windows-host-and-tls-refusal.md) - complementary Windows host support in `mir2llvm`
- [Give each test and round of the Python suite its own watchdog](/quest/m9/fix-python-abi3t-watchdog.md) - complementary `abi3t` test harness fix

## Hosts

- linux - re-proves `rattle/cpython_raw` and `rattle/cpython_values` with Rattle and runs `opt -passes=verify` across `Target::ALL`
- x86_64 - required for Rattle proofs and `just mir --upload`
- windows - optional native `.pyd` load/execution verification against Windows CPython
