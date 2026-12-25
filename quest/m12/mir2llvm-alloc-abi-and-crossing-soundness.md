# [M] Fix mir2llvm allocator elision, target-blind scalar ABI extensions, C crossing null slices, and checked funnel shifts

## Goal

Close four verified soundness and ABI divergences between Rattle's proven 64-bit MIR semantics and `mir2llvm` / `mir2llvm-tv`: stop `opt -O2` from eliding fallible allocations and folding OOM checks (`u64::MAX`) to `Ok`, match `emit::export` scalar `signext`/`zeroext` attributes to each target's actual C ABI, fail closed on invalid `(NULL, len > 0)` slices/borrows and forbid nested slices inside `#[repr(C)]` structs in `crossing.rs`, and guard `code::funnel` shift widths under `is_checked = true`.

Non-goals: validating post-`opt` LLVM IR in `mir2llvm-tv`, adding volatile-zeroize MIR intrinsics, or duplicating `Bulk::Compare`/float-rounding/`runtime.c` fixes owned by [`mir2llvm-soundness-and-tv.md`](/quest/m12/mir2llvm-soundness-and-tv.md).

## Plan

Culprit PRs: [PR #184](https://github.com/kixel-ai/rattle2/pull/184) (`mir2llvm/src/emit.rs` allocator attributes and `by_value`, `mir2llvm/src/code.rs::funnel`), [PR #227](https://github.com/kixel-ai/rattle2/pull/227) (`mir2llvm/src/crossing.rs` C slice crossing), and [PR #321](https://github.com/kixel-ai/rattle2/pull/321) (`mir2llvm-tv/src/module.rs::by_value` and `mir2llvm-tv/src/llvm.rs` declaration allowlist).

Decided 2026-12-25:
- ✅ Remove `allockind(...)`, `"alloc-family"="mir2llvm"`, and `allocptr` from `@mir2llvm_allocate`, `@mir2llvm_allocate_zeroed`, and `@mir2llvm_deallocate` (keeping `noalias`, `allocalign`, `allocsize(0)`, and `nounwind`), and update `mir2llvm-tv/src/llvm.rs`'s declaration allowlist in lockstep so LLVM cannot assume allocations never fail or delete non-escaping allocate/deallocate pairs (rejected: keeping `allockind("alloc,...")` and weakening `fallible_allocations` guarantees).
- ✅ Drive `mir2llvm/src/emit.rs::by_value` from `mir2llvm/src/abi.rs`'s target scalar rules (`abi::scalar`) so ARM64 Linux/Android/Windows (AAPCS64) and Windows x64 never receive bogus `signext`/`zeroext` attributes, and document on `mir2llvm-tv/src/module.rs::by_value` that its unconditional `signext`/`zeroext` holds only because `mir2llvm-tv/src/llvm.rs` enforces `target triple = "x86_64-unknown-linux-gnu"` (rejected: leaving direct `emit::export` SysV/Apple-only, or expanding `mir2llvm-tv` to non-Linux-x64 targets in this quest).
- ✅ In `mir2llvm/src/crossing.rs`, fail closed with `@mir2llvm_abort()` on `(NULL, len > 0)` top-level slices and `(node == NULL, ptr == NULL, len > 0)` `Lent::Borrow` structs, and refuse `RefSlice`/`MutSlice` inside `#[repr(C)]` struct/enum fields (`is_inside == true` in `check_c`) so unnormalized `{NULL, 0}` struct fields cannot poison `!nonnull` metadata (rejected: recursively rewriting arbitrary nested struct fields at runtime when no crate passes slices inside `#[repr(C)]` structs).

Implementation:

- **Stop `opt -O2` OOM-check elision ([`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs), [`mir2llvm-tv/src/llvm.rs`](/mir2llvm-tv/src/llvm.rs)):**
  - In `DECLARATIONS` (`mir2llvm/src/emit.rs`), drop `allockind("alloc,uninitialized,aligned")`, `allockind("alloc,zeroed,aligned")`, `allockind("free")`, `allocptr`, and `"alloc-family"="mir2llvm"` from `@mir2llvm_allocate`, `@mir2llvm_allocate_zeroed`, and `@mir2llvm_deallocate`, keeping `noalias`, `allocalign`, `allocsize(0)`, and `nounwind` (verified with `opt -passes='default<O2>'`: LLVM preserves `align`/`dereferenceable_or_null`/`noalias` while keeping the `@mir2llvm_allocate` call and null check intact).
  - Update the matching verbatim runtime declaration allowlist in [`mir2llvm-tv/src/llvm.rs`](/mir2llvm-tv/src/llvm.rs) so translation validation stays in lockstep without weakening its allowlist.
- **Target-aware scalar `signext`/`zeroext` ([`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs), [`mir2llvm/src/abi.rs`](/mir2llvm/src/abi.rs), [`mir2llvm-tv/src/module.rs`](/mir2llvm-tv/src/module.rs)):**
  - Share `mir2llvm/src/abi.rs`'s scalar extension rule (`LinuxArm64`/`AndroidArm64`/`WindowsArm64`: never extend; `WindowsX64`: extend `bool` only; SysV x86-64 and Apple ARM64: extend narrow integers and `bool`) with `mir2llvm/src/emit.rs::by_value`.
  - Document directly on `mir2llvm-tv/src/module.rs::by_value` that its unconditional `signext`/`zeroext` assumes `mir2llvm-tv/src/llvm.rs`'s `x86_64-unknown-linux-gnu`-only target triple check (so future multi-target TV updates cannot silently diverge).
- **Fail-closed C crossing `NULL`-slice and borrow checks ([`mir2llvm/src/crossing.rs`](/mir2llvm/src/crossing.rs)):**
  - In `c_export` (top-level `it.slice`), branch to `@mir2llvm_abort()` when `ptr == null && len != 0`, and normalize `ptr == null && len == 0` to `inttoptr (i64 align to ptr)`.
  - In `check_c`, refuse `self.slice_of(ty).is_some()` when `is_inside == true` with a clear refusal explaining that C slices are top-level `(ptr, len)` parameters rather than struct/enum fields.
  - In `c_export` for `Lent::Borrow`, load `ptr`, `len`, and `node` from the incoming 32-byte borrow struct and branch to `@mir2llvm_abort()` when `node == null && ptr == null && len != 0`, preventing invalid `{ NULL, N, NULL, 0 }` borrows from silently becoming `None` for `Option<&[T]>` parameters.
- **Checked shift-width guard in `code::funnel` ([`mir2llvm/src/code.rs`](/mir2llvm/src/code.rs)):**
  - When `self.tests(self.facts().values)` is true in `code::funnel`, emit a `mir2llvm_holds` check verifying the unsigned shift amount is strictly less than `scalar.bits()` (using the pre-resize operand `own` so wide shift counts cannot truncate into range) before `@llvm.fshl`/`@llvm.fshr`.
- **Proven vs tested & verification:**
  - **Proven:** only input Rattle MIR (64-bit). **SMT-validated (pre-`opt`, uninterpreted floats):** `mir2llvm-tv` targets. **Tested only:** `mir2llvm`, `opt`/`llc`, `crossing.rs` C ABI shims, and `mir2llvm-tv` itself.
  - Add regression tests for:
    1. A non-escaping `allocate(u64::MAX, 8)` + null-check + `deallocate` compiled through `opt -passes='default<O2>'` returning `Err`/null rather than folding to `Ok`.
    2. `emit::export` `bool`/`i8`/`u8`/`i16`/`u16` signatures across SysV x86-64, Apple ARM64, Linux/Android/Windows ARM64, and Windows x64 (plus existing `mir2llvm-tv` validation on Linux x86-64).
    3. `crossing.rs` refusal on `RefSlice`/`MutSlice` inside a `#[repr(C)]` struct, subprocess abort on top-level `(NULL, 4)` slice and `Lent::Borrow` `{ NULL, 4, NULL, 0 }` (including `Option` borrow), and passing `(NULL, 0)` slice / `{ NULL, 0, NULL, 0 }` `None`.
    4. `code::funnel` with `is_checked = true` trapping via `mir2llvm_holds` on `amount >= width`.
  - Run `cargo test -p mir2llvm -p mir2llvm-tv` and `just ci`.

## Related

- [Close mir2llvm, runtime.c, and mir2llvm-tv UB and float-rounding gaps](/quest/m12/mir2llvm-soundness-and-tv.md) - complementary `mir2llvm` and `mir2llvm-tv` soundness fixes
- [Replace mir2llvm IR text rewriting with typed emission, fix atomic pointer Fetch, and add SIMD fallback diagnostics](/quest/m12/mir2llvm-builder-and-simd-diagnostics.md) - edits `mir2llvm/src/emit.rs` too
- [Upgrade mir2llvm-tv diagnostics, solver error reporting, and typed LLVM opcodes](/quest/m12/mir2llvm-tv-diagnostics.md) - edits `mir2llvm-tv` too
- [Align snek/std.h status contract with Rattle C glue, fix C view NULL/alignment UB, and refresh contract hashes](/quest/m13/ffi-std-header-contract.md) - C header half of `*_view(NULL, len)` fail-closed behavior

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
