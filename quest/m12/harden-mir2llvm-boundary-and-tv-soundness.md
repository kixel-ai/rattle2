# [M] Close mir2llvm C/JNI/wasm32 boundary holes and correlated mir2llvm-tv blind spots

## Goal

Close verified FFI/Wasm boundary soundness holes in `mir2llvm` and the correlated validation gaps in `mir2llvm-tv`:

1. **Close three C/JNI boundary validation holes** in [`mir2llvm/src/crossing.rs`](/mir2llvm/src/crossing.rs), [`mir2llvm/src/crossing/jni.rs`](/mir2llvm/src/crossing/jni.rs), and [`mir2llvm/src/entering.rs`](/mir2llvm/src/entering.rs) — and their exact mirror omissions in [`mir2llvm-tv/src/module/boundary.rs`](/mir2llvm-tv/src/module/boundary.rs) and [`mir2llvm-tv/src/module/boundary/abi.rs`](/mir2llvm-tv/src/module/boundary/abi.rs):
   - Validate pointee alignment and validity for `Result<&T, ZstErr>` parameters on C exports, JNI exports, and C imports (`target_of` / TV `mode` currently unwrap `Option` only, leaving `Result<&T, ZstErr>` with an unchecked `align = 1, nullable = true` no-op).
   - Validate `&mut [T]` elements post-call on C imports (`import_text` / TV `execute` currently skip `MutSlice` in `written`, allowing C to write invalid `bool`/`enum`/`NonNull` bit patterns into `&mut [T]`).
   - Validate pointee alignment and validity for `&T`, `Option<&T>`, and `Result<&T, ZstErr>` return values from C imports (`import_text` / TV `mode` currently check only erased `NonNull` / nullable no-op).
2. **Enforce slice byte-length bounds (`len <= isize::MAX / size_of::<T>()`)** in [`entering.rs::check_entering_slice`](/mir2llvm/src/entering.rs#L306-L352) across C exports, JNI exports, and C imports, preventing `getelementptr inbounds` UB and wrapping `mul i64 %index, size` in `check_entering_slice_elements`, with matching `mir2llvm-tv` checks and negative controls.
3. **Fix three `mir2llvm-tv` soundness and accuracy gaps:**
   - Enforce `Reg::Pointer` provenance on `Load`, `Store`, and `copied` in [`mir2llvm-tv/src/target.rs`](/mir2llvm-tv/src/target.rs#L297-L360) (not only on `WithAddr`).
   - Add `apple-m1` and `neoverse-n1` ARM64 CPU feature profiles to [`mir2llvm-tv/src/llvm/features.rs`](/mir2llvm-tv/src/llvm/features.rs#L28-L30) matching [`mir2llvm/src/processor.rs`](/mir2llvm/src/processor.rs#L272-L276).
   - Fix wrap-around `!range (first, end)` encoding in [`mir2llvm-tv/src/module/boundary.rs`](/mir2llvm-tv/src/module/boundary.rs#L647-L657) to use modular subtraction matching `target.rs:586-593`.
4. **Guard `mir2llvm_deallocate` in [`mir2llvm/src/wasm32.c`](/mir2llvm/src/wasm32.c#L41-L44) and [`rattle/mir2llvm_wasm_rt/src/main.rt`](/rattle/mir2llvm_wasm_rt/src/main.rt#L232-L234):** return early only on `size == 0`, trap via `__builtin_trap()` on `size > 0 && ptr == NULL`, and make `mir2llvm_wasm_rt::release` signal invalid frees explicitly (returning a status/sentinel or `Option<u32>`) so `wasm32.c` traps instead of unconditionally writing `*raw = 0` to arbitrary memory.

Non-goals: adding `mir2llvm-tv` for `python.rs`/`node.rs`/`hosted.rs` (separate follow-up once template IR is structured), proving full heap disjointness in `mir2llvm_wasm_rt`, or fixing `mir2llvm/src/python.rs` `ITEMS` (tracked in [`/quest/m13/fix-ffi-cpp-python-kotlin-node-ts-and-pack-bugs.md`](/quest/m13/fix-ffi-cpp-python-kotlin-node-ts-and-pack-bugs.md)).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` read-only bug hunt):
- ✅ Close all three C/JNI boundary validation holes and the slice byte-length overflow bug simultaneously in `mir2llvm` and `mir2llvm-tv` (with negative controls proving TV refutes each omitted check), enforce TV pointer provenance on memory ops, fix TV ARM64 CPU profiles + wrap-around `!range`, and make `wasm32.c::mir2llvm_deallocate` fail closed on zero-size/null/invalid frees (rejected: patching only `mir2llvm` without updating `mir2llvm-tv` and negative controls; leaving `wasm32.c` blindly writing `*raw = 0`).

1. **C/JNI boundary validation & slice length caps ([`mir2llvm/src/crossing.rs`](/mir2llvm/src/crossing.rs#L274-L286,L1185-L1289,L1445-L1551), [`mir2llvm/src/crossing/jni.rs`](/mir2llvm/src/crossing/jni.rs#L172-L200), [`mir2llvm/src/entering.rs`](/mir2llvm/src/entering.rs#L304-L395)):**
   - Extend `target_of` to unwrap `Result<&T, ZstErr>` (and `Result<&mut T, ZstErr>`) alongside `Option<&T>`, so `c_export`, `jni_export`, and `import_text` validate pointee alignment and validity.
   - In `import_text`, record `&mut [T]` arguments in `written` for post-call `check_entering_slice` validation, and inspect `target_of(&source.result)` so `&T`, `Option<&T>`, and `Result<&T, ZstErr>` C-import returns validate pointee alignment and validity.
   - In `check_entering_slice`, emit an unsigned upper-bound check `len > isize::MAX / element_size` (for `element_size > 0`, and `len > isize::MAX` for ZSTs) aborting via `mir2llvm_abort()` before alignment/element scanning so `mul i64 %index, size` can never wrap.
   - Deduplicate emitted `declare` lines in `crossing.rs:1543-1551` (`self.imported`) so two MIR imports targeting the same C symbol never produce invalid duplicate LLVM declarations.

2. **Mirror boundary checks & fix soundness bugs in `mir2llvm-tv` ([`mir2llvm-tv/src/module/boundary/abi.rs`](/mir2llvm-tv/src/module/boundary/abi.rs#L416-L438), [`mir2llvm-tv/src/module/boundary.rs`](/mir2llvm-tv/src/module/boundary.rs#L647-L657,L1525-L1585), [`mir2llvm-tv/src/target.rs`](/mir2llvm-tv/src/target.rs#L297-L360), [`mir2llvm-tv/src/llvm/features.rs`](/mir2llvm-tv/src/llvm/features.rs#L28-L30)):**
   - Update `boundary/abi.rs::mode` and `boundary.rs::execute` to require validation of `Result<&T, ZstErr>` params, `&mut [T]` C-import params, reference C-import returns, and slice byte-length bounds.
   - Enforce `Reg::Pointer` provenance checks in `target.rs` on `Load`, `Store`, and `copied` (rejecting unexposed `inttoptr` / mismatched provenance accesses).
   - Add `apple-m1` and `neoverse-n1` (`neon`, `aes`, `sha2`) in `llvm/features.rs`, and fix `boundary.rs:647-657` `!range` encoding to use modular subtraction `(own - first) <_u (end - first)`.
   - Add negative controls in [`mir2llvm-tv/src/subject/controls.rs`](/mir2llvm-tv/src/subject/controls.rs) confirming `mir2llvm-tv` rejects wrappers that omit any of these checks or violate load/store pointer provenance.

3. **Fail-closed `wasm32.c` `deallocate` ([`mir2llvm/src/wasm32.c`](/mir2llvm/src/wasm32.c#L41-L44), [`rattle/mir2llvm_wasm_rt/src/main.rt`](/rattle/mir2llvm_wasm_rt/src/main.rt#L232-L234)):**
   - Update `mir2llvm_wasm_rt::release` to distinguish a valid release (even when next free-list head is `0`) from an invalid release (`heap.live == 0` or invalid `size`/`align`), e.g. returning `Option<u32>` or a `u64` `(ok, head)` pair, re-prove `mir2llvm_wasm_rt`, and refresh its `mir/` (`just mir --upload mir2llvm_wasm_rt`).
   - Update `mir2llvm_deallocate` in `wasm32.c` to return early on `size == 0` (when `ptr != NULL`, trapping on `size > 0 && ptr == NULL`) and trap via `__builtin_trap()` when `release` reports an invalid free instead of writing `*raw = 0`.
   - Add runtime tests in `mir2llvm/tests/` covering `Result<&T, ZstErr>`, `&mut [bool]` C imports, reference C-import returns, oversized slice `len`, and invalid `wasm32` `deallocate` traps.

## Related

- [`/quest/m12/expand-mir2llvm-fuzz-coverage.md`](/quest/m12/expand-mir2llvm-fuzz-coverage.md) - fuzzing coverage for `mir2llvm`
- [`/quest/m12/expand-snek-ffi-fuzz-coverage.md`](/quest/m12/expand-snek-ffi-fuzz-coverage.md) - FFI fuzzing coverage for `snek-ffi`
- [`/quest/m13/fix-ffi-cpp-python-kotlin-node-ts-and-pack-bugs.md`](/quest/m13/fix-ffi-cpp-python-kotlin-node-ts-and-pack-bugs.md) - Python `mir2llvm_py_items_*` buffer abort and C++ callback fallback fixes
