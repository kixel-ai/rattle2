# [M] Model JNI entry contracts and GetDirectBufferAddress in mir2llvm-tv

## Goal

Model JNI `jlong` entry contracts (`*_Native_contract`, `*_address`, and `Java_*` exports) and `jni_raw::address` (`GetDirectBufferAddress`, `JNINativeInterface` vtable slot 230) in [`mir2llvm-tv`](/mir2llvm-tv) with negative controls so [`rattle/gates_kt`](/rattle/gates_kt) and [`rattle/slab_kt`](/rattle/slab_kt) pass pre-`opt` SMT translation validation across all supported native targets and `[excluded]` in [`mir2llvm-tv/coverage.toml`](/mir2llvm-tv/coverage.toml) is emptied.

Non-goals: weakening `mir2llvm-tv`'s plain C or web `Cast::IntToPtr` / `Cast::Trunc` / pointer-step refusals, validating JVM/ART or generated Kotlin wrappers in SMT (which remain tested only), or rewriting Kotlin bindings to call the plain C ABI.

## Plan

Decided 2026-12-29 (`/quest-import` triage for [`#742`](https://github.com/kixel-ai/snek/issues/742)):
- ✅ Model explicit JNI boundary contracts (`jlong` entries, entry guards, and vtable-slot-230 `GetDirectBufferAddress`) in `mir2llvm-tv` with negative controls so `gates_kt` and `slab_kt` leave `[excluded]` in `mir2llvm-tv/coverage.toml` (rejected: keeping the two permanent JNI crates tested-only, which leaves `gates_kt`, `slab_kt`, and `crossing/jni.rs` unvalidated; calling the plain C ABI from Kotlin, which conflicts with `VISION.md` and Android ART).

Verified baseline on `main` (both `#739` and `#683` are now merged, so `[excluded]` and hardened `entering.rs`-backed `crossing/jni.rs` are already in place and this quest is immediately ready):
- [`mir2llvm-tv/coverage.toml:56-58`](/mir2llvm-tv/coverage.toml#L56-L58) holds only `"rattle/gates_kt"` and `"rattle/slab_kt"` under `[excluded]`, both blocked on `"no rule for steps of Pointer"`.
- [`mir2llvm-tv/src/llvm.rs:1169-1182`](/mir2llvm-tv/src/llvm.rs#L1169-L1182) refuses `getelementptr ptr, ptr {functions}, i64 230` emitted by [`mir2llvm/src/crossing/jni.rs:41`](/mir2llvm/src/crossing/jni.rs#L41) with `"no rule for steps of Pointer"` (`L1173`); [`mir2llvm-tv/src/llvm.rs:1407`](/mir2llvm-tv/src/llvm.rs#L1407) also consumes and discards trailing `nounwind` on `call` instructions.
- [`mir2llvm-tv/src/module/boundary.rs:490-502`](/mir2llvm-tv/src/module/boundary.rs#L490-L502) (`State::step`) only accepts 1-byte pointer steps (`I::Step(1, ...)`), not pointer-sized steps used by the `jni_raw::address` vtable lookup.
- [`mir2llvm-tv/src/module/boundary.rs:634-649`](/mir2llvm-tv/src/module/boundary.rs#L634-L649) (`State::step`) already allows `Cast::PtrToInt` (`L645`, used by alignment checks and `*_address` at [`mir2llvm/src/crossing/jni.rs:101`](/mir2llvm/src/crossing/jni.rs#L101)), `i8 -> i1` `Cast::Trunc`, and `i1 -> i8` `Cast::ZExt`, but refuses `Cast::IntToPtr` (used by [`mir2llvm/src/crossing/jni.rs:109,139,171`](/mir2llvm/src/crossing/jni.rs#L109)) and `i64 -> i1`/`i8`/`i16`/`i32` `Cast::Trunc` (used by [`mir2llvm/src/crossing/jni.rs:164`](/mir2llvm/src/crossing/jni.rs#L164), e.g. `bool` and `slab_Cache_new(u32, u32, u64)`) with `"unsupported boundary cast"`.
- [`mir2llvm-tv/src/module/boundary.rs:70-93,164-187,1137-1505`](/mir2llvm-tv/src/module/boundary.rs#L70-L93) and [`mir2llvm-tv/src/module/boundary/abi.rs:164-403`](/mir2llvm-tv/src/module/boundary/abi.rs#L164-L403) currently only build plain C and web contracts and have no model for `binding.jni` ([`rattle-lower/src/binding.rs:15`](/rattle-lower/src/binding.rs#L15)) or the declaration-free vtable import `jni_raw::address` ([`mir2llvm/src/crossing/jni.rs:17-48`](/mir2llvm/src/crossing/jni.rs#L17-L48)).

Implementation steps:

1. **Allow pointer-sized GEP steps and preserve call `nounwind` in [`mir2llvm-tv/src/llvm.rs`](/mir2llvm-tv/src/llvm.rs):**
   - Accept `Ty::Pointer => self.target.pointer_bytes()` in the `getelementptr` step-size match ([`mir2llvm-tv/src/llvm.rs:1169-1182`](/mir2llvm-tv/src/llvm.rs#L1169-L1182)) while keeping every non-byte, non-`Ty::Bytes`, non-pointer GEP step refused by name.
   - Record whether a parsed `Instruction::Call` carries trailing `nounwind` ([`mir2llvm-tv/src/llvm.rs:1407`](/mir2llvm-tv/src/llvm.rs#L1407)) so `jni_raw::address` validation can require `nounwind` on its indirect vtable call.

2. **Permit JNI-only boundary operations in [`mir2llvm-tv/src/module/boundary.rs:483-649`](/mir2llvm-tv/src/module/boundary.rs#L483-L649) strictly when `binding.jni` is `true`:**
   - Gate every new `State::step` arm strictly on `m.binding.is_some_and(|(b, _)| b.jni)` (never weakening plain C or web wrappers):
     - `I::Step(ptr_bytes, ...)` (matching `m.llvm.target.pointer_bytes()`) for the `jni_raw::address` vtable lookup,
     - `Cast::IntToPtr` (`i64` -> `ptr`), preserving the symbolic `jlong` address bits in `State` and resolving memory accesses through `referents` / `present` so null, alignment, and provenance checks remain enforced rather than treating `jlong` as arbitrary trusted memory,
     - `Cast::Trunc` from `i64` to integer scalar widths (`i8`/`i16`/`i32`, plus `i1` for `bool` after the `icmp ugt i64, 1` check).

3. **Add explicit JNI export and import contracts ([`mir2llvm-tv/src/module/boundary.rs`](/mir2llvm-tv/src/module/boundary.rs), [`mir2llvm-tv/src/module/boundary/abi.rs`](/mir2llvm-tv/src/module/boundary/abi.rs)):**
   - When `binding.jni` is `true` in `check_c` (`L70-93`) and `import` (`L164-187`), validate the exact JNI wrapper contracts emitted by [`mir2llvm/src/crossing/jni.rs`](/mir2llvm/src/crossing/jni.rs) and [`mir2llvm/src/entering.rs`](/mir2llvm/src/entering.rs):
     - `*_Native_contract(ptr %env, ptr %class) -> i64` (`jni.rs:74-88`): calls nullary `fastcc i64` target and returns its result.
     - `*_address(ptr %env, ptr %class, ptr %buffer) -> i64` (`jni.rs:89-106`): calls `fastcc ptr` target with `(%env, %buffer)` and returns `ptrtoint ptr to i64`.
     - `Java_*` exports (`jni.rs:107-246`): `void` return, `(ptr %env, ptr %class, i64 %out)` plus flat `i64` (`jlong`) arguments (pair of `i64`s for slices), validating every `entering.rs` guard (`bool` `icmp ugt i64, 1`, non-null and alignment on `%out`, buffer-addressed non-scalar values, output references, and non-optional references/slices, empty-slice `(0, 0)` aligned non-null substitution vs `(0, >0)` abort, slice-element induction scans, enum-tag / nested `valid_tags` checks, and `is_borrow_missing` checks), byte-exact `value::passed` loads and `value::put` writes into `%out`, and absent-borrow clearing (`clears_none_at` / `clears_none`).
     - `jni_raw::address` import (`jni.rs:17-48`): bypass the external-declaration lookup in `import()` strictly for `binding.jni && path == "jni_raw::address" && external == "GetDirectBufferAddress"`, and symbolically model the 2-level JNI vtable dispatch `(*env)->vtable[230](env, buffer)` against a modeled `GetDirectBufferAddress` contract verifying `%a0` (`env`) dereference, exact linkage slot `230` (`GET_DIRECT_BUFFER_ADDRESS_INDEX`), argument forwarding `(env, buffer)`, `nounwind`, and pointer return.

4. **Add negative controls and empty `[excluded]` ([`mir2llvm-tv/tests/controls.rs`](/mir2llvm-tv/tests/controls.rs), [`mir2llvm-tv/coverage.toml`](/mir2llvm-tv/coverage.toml), [`docs/mir2llvm.md`](/docs/mir2llvm.md)):**
   - Add negative controls in [`mir2llvm-tv/tests/controls.rs`](/mir2llvm-tv/tests/controls.rs) proving `mir2llvm-tv` rejects:
     - wrong vtable slot (`229` instead of `230`), wrong pointer step width, swapped `(env, buffer)` arguments, or missing `nounwind` in `jni_raw::address`,
     - wrong `Cast::Trunc` destination width on a `jlong` integer argument,
     - bypassed JNI `bool`, null, alignment, empty-slice, slice-element, enum-tag, or borrow guard,
     - `Cast::IntToPtr`, `i64 -> i32`/`i1` `Cast::Trunc`, and pointer-sized `I::Step` still refused in plain C exports (confirming no JNI exception leaks outside `binding.jni`),
     - wrong `%out` byte offset or skipped absent-borrow clearing.
   - Move `"rattle/gates_kt"` and `"rattle/slab_kt"` from `[excluded]` into covered `c = true` tables in [`mir2llvm-tv/coverage.toml`](/mir2llvm-tv/coverage.toml) (covering Linux x64, Linux ARM64, and Windows x64 in `just tv --fast` and all 10 native targets in `--all-targets`), leaving `[excluded]` empty while keeping `--check-coverage` fail-closed.
   - Update [`docs/mir2llvm.md`](/docs/mir2llvm.md) (`L98`, `L115`) to document the explicit JNI boundary assumptions (`jlong` carries valid host addresses, `JNINativeInterface` linkage slot 230 is `GetDirectBufferAddress`, Kotlin caller keeps direct buffers/lenders alive across the call) and zero remaining exclusions.

5. **Verification (proven vs validated vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs for `gates_kt` and `slab_kt` (conditional on their `imports.axioms`) are unchanged.
   - **SMT-validated:** Pre-`opt` LLVM IR for `gates_kt` and `slab_kt` (internal functions + JNI entry/import wrappers) across Linux x64, Linux ARM64, Windows x64, and all native targets under `--all-targets`, under the documented JNI boundary assumptions.
   - **Tested only:** Negative controls, `--check-coverage`, `opt`/`llc`/linkers, JVM/ART ABI agreement, and the Kotlin integration tests. Run `just tv --check-coverage --all-targets` and `just ci`.

## Closes

- [mir2llvm-tv: model JNI entries so gates_kt and slab_kt are validated](https://github.com/kixel-ai/snek/issues/742)

## Related

- [Expand mir2llvm-tv gate to all permanent crates with fail-closed coverage](https://github.com/kixel-ai/snek/pull/739) - merged; added `[excluded]` and `--check-coverage` in `mir2llvm-tv/coverage.toml`
- [Harden mir2llvm C and JNI boundary validation under Facts::ALL](https://github.com/kixel-ai/snek/pull/683) - merged; unified `crossing/jni.rs` on `entering.rs` guards and added `Cast::PtrToInt` support to `boundary.rs`

## Hosts

- linux - runs `mir2llvm-tv` (`nix develop .#tv` with Z3 and Bitwuzla) and `just ci`
